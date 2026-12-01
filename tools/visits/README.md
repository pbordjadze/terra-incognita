# Terra's visits

The one thing Terra sends anywhere (the owner's choice, November 30, 2026): each time a reader leaves a toy,
which toy, how many seconds, whether it was opened on an earlier day too, and the reader's reaction to it
(loved or meh, and laggy), with the platform and the build. No id of the reader or the device, no time of
day, no address kept. It is how the toys are weighed: which stay, which are mended, which go.

- The app: toy-kit's `chrome.rs` (`Reaction`, `Visit`, `In::React`, `Out::Visit`), Terra's `tally.rs` (the
  tally kept in its save on the device), and each frame's reaction button and sender: `toys/ios/Sources/Reactions.swift`,
  `toys/android/.../Reactions.kt` and `Visits.kt`, `toys/terra-web/index.html` (`sendVisit`).
- The endpoint: `worker.js`, the Cloudflare Worker `terra-visits` on the owner's account
  (`https://terra-visits.paul-bordjadze.workers.dev/v1/visit`, POST only, a visit or a list of up to 16), with
  bindings `DB` (D1 database `terra-visits`) and `LIMIT` (a rate limit, 30 a minute per address, not stored).
  CORS allows the owner's site only. Deploy by the Cloudflare API: `PUT accounts/<id>/workers/scripts/terra-visits`
  with `worker.js` as the module and those bindings. `schema.sql` is the table.
- Reading it: a D1 query through the Cloudflare API (the owner's sessions have the Cloudflare connector), e.g.

  ```sql
  SELECT toy, COUNT(*) AS visits, SUM(seconds) / 60 AS minutes, SUM(again) AS returns,
         SUM(feel = 'love') AS loves, SUM(feel = 'meh') AS mehs, SUM(laggy) AS laggy
  FROM visits GROUP BY toy ORDER BY minutes DESC;
  ```

  A visit carries the reaction as it was when the reader left, so a toy's latest reaction from one phone is in
  its latest visit from that phone; with no id the visits can't be told apart by phone, so count reactions as
  "visits that left it loved", not as readers.

## Privacy

- iPhone: `toys/ios/PrivacyInfo.xcprivacy` lists Product Interaction, not linked to the reader, not tracking, for
  Analytics. The App Store's privacy label (App Store Connect › App Privacy) must say the same before a release
  to the store: Data Used to Track You: none; Data Not Linked to You: Usage Data › Product Interaction, for
  Analytics. TestFlight builds don't show the label.
- Android: the INTERNET permission, for this alone. Google Play's Data safety form, if Terra goes there: App
  activity › App interactions, collected, not shared, not linked, for Analytics.
- Web: the page sends the same to the same endpoint, without cookies or a referrer.

## Checking it

`react_check.cjs` opens a toy in a web build, picks reactions in the menu, goes back to the Earth and prints the
visit the page sent (the endpoint stubbed): its header says how to run it.
