// The relay's rules for one room (toy-kit's together.rs has the protocol): who is in it (seats from 0, the lowest
// free one), up to its `most`; each text one of them sends goes to the others with its sender's seat. Nothing is
// kept: a room is its sockets while they are open. Shared by the Cloudflare Worker (worker.js, a Durable Object a
// room) and the local relay the checks use (relay.mjs), so the two can't differ.
//
// A world's room (`/v1/world-<id>`, toy-kit's world mode: everyone with the toy open, strangers too) is the same
// fan-out with more seats and a budget, since every text that reaches it counts against the Worker's free plan
// (100,000 requests a day, an incoming WebSocket message a twentieth of one; a socket opened, one): each seat is
// paced, the room as a whole is paced (its keeper, the lowest seat, excepted, so the shared world goes on), a seat
// that floods anyway is closed, and past its day's ceiling the room tells everyone it is full and closes, refusing
// newcomers until the next day (UTC). Refused, a phone's toy plays alone without a word. Nothing said is kept: the
// day's count is the one thing a world room remembers (worker.js keeps it in the room's storage).

export const MOST = 8;
export const MOST_TEXT = 1024;
/** A socket that sends more than this many texts a second has the rest of that second dropped. */
export const PER_SECOND = 40;
/** A phone pings this often (toy-kit's together.rs, PING); one not heard from for STALE ms has gone without a
 * close (a tunnel, a phone asleep) and gives up its seat to a newcomer the room has no other seat for. */
export const STALE = 30000;
/** A world's room: its seats, the relay's to set (a phone's `most` is ignored), and the size toys ask for. */
export const WORLD_MOST = 200;
export const WORLD_DEFAULT = 64;
/** Each world seat's pace: texts a second, and the most at once after a quiet spell (toy-kit's line keeps to 4
 * and 8, a little inside these, so lag bunching its texts doesn't cost them). */
export const WORLD_SEAT_RATE = 4;
export const WORLD_SEAT_BURST = 12;
/** The whole world room's pace, its keeper's texts apart: texts a second, and the most at once. */
export const WORLD_ROOM_RATE = 25;
export const WORLD_ROOM_BURST = 50;
/** A world seat with more than this many texts dropped for its pace in a minute is closed (a phone keeping to
 * its pace never comes near). */
export const WORLD_FLOOD = 120;
/** The texts a world room takes in a day (UTC), every one that reaches it counted, kept or dropped; a socket
 * opened counts as 20, as it costs a request. 300,000 is 15,000 of the free plan's 100,000 requests. */
export const WORLD_DAY = 300000;
/** A world phone pings every 20 s (toy-kit's WORLD_PING); one quiet for three of those has gone. */
export const WORLD_STALE = 60000;
const GAME = /^[a-z0-9-]{1,32}$/;
const CODE = /^[BCDFGHJKLMNPQRSTVWXZ]{4}$/;

