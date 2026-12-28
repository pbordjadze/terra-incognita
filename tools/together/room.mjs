// The relay's rules for one room (toy-kit's together.rs has the protocol): who is in it (seats from 0, the lowest
// free one), up to its `most`; each text one of them sends goes to the others with its sender's seat. Nothing is
// kept: a room is its sockets while they are open. Shared by the Cloudflare Worker (worker.js, a Durable Object a
// room) and the local relay the checks use (relay.mjs), so the two can't differ.
//
// Round one big screen (toy-kit's together_screen.rs): a socket that asks with `&screen=1` is the room's screen
// while it is in it (the first to ask). From then on the room is a screen's: everyone is told its seat with
// `"screen": <seat>` (-1 while it is away) beside `here`, a pad's texts go to the screen only and the screen's to
// every pad. A room no screen has been in is exactly a friends' room.

export const MOST = 16;
export const MOST_TEXT = 1024;
/** A socket that sends more than this many texts a second has the rest of that second dropped. */
export const PER_SECOND = 40;
const GAME = /^[a-z0-9-]{1,32}$/;
const CODE = /^[BCDFGHJKLMNPQRSTVWXZ]{4}$/;

/** A room's address from a request's path and query: `/v1/<game>/<code>?most=<n>[&screen=1]`; null if it isn't one. */
export function address(pathname, search) {
  const m = /^\/v1\/([^/]+)\/([^/]+)$/.exec(pathname);
  if (!m || !GAME.test(m[1]) || !CODE.test(m[2])) return null;
  const q = new URLSearchParams(search);
  const n = Number(q.get('most') ?? 2);
  const most = Number.isInteger(n) ? Math.min(Math.max(n, 2), MOST) : 2;
  return { room: `${m[1]}/${m[2]}`, most, screen: q.get('screen') === '1' };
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
    /** The screen's seat while it is here, and whether one has been (the room is a screen's). */
    this.screen = null;
    this.screened = false;
  }

  /** A socket arrives; its seat, or null (the room is full: it was told so and should be closed). */
  arrive(socket, most, screen = false) {
    if (this.seats.size === 0) this.most = most;
    let seat = 0;
    while (this.seats.has(seat)) seat++;
    if (seat >= this.most) {
      this.send(socket, JSON.stringify({ full: true }));
      return null;
    }
    this.seats.set(seat, socket);
    if (screen && this.screen === null) {
      this.screen = seat;
      this.screened = true;
    }
    this.send(socket, JSON.stringify({ you: seat, ...this.who() }));
    this.tell(seat, JSON.stringify(this.who()));
    return seat;
  }

  /** A text from `seat`, at `now` (ms), to the others. */
  text(seat, text, now) {
    if (!this.seats.has(seat) || typeof text !== 'string' || text.length === 0 || text.length > MOST_TEXT) return;
    const r = this.rate.get(seat);
    const second = Math.floor(now / 1000);
    if (!r || r.second !== second) this.rate.set(seat, { second, n: 1 });
    else if (++r.n > PER_SECOND) return;
    const m = JSON.stringify({ from: seat, m: text });
    if (!this.screened || seat === this.screen) this.tell(seat, m);
    else if (this.screen !== null) this.send(this.seats.get(this.screen), m);
  }

  /** `seat` left (its socket closed). */
  leave(seat) {
    if (!this.seats.delete(seat)) return;
    this.rate.delete(seat);
    if (this.screen === seat) this.screen = null;
    if (this.seats.size) this.tell(null, JSON.stringify(this.who()));
  }

  /** Who is here: `{here}`, and in a screen's room `{here, screen}`. */
  who() {
    const here = this.here();
    return this.screened ? { here, screen: this.screen ?? -1 } : { here };
  }

  here() {
    return [...this.seats.keys()].sort((a, b) => a - b);
  }

  tell(except, text) {
    for (const [s, socket] of this.seats) if (s !== except) this.send(socket, text);
  }
}
