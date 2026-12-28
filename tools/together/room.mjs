// The relay's rules for one room (toy-kit's together.rs has the protocol): who is in it (seats from 0, the lowest
// free one), up to its `most`; each text one of them sends goes to the others with its sender's seat. Nothing is
// kept: a room is its sockets while they are open. Shared by the Cloudflare Worker (worker.js, a Durable Object a
// room) and the local relay the checks use (relay.mjs), so the two can't differ.

export const MOST = 8;
export const MOST_TEXT = 1024;
/** A socket that sends more than this many texts a second has the rest of that second dropped. */
export const PER_SECOND = 40;
const GAME = /^[a-z0-9-]{1,32}$/;
const CODE = /^[BCDFGHJKLMNPQRSTVWXZ]{4}$/;

/** A room's address from a request's path and query: `/v1/<game>/<code>?most=<n>`; null if it isn't one. */
export function address(pathname, search) {
  const m = /^\/v1\/([^/]+)\/([^/]+)$/.exec(pathname);
  if (!m || !GAME.test(m[1]) || !CODE.test(m[2])) return null;
  const n = Number(new URLSearchParams(search).get('most') ?? 2);
  const most = Number.isInteger(n) ? Math.min(Math.max(n, 2), MOST) : 2;
  return { room: `${m[1]}/${m[2]}`, most };
}

/**
 * One room. `seats` is the room's sockets as the caller holds them (a Map of seat to socket); `send(socket,
 * text)` sends one text. The caller tells it each arrival, text and departure.
 */
export class Room {
  constructor(send) {
    this.send = send;
    this.most = 2;
    this.seats = new Map();
    this.rate = new Map();
  }

  /** A socket arrives; its seat, or null (the room is full: it was told so and should be closed). */
  arrive(socket, most) {
    if (this.seats.size === 0) this.most = most;
    let seat = 0;
    while (this.seats.has(seat)) seat++;
    if (seat >= this.most) {
      this.send(socket, JSON.stringify({ full: true }));
      return null;
    }
    this.seats.set(seat, socket);
    const here = this.here();
    this.send(socket, JSON.stringify({ you: seat, here }));
    this.tell(seat, JSON.stringify({ here }));
    return seat;
  }

  /** A text from `seat`, at `now` (ms), to the others. */
  text(seat, text, now) {
    if (!this.seats.has(seat) || typeof text !== 'string' || text.length === 0 || text.length > MOST_TEXT) return;
    const r = this.rate.get(seat);
    const second = Math.floor(now / 1000);
    if (!r || r.second !== second) this.rate.set(seat, { second, n: 1 });
    else if (++r.n > PER_SECOND) return;
    this.tell(seat, JSON.stringify({ from: seat, m: text }));
  }

  /** `seat` left (its socket closed). */
  leave(seat) {
    if (!this.seats.delete(seat)) return;
    this.rate.delete(seat);
    if (this.seats.size) this.tell(null, JSON.stringify({ here: this.here() }));
  }

  here() {
    return [...this.seats.keys()].sort((a, b) => a - b);
  }

  tell(except, text) {
    for (const [s, socket] of this.seats) if (s !== except) this.send(socket, text);
  }
}
