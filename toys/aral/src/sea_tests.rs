//! The sea's history against what is reported (SOURCES.md): it parts in two, the north fills to the dike's
//! 42 m once the Syr brings it water, shutting the canals brings the south back. Reads the toy's own data (`data/`).

use crate::map::{Map, Meta};
use crate::sea::{Sea, EAST, NORTH, WEST};

fn map() -> Map {
    let meta: Meta =
        serde_json::from_slice(&std::fs::read("data/aral.json").expect("aral.json")).expect("meta");
    Map::new(&meta, &std::fs::read("data/aral.png").expect("aral.png")).expect("map")
}

fn run(sea: &mut Sea, map: &Map, seconds: f64) {
    for _ in 0..(seconds * 60.0) as usize {
        sea.step(&map.hyps, 1.0 / 60.0);
    }
    sea.events.clear();
}

#[test]
fn the_sea_drains_parts_and_the_dike_holds_the_north() {
    let map = map();
    let mut sea = Sea::new(&map.hyps);
    let full: f64 = (0..3).map(|b| map.hyps.area(b, 53.4)).sum();
    assert!((60_000.0..76_000.0).contains(&full), "1960 area {full}");
    let mut parted = false;
    for s in 0..30 {
        run(&mut sea, &map, 1.0);
        parted |= sea.level[NORTH] > sea.level[EAST] + 0.5;
        eprintln!("{s:>2} s  {:.0}  N {:.1}  W {:.1}  E {:.1}  salt N {:.0} W {:.0} E {:.0}  spill {:.2}  dike {:.1}",
            sea.year, sea.level[NORTH], sea.level[WEST], sea.level[EAST], sea.salinity(NORTH), sea.salinity(WEST), sea.salinity(EAST), sea.spill, sea.dike);
    }
    assert!(parted, "the north never parted from the south");
    assert!(sea.dike_holds());
    assert!(sea.level[EAST] < 35.0);
    let (w, e) = (
        map.hyps.area(WEST, sea.level[WEST]),
        map.hyps.area(EAST, sea.level[EAST]),
    );
    eprintln!("west {w:.0} km2, east {e:.0} km2");
    assert!((1200.0..5500.0).contains(&w) && (2000.0..7000.0).contains(&e));
    // the dike holds only what the Syr brings: with its canals all open, the north stays low behind it
    assert!(
        (33.0..38.0).contains(&sea.level[NORTH]),
        "north {}",
        sea.level[NORTH]
    );
    // one of the Syr's canals shut: the north fills to the dike's 42 m
    sea.toggle_gate(1, 0);
    run(&mut sea, &map, 6.0);
    assert!(
        (41.5..42.6).contains(&sea.level[NORTH]),
        "north {}",
        sea.level[NORTH]
    );
    sea.toggle_gate(1, 0);
    // every canal shut: the south comes back
    for r in 0..2 {
        for c in 0..sea.gates[r].len() {
            sea.toggle_gate(r, c);
        }
    }
    let before = sea.level[EAST];
    run(&mut sea, &map, 8.0);
    assert!(
        sea.level[EAST] > before + 5.0,
        "east {before} -> {}",
        sea.level[EAST]
    );
}
