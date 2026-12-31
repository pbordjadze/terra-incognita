// The relay on this machine, for the checks and for trying toys together before (or without) the Worker: the same
// room rules (room.mjs) behind a small WebSocket server of Node's own (no packages), on 127.0.0.1.
//
//   node tools/together/relay.mjs [--port 8787] [--lag 0.08]
//
// Then a web build opened with ?relay=ws://127.0.0.1:8787 uses it (toys/terra-web/index.html). `--lag` holds each
// text that long on its way, as a phone's network would. It prints one line per arrival and departure. A world's room
// (`/v1/world-<id>`) is paced as the Worker's is, but its day's count goes with it when the last one leaves.

import { createServer } from 'node:http';
import { createHash } from 'node:crypto';
import { address, Room } from './room.mjs';

const arg = (name, d) => { const i = process.argv.indexOf(name); return i > 0 ? process.argv[i + 1] : d; };
const PORT = Number(arg('--port', 8787));
const LAG = Number(arg('--lag', 0)) * 1000;

/** One text frame (server to client: unmasked). */
function frame(text, op = 1) {
  const body = Buffer.from(text);
  const n = body.length;
  const head = n < 126 ? Buffer.from([0x80 | op, n])
    : n < 65536 ? Buffer.from([0x80 | op, 126, n >> 8, n & 255])
      : null;
  if (!head) return null;
  return Buffer.concat([head, body]);
}

/** A socket's frames as they arrive: calls `on(op, payload)` for each whole one. */
function reader(on) {
  let buf = Buffer.alloc(0);
  return chunk => {
    buf = Buffer.concat([buf, chunk]);
    for (;;) {
      if (buf.length < 2) return;
      const op = buf[0] & 15, masked = buf[1] & 128;
      let n = buf[1] & 127, k = 2;
      if (n === 126) { if (buf.length < 4) return; n = buf.readUInt16BE(2); k = 4; }
      else if (n === 127) { if (buf.length < 10) return; n = Number(buf.readBigUInt64BE(2)); k = 10; }
      if (n > 1 << 20) { on(8, Buffer.alloc(0)); buf = Buffer.alloc(0); return; }
      const need = k + (masked ? 4 : 0) + n;
      if (buf.length < need) return;
      const mask = masked ? buf.subarray(k, k + 4) : null;
      const body = Buffer.from(buf.subarray(need - n, need));
      if (mask) for (let i = 0; i < n; i++) body[i] ^= mask[i & 3];
      buf = buf.subarray(need);
      on(op, body);
    }
  };
}

const rooms = new Map();
const later = f => (LAG > 0 ? setTimeout(f, LAG) : f());
const send = (sock, text) => later(() => { const f = frame(text); if (f && !sock.destroyed) sock.write(f); });

const server = createServer((_, res) => { res.writeHead(426); res.end('a WebSocket only'); });
server.on('upgrade', (req, sock) => {
  const url = new URL(req.url, 'http://x');
  const at = address(url.pathname, url.search);
  const key = req.headers['sec-websocket-key'];
  if (!at || !key) { sock.end('HTTP/1.1 404 Not Found\r\n\r\n'); return; }
  const accept = createHash('sha1').update(key + '258EAFA5-E914-47DA-95CA-C5AB0DC85B11').digest('base64');
  sock.write(`HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${accept}\r\n\r\n`);
  if (!rooms.has(at.room)) rooms.set(at.room, new Room(send, (sock) => later(() => sock.end(frame('', 8)))));
  const room = rooms.get(at.room);
  let seat = null;
  later(() => {
    if (sock.destroyed) return;
    seat = room.arrive(sock, at.most, Date.now(), at.world);
    console.log(`${at.room}: ${seat === null ? 'full, refused' : `seat ${seat} in`}; here ${JSON.stringify(room.here())}`);
    if (seat === null) later(() => sock.end(frame('', 8)));
  });
  const gone = () => {
    if (seat === null) return;
    room.leave(seat, sock);
    console.log(`${at.room}: seat ${seat} out; here ${JSON.stringify(room.here())}`);
    seat = null;
    if (!room.seats.size) rooms.delete(at.room);
  };
  sock.on('data', reader((op, body) => {
    if (op === 1 && seat !== null) { const s = seat; later(() => room.text(s, sock, body.toString('utf8'), Date.now())); }
    else if (op === 9) sock.write(frame(body.toString(), 10));
    else if (op === 8) { gone(); sock.end(frame('', 8)); }
  }));
  sock.on('close', gone);
  sock.on('error', gone);
});
server.listen(PORT, '127.0.0.1', () => console.log(`relay on ws://127.0.0.1:${PORT}${LAG ? `, ${LAG} ms lag` : ''}`));
