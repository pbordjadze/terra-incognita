// Terra's relay for toys played together (toy-kit's together.rs; tools/together/README.md): a phone opens a
// WebSocket to /v1/<game>/<code>?most=<n> and is in that room with whoever else has the code. Each room is a
// Durable Object (`ROOMS`) that holds only its open sockets, hibernating between texts; it keeps nothing, and
// nothing names a person or a device. The address a socket came from is used only by the rate limit (`LIMIT`).
//
// Deploy: the Cloudflare API (README.md here: the script, its bindings and its migration).

import { address, Room } from './room.mjs';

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

export class Rooms {
  constructor(state) {
    this.state = state;
    // A phone's ping is answered without waking the room; its time is each socket's last word.
    state.setWebSocketAutoResponse(new WebSocketRequestResponsePair('ping', 'pong'));
  }

  /** The room as its sockets say (each holds its seat): rebuilt on each wake, since a hibernated room forgets. */
  room() {
    const room = new Room(
      (ws, text) => { try { ws.send(text); } catch { /* gone */ } },
      (ws) => { try { ws.serializeAttachment({}); ws.close(1001, 'gone quiet'); } catch { /* closed */ } },
    );
    for (const ws of this.state.getWebSockets()) {
      const a = ws.deserializeAttachment();
      if (a && Number.isInteger(a.seat)) {
        room.seats.set(a.seat, ws);
        room.most = a.most;
        if (a.screen) room.screen = a.seat;
        if (a.screened) room.screened = true;
        const pinged = this.state.getWebSocketAutoResponseTimestamp(ws)?.getTime() ?? 0;
        room.heard.set(a.seat, Math.max(a.at ?? 0, pinged));
      }
    }
    return room;
  }

  async fetch(request) {
    const url = new URL(request.url);
    const at = address(url.pathname, url.search);
    const [client, server] = Object.values(new WebSocketPair());
    this.state.acceptWebSocket(server);
    const room = this.room();
    const now = Date.now();
    const seat = room.arrive(server, at.most, now, at.screen);
    if (seat === null) server.close(1008, 'full');
    else {
      server.serializeAttachment({ seat, most: room.most, second: 0, n: 0, at: now, screen: room.screen === seat, screened: room.screened });
      // (the others' sockets learn the room is a screen's, so a woken room still knows when its screen is away,
      // and an earlier screen's socket that is still open stops calling itself the screen)
      if (room.screened) {
        for (const ws of this.state.getWebSockets()) {
          if (ws === server) continue;
          const b = ws.deserializeAttachment();
          if (b && Number.isInteger(b.seat) && (!b.screened || (b.screen && room.screen !== b.seat))) {
            ws.serializeAttachment({ ...b, screened: true, screen: room.screen === b.seat });
          }
        }
      }
    }
    return new Response(null, { status: 101, webSocket: client });
  }

  async webSocketMessage(ws, text) {
    const a = ws.deserializeAttachment();
    if (!a || typeof text !== 'string') return;
    const room = this.room();
    // (the rate is kept on the socket: a woken room's own is new)
    room.rate.set(a.seat, { second: a.second, n: a.n });
    const now = Date.now();
    room.text(a.seat, ws, text, now);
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
      else if (!room.seats.has(a.seat) && room.seats.size) room.tell(null, JSON.stringify(room.who()));
    }
    try { ws.close(1000, 'bye'); } catch { /* closed */ }
  }
}
