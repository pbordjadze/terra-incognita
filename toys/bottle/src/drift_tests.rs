//! The drift on the real sheets: the Gulf Stream carries a bottle off Hatteras tens of kilometres a day to the
//! north-east, the Sargasso Sea's middle barely moves one, eddies part bottles thrown together, and a bottle
//! driven at a coast stops on it.
use super::*;

fn sea() -> Sea {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Globe");
    let c = image::open(root.join("ocean/OceanCurrents.png"))
        .unwrap()
        .to_rgb8();
    let g = image::open(root.join("geo.png")).unwrap().to_rgba8();
    Sea::new(
        c.as_raw(),
        c.width() as usize,
        3,
        g.as_raw(),
        g.width() as usize,
        4,
    )
    .unwrap()
}

/// 2026-12-28 noon UTC, the check's day.
const DAY: f64 = 1_798_459_200.0;
const CALM: Rules = Rules {
    currents: true,
    eddies: false,
    ashore: true,
};

fn drift(sea: &Sea, at: (f64, f64), days: u32, rules: Rules, seed: u64) -> Drift {
    let mut d = Drift::new(at.0, at.1, DAY, seed, rules);
    d.advance(sea, days * PER_DAY, u32::MAX);
    d
}

#[test]
fn the_gulf_stream_carries_a_bottle_off_hatteras_north_east() {
    let sea = sea();
    let d = drift(&sea, (-74.7, 35.4), 10, CALM, 1);
    let km_a_day = km(d.start, d.at) / 10.0;
    assert!(d.end == End::Afloat, "{:?}", d.end);
    assert!(
        (30.0..150.0).contains(&km_a_day),
        "{km_a_day:.0} km a day to {:?}",
        d.at
    );
    assert!(d.at.0 > d.start.0 + 3.0 && d.at.1 > d.start.1, "{:?}", d.at);
}

#[test]
fn the_sargasso_seas_middle_barely_moves_one() {
    let sea = sea();
    let d = drift(&sea, (-60.0, 28.0), 10, CALM, 1);
    assert!(km(d.start, d.at) / 10.0 < 10.0, "{:?}", d.at);
}

#[test]
fn eddies_part_bottles_thrown_together_and_the_same_throw_goes_the_same_way() {
    let sea = sea();
    let rules = Rules::default();
    let a = drift(&sea, (-50.0, 40.0), 60, rules, 7);
    let b = drift(&sea, (-50.0, 40.0), 60, rules, 8);
    let again = drift(&sea, (-50.0, 40.0), 60, rules, 7);
    assert_eq!(a.at, again.at);
    assert!(km(a.at, b.at) > 50.0, "{:.0} km apart", km(a.at, b.at));
    // in slices, the same as all at once
    let mut s = Drift::new(-50.0, 40.0, DAY, 7, rules);
    while s.advance(&sea, 60 * PER_DAY, 37) > 0 {}
    assert_eq!(s.at, a.at);
    assert_eq!(s.track, a.track);
}

#[test]
fn a_bottle_driven_at_the_coast_stops_on_it_and_a_throw_from_land_goes_in_off_the_beach() {
    let sea = sea();
    assert!(sea.is_land(-77.0, 38.9), "Washington is on land");
    assert!(!sea.is_land(-60.0, 28.0));
    // off Florida's east coast the stream runs north along the shore; drifted long enough a bottle among the
    // eddies there comes ashore somewhere
    let ashore = (0..12).any(|s| {
        let d = drift(&sea, (-79.9, 26.5), 365, Rules::default(), s);
        matches!(d.end, End::Ashore(_))
    });
    assert!(ashore);
    let wet = sea.seaward(-75.6, 35.3, 60.0).unwrap();
    assert!(!sea.is_land(wet.0, wet.1));
    // kept off the shore, none beaches
    let off = Rules {
        ashore: false,
        ..Rules::default()
    };
    let d = drift(&sea, (-79.9, 26.5), 120, off, 3);
    assert!(!matches!(d.end, End::Ashore(_)));
}

#[test]
fn with_the_currents_off_only_the_eddies_move_it() {
    let sea = sea();
    let still = Rules {
        currents: false,
        eddies: false,
        ashore: true,
    };
    let d = drift(&sea, (-74.7, 35.4), 30, still, 1);
    assert_eq!(d.at, d.start);
}

#[test]
fn the_months_turn_with_the_date() {
    assert!((month_of(0.0) + 0.5).abs() < 1e-9);
    let mid_july = 1_784_116_800.0; // 2026-07-15
    let m = month_of(mid_july);
    assert!((5.8..6.2).contains(&m), "{m}");
}

#[test]
#[ignore]
fn print_where_hatteras_bottles_go() {
    let sea = sea();
    for s in 0..12 {
        let d = drift(&sea, (-74.7, 35.4), MOST_DAYS, Rules::default(), s);
        let d30 = drift(&sea, (-74.7, 35.4), 30, Rules::default(), s);
        println!(
            "{s}: 30d {:?} {:.0} km; end {:?} at {:?} after {:.0} d",
            d30.at,
            km(d30.start, d30.at),
            d.end,
            d.at,
            d.days()
        );
    }
}
