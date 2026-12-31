# Terra's visits

The one thing Terra sends anywhere (the owner's choice, November 30, 2026; widened December 28: "lots of data
collection ... because that will help us make this better"): each time a reader leaves a toy, which toy, how many
seconds, whether it was opened on an earlier day too, the reader's reaction to it (loved or meh, and laggy), how
it was played as counts and how smoothly it ran; and three notes besides: each card raised on the Earth, each
time the app was in front, each toy that couldn't open. With the platform, the build, the system's major version
and the screen's size. No id of the reader or the device, no time of day, no address kept. It is how the toys are
weighed: which stay, which are mended, which go.

## What a row holds

- **visits**: as before, plus `left` (back, pinch, away), `close_ms` (the way back to the Earth answering), `wait_ms` (the touch that asked to go in to the toy
  open), `screen` (small, large), `os`, and toy-kit's `play::Play`: `first_touch_ms`, `touches`, `sheet`,
  `museum`, `show_me`, `demo` (watched, cut), `flips`, `off`, `fps`, `slow` (percent of frames over 50 ms),
  `rounds`, `best`, `players`, `hosted`, `joined`, `failed`, and from December 29 `gpu_ms` and `gpu_slow_ms`
  (a frame's time on the GPU's clock, median and 1-in-20, from the frame core's timestamps where the device has
  WebGPU's `timestamp-query`: `toy-kit/src/gpu/timer.rs`; first work to last, so on an idle GPU the CPU's time
  making the frame is in it: an upper bound on the GPU's own, and the frame's whole cost) and `hot` (the
  hottest thermal state, 0–3, from the frame's `In::Heat`: iOS and Android 10 on). The kit measures all of it at its `Host`
  (`toy-kit/src/play.rs`) for whatever toy a host holds, so no toy does anything; a game adds what only it
  knows with `ctx.round_over(score, players)` and `ctx.linked(Link::…)`.
- **cards** (`toys/terra/src/notes.rs`): toy, `how` (light, reader, link), `seconds` up, `opened`, `warm_ms`.
- **sessions**: `seconds`, `cards`, `opened`, `first` (before the reader's first touch ever), and the Earth's own
  `touches`, `first_touch_ms`, `fps`, `slow`, `gpu_ms`, `gpu_slow_ms`, `screen` (all of the Earth's own
  stretch), and `hot`, the hottest over the whole time in front, toys included.
- **troubles**: toy, `what` (gpu, gpu-late, error).
- Every row: `platform`, `build`, `os`, and from December 29 `tier`, the phone's rough group, added by the frame:
  iPhone by chip from the model identifier's first number (`a12-a13`, `a14-a15`, `a16-a17`, `a18+`; nothing on
  an iPad or the Simulator), Android by memory (`low` where the system says so, else `mem-lt4`, `mem-4-8`,
  `mem-8+`), the web the same groups from Chrome's `navigator.deviceMemory` (Safari and Firefox give nothing).
  Never the model itself.

Rows from before December 28 have NULL in the new columns. Free plan: a visit or a session is a request, cards
wait to go with one (or eight together), so a reader makes a few requests a minute at most.

- The app: toy-kit's `chrome.rs` (`Reaction`, `Visit`, `In::React`, `Out::Visit`), Terra's `tally.rs` (the
  tally kept in its save on the device), and each frame's reaction button and sender: `toys/ios/Sources/Reactions.swift`,
  `toys/android/.../Reactions.kt` and `Visits.kt`, `toys/terra-web/index.html` (`sendVisit`).
- The endpoint: `worker.js`, the Cloudflare Worker `terra-visits` on the owner's account
  (`https://terra-visits.paul-bordjadze.workers.dev/v1/visit`, POST only, a visit or a list of up to 16), with
  bindings `DB` (D1 database `terra-visits`) and `LIMIT` (a rate limit, 30 a minute per address, not stored).
  CORS allows the owner's site only. Deploy by the Cloudflare API: `PUT accounts/<id>/workers/scripts/terra-visits`
  with `worker.js` as the module and those bindings. `schema.sql` is the table.
- The database: `schema.sql` is the whole of it; the one live since November 30 takes `migrations/` in order
  (`migrations/2026-12-28-play.sql` before the worker that writes the new columns is deployed: the old worker
  refuses a batch with a card in it, and keeps a visit's old fields only; then `migrations/2026-12-29-speed.sql`
  before the worker that keeps `gpu_ms`, `hot` and `tier`: until then the live worker drops those three fields
  and keeps the rest of the row, so the order matters less than the first time).
- The report: `report.py` (one page: loved, left quickly, runs badly, passed over on the Earth, each platform,
  frame rate by device, room to spare by phone group). `report.py queries` prints the SQL to run on D1; `report.py html results.json out.html`
  makes the page; `report.py check` runs it on made-up rows.
- Reading it by hand: a D1 query through the Cloudflare API (the owner's sessions have the Cloudflare connector), e.g.

  ```sql
  SELECT toy, COUNT(*) AS visits, SUM(seconds) / 60 AS minutes, SUM(again) AS returns,
         SUM(feel = 'love') AS loves, SUM(feel = 'meh') AS mehs, SUM(laggy) AS laggy
  FROM visits GROUP BY toy ORDER BY minutes DESC;
  ```

  A visit carries the reaction as it was when the reader left, so a toy's latest reaction from one phone is in
  its latest visit from that phone; with no id the visits can't be told apart by phone, so count reactions as
  "visits that left it loved", not as readers.

## Privacy

- iPhone: `toys/ios/PrivacyInfo.xcprivacy` lists Product Interaction and Performance Data, not linked to the
  reader, not tracking, for Analytics. The App Store's privacy label (App Store Connect › App Privacy) must say
  the same before a release to the store: Data Used to Track You: none; Data Not Linked to You: Usage Data ›
  Product Interaction, and Diagnostics › Performance Data, for Analytics. TestFlight builds don't show the label.
- Android: the INTERNET permission, for this alone. Google Play's Data safety form, if Terra goes there: App
  activity › App interactions, and App info and performance › Diagnostics, collected, not shared, not linked,
  for Analytics.
- Web: the page sends the same to the same endpoint, without cookies or a referrer.

## Checking it

`node tools/visits/worker_check.mjs` runs the worker on every kind of row against the schema and the migration
(Node's own SQLite for D1). `python3 tools/visits/report.py check` runs the report on made-up rows.
`react_check.cjs` opens a toy in a web build, picks reactions in the menu, goes back to the Earth and prints the
visit the page sent (the endpoint stubbed): its header says how to run it. `web_visit_check.cjs` (here) opens a
toy in a web build, touches it, goes back and fails if no visit came or a row carries a key `worker.js` doesn't
keep; it prints the rows, so whether that browser timed the GPU shows.
