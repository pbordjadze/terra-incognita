# Dragon Boats' tools

- `icon.py`: the placeholder icon, cut from a render of `plans/start.json` (its header says how).
- The cut sheet: any plan played with `DRAGONBOATS_SHEET=1` draws every piece large and a paddler in eight
  poses through his stroke instead of the race, to judge the cuts by eye:
  `cd toys && DRAGONBOATS_SHEET=1 cargo run --release -p dragonboats --bin dragonboats-check -- play dragonboats/plans/tv.json build/dragonboats/sheet`
- The race without pictures (`toys/dragonboats/examples/race.rs`): races the red boat, paddled each way a room
  might (its phones idle, wild, ragged or in time; alone, the reader not drumming or drumming steadily), against
  the green boat's home crew, and prints how far ahead or behind red finished; it is how the crews' spirit was
  tuned so that trying always beats doing nothing (SOURCES.md):
  `cd toys && cargo run --release -p dragonboats --example race -- 1 6` (phones in red, races)
- `room_plan.py`: writes `plans/room.json` and `plans/padsound.json` from the beats the drums struck in the last
  play (`DRAGONBOATS_BEATS=1` prints them), so the plan's phones stroke on the drum; its header says how.
  `padsound.json` plays the room's first phone as the plan's own, so its sound is recorded, for mixing into the
  room's film beside the screen's sound.
