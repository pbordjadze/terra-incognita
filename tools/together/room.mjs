// The relay's rules for one room (toy-kit's together.rs has the protocol): who is in it (seats from 0, the lowest
// free one), up to its `most`; each text one of them sends goes to the others with its sender's seat. Nothing is
// kept: a room is its sockets while they are open. Shared by the Cloudflare Worker (worker.js, a Durable Object a
// room) and the local relay the checks use (relay.mjs), so the two can't differ.
//
// Round one big screen (toy-kit's together_screen.rs): a socket that asks with `&screen=1` is the room's screen
// while it is in it (the newest to ask). From then on the room is a screen's: everyone is told its seat with
// `"screen": <seat>` (-1 while it is away) beside `here`, a pad's texts go to the screen only and the screen's to
// every pad. A room no screen has been in is exactly a friends' room.

export const MOST = 16;
export const MOST_TEXT = 1024;
/** A socket that sends more than this many texts a second has the rest of that second dropped. */
export const PER_SECOND = 40;
/** A phone pings this often (toy-kit's together.rs, PING); one not heard from for STALE ms has gone without a
 * close (a tunnel, a phone asleep) and gives up its seat to a newcomer the room has no other seat for. */
export const STALE = 30000;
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
  constructor(send, drop = () => {}) {
    this.send = send;
    this.drop = drop;
    this.most = 2;
    this.seats = new Map();
    this.rate = new Map();
    /** Each seat's last word (ms): a text, a ping or its arrival. */
    this.heard = new Map();
    /** The screen's seat while it is here, and whether one has been (the room is a screen's). */
    this.screen = null;
    this.screened = false;
  }

  /** A socket arrives at `now` (ms); its seat, or null (the room is full: it was told so and should be closed). */
  arrive(socket, most, now, screen = false) {
    if (this.seats.size === 0) this.most = most;
    let seat = this.free();
    if (seat >= this.most) {
      for (const [s, ws] of this.seats) {
        if (now - (this.heard.get(s) ?? now) > STALE) {
          this.seats.delete(s);
          this.rate.delete(s);
          this.heard.delete(s);
          if (this.screen === s) this.screen = null;
          this.drop(ws);
        }
      }
      seat = this.free();
    }
    if (seat >= this.most) {
      this.send(socket, JSON.stringify({ full: true }));
      return null;
    }
    this.seats.set(seat, socket);
    this.heard.set(seat, now);
    // (the newest to ask is the screen: one whose old socket hasn't been seen to close yet comes back as the
    // screen, and the old seat, if it still speaks, plays as a pad)
    if (screen) {
      this.screen = seat;
      this.screened = true;
    }
    this.send(socket, JSON.stringify({ you: seat, ...this.who() }));
    this.tell(seat, JSON.stringify(this.who()));
    return seat;
  }

  /** A text from `seat` (its socket `socket`), at `now` (ms), to the others. */
  text(seat, socket, text, now) {
    if (this.seats.get(seat) !== socket || typeof text !== 'string' || text.length === 0 || text.length > MOST_TEXT) return;
    this.heard.set(seat, now);
    if (text === 'ping') {
      this.send(this.seats.get(seat), 'pong');
      return;
    }
    const r = this.rate.get(seat);
    const second = Math.floor(now / 1000);
    if (!r || r.second !== second) this.rate.set(seat, { second, n: 1 });
    else if (++r.n > PER_SECOND) return;
    const m = JSON.stringify({ from: seat, m: text });
    if (!this.screened || seat === this.screen) this.tell(seat, m);
    else if (this.screen !== null) this.send(this.seats.get(this.screen), m);
  }

  /** `seat` left (its socket `socket` closed; a socket that lost its seat for going quiet leaves nothing). */
  leave(seat, socket) {
    if (this.seats.get(seat) !== socket) return;
    this.seats.delete(seat);
    this.rate.delete(seat);
    this.heard.delete(seat);
    if (this.screen === seat) this.screen = null;
    if (this.seats.size) this.tell(null, JSON.stringify(this.who()));
  }

  /** Who is here: `{here}`, and in a screen's room `{here, screen}`. */
  who() {
    const here = this.here();
    return this.screened ? { here, screen: this.screen ?? -1 } : { here };
  }

  free() {
    let seat = 0;
    while (this.seats.has(seat)) seat++;
    return seat;
  }

  here() {
    return [...this.seats.keys()].sort((a, b) => a - b);
  }

  tell(except, text) {
    for (const [s, socket] of this.seats) if (s !== except) this.send(socket, text);
  }
}
