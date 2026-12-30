// Terra's relay for toys played together (toy-kit's together.rs; tools/together/README.md): a phone opens a
// WebSocket to /v1/<game>/<code>?most=<n> and is in that room with whoever else has the code. Each room is a
// Durable Object (`ROOMS`) that holds only its open sockets, hibernating between texts; it keeps nothing, and
// nothing names a person or a device. The address a socket came from is used only by the rate limit (`LIMIT`).
//
// A world's room (/v1/world-<id>, room.mjs) is the same object with more seats and a budget: the one thing it keeps
// is its day's count of texts (the storage key `day`, written every 256 texts and when the ceiling is reached), so a
// room that hibernates or is moved can't start its day again; nothing anyone said is kept.
//
// Deploy: the Cloudflare API (README.md here: the script, its bindings and its migration).

import { address, Room, WORLD_DAY } from './room.mjs';

/** The most seats one address may hold in a world room, so one phone or script can't fill it. */
const WORLD_PER_ADDRESS = 3;

/** An address as a short one-way hash, held only on its own live socket (never stored), for WORLD_PER_ADDRESS. */
async function who(ip) {
  const d = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(`terra-together ${ip}`));
  return [...new Uint8Array(d).slice(0, 8)].map((b) => b.toString(16).padStart(2, '0')).join('');
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const at = address(url.pathname, url.search);
    if (!at) return new Response('', { status: 404 });
    if (request.headers.get('upgrade') !== 'websocket') return new Response('a WebSocket only', { status: 426 });
    const ip = request.headers.get('cf-connecting-ip') || 'none';
    const { success } = await env.LIMIT.limit({ key: ip });
    if (!success) return new Response('', { status: 429 });
    const stub = env.ROOMS.get(env.ROOMS.idFromName(at.room));
    return stub.fetch(request);
  },
};

/** A world room writes its day's count this often (texts), and when its ceiling is reached. */
const SAVE_EVERY = 256;

export class Rooms {
  constructor(state) {
    this.state = state;
    // A phone's ping is answered without waking the room; its time is each socket's last word.
    state.setWebSocketAutoResponse(new WebSocketRequestResponsePair('ping', 'pong'));
    /** The room, built from its sockets once a wake (`room()`), and a world's day as last written. */
    this.held = null;
    this.saved = null;
    state.blockConcurrencyWhile(async () => { this.saved = (await state.storage.get('day')) ?? null; });
  }

  /** The room as its sockets say (each holds its seat): built once a wake, since a hibernated room forgets, and
   * kept while awake (a world's paces and day live on it). */
  room() {
    if (this.held) {
      // (a phone's pings are answered without waking us, so a kept room learns their times here)
      for (const ws of this.state.getWebSockets()) {
        const a = ws.deserializeAttachment();
        const pinged = this.state.getWebSocketAutoResponseTimestamp(ws)?.getTime() ?? 0;
        if (a && Number.isInteger(a.seat) && this.held.seats.get(a.seat) === ws) {
          this.held.heard.set(a.seat, Math.max(this.held.heard.get(a.seat) ?? 0, pinged));
        }
      }
      return this.held;
    }
    const room = new Room(
      (ws, text) => { try { ws.send(text); } catch { /* gone */ } },
      (ws) => { try { ws.serializeAttachment({}); ws.close(1001, 'gone quiet'); } catch { /* closed */ } },
    );
    for (const ws of this.state.getWebSockets()) {
      const a = ws.deserializeAttachment();
      if (a && Number.isInteger(a.seat)) {
        room.seats.set(a.seat, ws);
        room.most = a.most;
        room.world = a.world === true;
        const pinged = this.state.getWebSocketAutoResponseTimestamp(ws)?.getTime() ?? 0;
        room.heard.set(a.seat, Math.max(a.at ?? 0, pinged));
      }
    }
    if (this.saved && Number.isInteger(this.saved.day) && Number.isInteger(this.saved.n)) room.day = { ...this.saved };
    this.held = room;
    return room;
  }

  /** A world room's day to storage, every SAVE_EVERY texts and once past its ceiling. */
  save(room, before) {
    if (!room.world) return;
    const { day, n } = room.day;
    // (once past the ceiling it is written once: the refusals after it write nothing)
    if (this.saved?.day === day && this.saved.n > WORLD_DAY) return;
    if (n <= WORLD_DAY && Math.floor(before / SAVE_EVERY) === Math.floor(n / SAVE_EVERY)) return;
    this.saved = { day, n };
    this.state.storage.put('day', this.saved).catch(() => { /* the next one tries again */ });
  }

  async fetch(request) {
    const url = new URL(request.url);
    const at = address(url.pathname, url.search);
    const [client, server] = Object.values(new WebSocketPair());
    const mine = at.world ? await who(request.headers.get('cf-connecting-ip') || 'none') : null;
    const held = mine ? this.state.getWebSockets().filter((ws) => ws.deserializeAttachment()?.who === mine).length : 0;
    this.state.acceptWebSocket(server);
    const room = this.room();
    const now = Date.now();
    const before = room.day.n;
    const seat = held >= WORLD_PER_ADDRESS ? null : room.arrive(server, at.most, now, at.world);
    this.save(room, before);
    if (seat === null) {
      if (held >= WORLD_PER_ADDRESS) { try { server.send(JSON.stringify({ full: true })); } catch { /* gone */ } }
      server.close(1008, 'full');
    } else server.serializeAttachment({ seat, most: room.most, world: room.world, second: 0, n: 0, at: now, who: mine });
    return new Response(null, { status: 101, webSocket: client });
  }

  async webSocketMessage(ws, text) {
    const a = ws.deserializeAttachment();
    if (!a || typeof text !== 'string') return;
    const room = this.room();
    // (the rate is kept on the socket: a woken room's own is new)
    room.rate.set(a.seat, { second: a.second, n: a.n });
    const now = Date.now();
    const before = room.day.n;
    room.text(a.seat, ws, text, now);
    this.save(room, before);
    const r = room.rate.get(a.seat);
    if (r) ws.serializeAttachment({ ...a, second: r.second, n: r.n, at: now });
  }

  async webSocketClose(ws) {
    this.gone(ws);
  }

  async webSocketError(ws) {
    this.gone(ws);
  }

  gone(ws) {
    const a = ws.deserializeAttachment();
    const room = this.room();
    if (a && Number.isInteger(a.seat)) {
      // (the closing socket may still be listed; a seat given to another since stays theirs)
      if (room.seats.get(a.seat) === ws) room.leave(a.seat, ws);
      else if (!room.seats.has(a.seat) && room.seats.size) room.tell(null, JSON.stringify({ here: room.here() }));
    }
    try { ws.close(1000, 'bye'); } catch { /* closed */ }
  }
}