/** A room's address from a request's path and query: `/v1/<game>/<code>?most=<n>`; null if it isn't one. */
export function address(pathname, search) {
  const w = /^\/v1\/world-([^/]+)$/.exec(pathname);
  if (w) {
    if (!GAME.test(w[1])) return null;
    // (a world's size is the relay's, never a phone's: the first in could otherwise make it a room of two)
    return { room: `world-${w[1]}`, most: WORLD_MOST, world: true };
  }
  const m = /^\/v1\/([^/]+)\/([^/]+)$/.exec(pathname);
  if (!m || !GAME.test(m[1]) || !CODE.test(m[2])) return null;
  const n = Number(new URLSearchParams(search).get('most') ?? 2);
  const most = Number.isInteger(n) ? Math.min(Math.max(n, 2), MOST) : 2;
  return { room: `${m[1]}/${m[2]}`, most, world: false };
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
    /** A world's (`arrive`'s `world`, the first one in): its seats' paces and floods, its own pace, its day. */
    this.world = false;
    this.paced = new Map();
    this.pace = null;
    /** The day (UTC, as days since 1970) and the texts counted in it. */
    this.day = { day: -1, n: 0 };
  }

  /** Counts `cost` against a world room's day at `now`; false once the day's ceiling is past (everyone is then
   * told the room is full, and closed). */
  spend(cost, now) {
    const day = Math.floor(now / 86400000);
    if (this.day.day !== day) this.day = { day, n: 0 };
    const was = this.day.n;
    this.day.n += cost;
    if (this.day.n <= WORLD_DAY) return true;
    if (was <= WORLD_DAY) {
      for (const [s, ws] of [...this.seats]) this.evict(s, ws);
    }
    return false;
  }

  /** Seat `s` (its socket `ws`) told the room is full and closed, its seat freed; no one is told. */
  evict(s, ws) {
    this.send(ws, JSON.stringify({ full: true }));
    this.seats.delete(s);
    this.rate.delete(s);
    this.heard.delete(s);
    this.paced.delete(s);
    this.drop(ws);
  }

  /** A socket arrives at `now` (ms); its seat, or null (the room is full: it was told so and should be closed). */
  arrive(socket, most, now, world = false) {
    if (this.seats.size === 0) {
      this.most = most;
      this.world = world;
    }
    if (this.world && !this.spend(20, now)) {
      this.send(socket, JSON.stringify({ full: true }));
      return null;
    }
    let seat = this.free();
    if (seat >= this.most) {
      const stale = this.world ? WORLD_STALE : STALE;
      for (const [s, ws] of this.seats) {
        if (now - (this.heard.get(s) ?? now) > stale) {
          this.seats.delete(s);
          this.rate.delete(s);
          this.heard.delete(s);
          this.paced.delete(s);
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
    const here = this.here();
    this.send(socket, JSON.stringify({ you: seat, here }));
    this.tell(seat, JSON.stringify({ here }));
    return seat;
  }

  /** A text from `seat` (its socket `socket`), at `now` (ms), to the others. */
  text(seat, socket, text, now) {
    if (this.seats.get(seat) !== socket) return;
    if (this.world && !this.spend(1, now)) return;
    if (typeof text !== 'string' || text.length === 0 || text.length > MOST_TEXT) return;
    this.heard.set(seat, now);
    if (text === 'ping') {
      this.send(this.seats.get(seat), 'pong');
      return;
    }
    const r = this.rate.get(seat);
    const second = Math.floor(now / 1000);
    if (!r || r.second !== second) this.rate.set(seat, { second, n: 1 });
    else if (++r.n > PER_SECOND) return;
    if (this.world && !this.paces(seat, socket, now)) return;
    this.tell(seat, JSON.stringify({ from: seat, m: text }));
  }

  /** Whether a world seat's text may go at `now`: within its pace and the room's (the keeper's, its own only). A
   * seat that floods past WORLD_FLOOD drops in a minute is closed and the others told it went. */
  paces(seat, socket, now) {
    let p = this.paced.get(seat);
    if (!p) { p = { left: WORLD_SEAT_BURST, at: now, minute: Math.floor(now / 60000), dropped: 0 }; this.paced.set(seat, p); }
    const own = take(p, WORLD_SEAT_RATE, WORLD_SEAT_BURST, now);
    this.pace ??= { left: WORLD_ROOM_BURST, at: now };
    const keeper = this.here()[0] === seat;
    if (own && (keeper || take(this.pace, WORLD_ROOM_RATE, WORLD_ROOM_BURST, now))) return true;
    const minute = Math.floor(now / 60000);
    if (p.minute !== minute) { p.minute = minute; p.dropped = 0; }
    if (++p.dropped > WORLD_FLOOD) {
      this.evict(seat, socket);
      if (this.seats.size) this.tell(null, JSON.stringify({ here: this.here() }));
    }
    return false;
  }

  /** `seat` left (its socket `socket` closed; a socket that lost its seat for going quiet leaves nothing). */
  leave(seat, socket) {
    if (this.seats.get(seat) !== socket) return;
    this.seats.delete(seat);
    this.rate.delete(seat);
    this.heard.delete(seat);
    this.paced.delete(seat);
    if (this.seats.size) this.tell(null, JSON.stringify({ here: this.here() }));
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

/** A token bucket `b` ({left, at}): whether one may go at `now`, at `rate` a second and `burst` at most. */
function take(b, rate, burst, now) {
  b.left = Math.min(burst, b.left + Math.max(0, now - b.at) / 1000 * rate);
  b.at = now;
  if (b.left < 1) return false;
  b.left -= 1;
  return true;
}
