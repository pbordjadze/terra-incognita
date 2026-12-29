# Dragon Boats' tools

- `icon.py`: the placeholder icon, cut from a render of `plans/start.json` (its header says how).
- The cut sheet: any plan played with `DRAGONBOATS_SHEET=1` draws every piece large and a paddler in eight
  poses through his stroke instead of the race, to judge the cuts by eye:
  `cd toys && DRAGONBOATS_SHEET=1 cargo run --release -p dragonboats --bin dragonboats-check -- play dragonboats/plans/tv.json build/dragonboats/sheet`
- The race without pictures (`toys/dragonboats/examples/race.rs`): races two village crews, each scattered
  about the drum by its own spread (seconds), and prints who finished first, when, and how far behind the other
  was; it is how the cost of a stroke off the drum was tuned (SOURCES.md):
  `cd toys && cargo run --release -p dragonboats --example race -- 0.02 0.1 5`
