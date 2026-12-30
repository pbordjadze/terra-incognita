# Terra's relay for toys played together

Toys that friends play on separate phones (toy-kit's `together.rs`, `Toy::together`) meet through this relay: a
phone opens a WebSocket to `/v1/<game>/<code>?most=<n>` and is in that room with whoever else has the code. It
is the second thing Terra sends anywhere (the owner's choice, Dec 28 2026; CLAUDE.md › Rules), and only once
the reader starts or joins a game. It keeps nothing: a room is its open sockets, gone when the last one leaves.
Nothing names a person or a device; the address a socket came from is used only by the rate limit.

## The rules (`room.mjs`, the same in `toy-kit`'s `together_relay.rs`)

- A code is four of `BCDFGHJKLMNPQRSTVWXZ`; a game is `[a-z0-9-]{1,32}`; `most` is 2 to 8 (default 2).
- Seats count from 0, the lowest free seat first. On joining a phone hears `{"you":n,"here":[..]}`; everyone
  hears `{"here":[..]}` when someone comes or goes; a full room answers `{"full":true}` and closes.
- A phone sends raw text up to 1024 bytes; the others hear `{"from":n,"m":"<text>"}`. Nobody hears their own.
- 40 texts a second per socket; past that they are dropped. New sockets: 60 a minute per address.

## World rooms (toy-kit's world mode)

A world toy (`Together::world`) opens `/v1/world-<id>?most=<n>` by itself while it is open: the room `world-<id>`,
everyone with the toy open, strangers too. Off in every shipping build (toy-kit's `world` feature) until the owner
turns it on. The same fan-out, nothing kept but the day's count, with a budget so one room can't spend the free
plan (`room.mjs` has the numbers):

- 200 seats, the relay's number (a phone's `most` is ignored, so the first in can't shrink the room); at most 3 of
  them from one address (the Worker keeps a one-way hash of it on that live socket only); the per-socket 40 a second
  and 1024 bytes hold as above;
- each seat paced to 4 texts a second, 12 at once; the room as a whole to 25 a second, 50 at once, the keeper's (the
  lowest seat's) texts apart, so the shared world goes on; past either, texts are dropped;
- a seat with more than 120 texts dropped in a minute is told `{"full":true}` and closed;
- every text reaching the room counts against its day (UTC), dropped or not, and a socket opened counts 20; past
  300,000 (15,000 requests) everyone is told `{"full":true}` and closed, and newcomers are refused until the next
  day. The Worker keeps that count in the room's storage (`day`, written every 256 and once at the ceiling); the
  local relay forgets it when a room empties;
- a seat quiet for 60 s gives way to a newcomer the room has no other seat for (phones ping every 20 s).

The keeper (the lowest seat) is trusted with the shared world: in a world room that can be a stranger, who can
rewrite what everyone sees of it, within the paces above and the toy's own checks of every message. Toys keep
that world small and harmless (a nest, a herd), never anyone's words.

A refused or unreachable world leaves the toy playing alone, without a word. Pings are answered by the Worker's
auto-response without waking the room; whether Cloudflare counts them as requests isn't settled in its docs, so the
ceiling assumes they might.

## Where it runs

The Cloudflare Worker `terra-together` on the owner's account (free plan), at
`wss://terra-together.paul-bordjadze.workers.dev` (the frames' default; the web page takes `?relay=ws://…` for
a local relay only). Each room is a Durable Object (`Rooms`, SQLite-backed as the free plan needs) using the
WebSocket Hibernation API, so an idle room costs nothing. The free plan refuses past its daily limits (100,000
requests; WebSocket messages count 20 to 1) rather than billing.

Deploy (a redeploy drops live rooms): `PUT accounts/<id>/workers/scripts/terra-together` as multipart, with
`worker.js` and `room.mjs` as `application/javascript+module` and this metadata, then
`POST …/scripts/terra-together/subdomain` with `{"enabled":true}` once:

```json
{"main_module":"worker.js","compatibility_date":"2026-12-01",
 "bindings":[{"type":"durable_object_namespace","name":"ROOMS","class_name":"Rooms"},
             {"type":"ratelimit","name":"LIMIT","namespace_id":"7101","simple":{"limit":60,"period":60}}],
 "migrations":{"new_tag":"v1","new_sqlite_classes":["Rooms"]}}
```

A later deploy leaves `migrations` out unless a class changes.

## Checking it

- `node tools/together/relay.mjs [--port 8787] [--lag 0.1]`: the same relay on this machine, no dependencies.
- `node tools/together/relay_check.mjs [ws://127.0.0.1:8787]`: three sockets through a running relay (seats, a
  full room, texts, the flood limit, leaving and coming back, a bad code), then thirty in a world's room (the
  keeper handing over, each seat's pace and the room's, junk), and the world's day, flood and quiet seats in memory. Against the Worker from a cloud
  session: `NODE_USE_ENV_PROXY=1 NODE_EXTRA_CA_CERTS=~/.ccr/ca-bundle.crt node tools/together/relay_check.mjs
  wss://terra-together.paul-bordjadze.workers.dev`.
- A toy's own check plays a second phone through an in-memory relay (`"friend"` in a plan; docs/kit.md).
