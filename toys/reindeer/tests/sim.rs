//! The herd's go without pictures: `cargo test --release -p reindeer --test sim -- --nocapture`.

use reindeer::herd::At;
use reindeer::sim::{End, Phase, Sim};

fn status(s: &Sim) -> String {
    let edge = s
        .herd
        .iter()
        .filter(|d| d.at == At::Land && d.balked > 0.0)
        .count();
    format!(
        "t {:5.1} land {:2} edge {:2} water {:2} ashore {:2} home {:2} boat ({:6.1},{:6.1}) lead ({:6.1},{:6.1}) turned {}",
        s.t,
        s.count(At::Land),
        edge,
        s.count(At::Water),
        s.count(At::Ashore),
        s.count(At::Home),
        s.boat.p[0],
        s.boat.p[1],
        s.herd[0].p[0],
        s.herd[0].p[1],
        s.turned
    )
}

/// Plays goes untouched until `goes` have ended; returns their endings.
fn untouched(seed: u64, goes: usize, say: bool) -> Vec<End> {
    let mut s = Sim::new(seed);
    let mut ends = Vec::new();
    let mut last = Phase::Play;
    let mut k = 0;
    while ends.len() < goes && k < 60 * 60 * 30 {
        s.run(1.0 / 60.0);
        k += 1;
        if say && k % 300 == 0 && s.playing() {
            println!("{}", status(&s));
        }
        if let Phase::Over(e, _) = s.phase {
            if !matches!(last, Phase::Over(..)) {
                if say {
                    println!("go {} ended {:?} at {:.1}s", s.go, e, s.t);
                }
                ends.push(e);
            }
        }
        last = s.phase;
    }
    ends
}

#[test]
fn a_go_left_alone_ends_and_the_next_begins() {
    let ends = untouched(0x5EED_2026, 4, true);
    assert_eq!(ends.len(), 4, "every go ends by itself");
}

#[test]
fn a_newcomer_left_alone_mostly_brings_the_first_herd_over() {
    let mut wins = 0;
    for seed in 1..=12 {
        let e = untouched(seed, 1, false);
        if e.first() == Some(&End::Across) {
            wins += 1;
        }
    }
    println!("first goes across untouched: {wins} of 12");
    assert!(wins >= 7, "the first go is gentle: {wins} of 12");
}

#[test]
#[ignore] // a look at the toy's own opening, stepped as the frames step it
fn opening_as_the_toy_runs_it() {
    let mut s = Sim::new(0x5EED_2026);
    s.run(0.5);
    for _ in 0..10 {
        s.run(0.3);
    }
    for k in 0..(24 * 40) {
        s.run(1.0 / 24.0);
        if k % 120 == 0 {
            println!("{}", status(&s));
        }
    }
}

/// Plays go `go` (after `wins`) to its end, steered or not; how it ended, how many were swept, and
/// how many there were.
fn one_go(seed: u64, go: u32, wins: u32, steer: bool) -> (End, usize, usize) {
    let mut s = Sim::new(seed);
    s.begin(go, wins);
    let mut came: Vec<Option<f64>> = vec![None; s.herd.len()];
    for _ in 0..(60 * 130) {
        if steer && s.playing() {
            lead_well(&mut s);
        }
        s.run(1.0 / 60.0);
        for (c, d) in came.iter_mut().zip(&s.herd) {
            if c.is_none() && matches!(d.at, At::Ashore | At::Home) {
                *c = Some(d.p[0] - s.water.beach);
            }
        }
        if let Phase::Over(e, _) = s.phase {
            let swept = s.herd.iter().filter(|d| d.swept).count();
            if std::env::var("SAY").is_ok() {
                let mut xs: Vec<i64> = came.iter().flatten().map(|x| *x as i64).collect();
                xs.sort_unstable();
                let left: Vec<String> = s
                    .herd
                    .iter()
                    .filter(|d| d.at == At::Water)
                    .map(|d| {
                        format!(
                            "({:.0},{:.0} c{:.0})",
                            d.p[0] - s.water.beach,
                            d.p[1],
                            d.circling
                        )
                    })
                    .collect();
                println!(
                    "  steer {steer} tide {:.1} half {:.0} t {:.0} landed at {xs:?} still in {left:?}",
                    s.water.tide, s.water.half, s.t
                );
            }
            return (e, swept, s.herd.len());
        }
    }
    (End::Milled, 0, s.herd.len())
}

/// A good lead: hold the lead by the shore while the herd strings in, then take it across up into
/// the current, ringing now and then for the stragglers.
fn lead_well(s: &mut Sim) {
    let lead = s.herd[0].p;
    let w = s.water;
    let left = (w.far(w.beach) - lead[1]).max(0.0);
    // the tide builds as they cross: aim for the current it will be
    let tide = w.tide_now().abs().max(w.tide.abs());
    let up = -w.tide.signum() * (tide * 0.6 * left / 12.0).min(300.0);
    let target = if s.count(At::Land) > 0 {
        [lead[0], (lead[1] + 6.0).min(40.0)]
    } else {
        [w.beach + up, lead[1] + 40.0]
    };
    s.steer(target, true);
    if ((s.t * 60.0) as u64).is_multiple_of(600) {
        s.ring();
    }
}

#[test]
fn later_goes_need_a_plan() {
    let (mut alone, mut led) = (0, 0);
    for seed in 1..=6u64 {
        for go in [6u32, 9, 12] {
            let a = one_go(seed, go, go / 2, false);
            let b = one_go(seed, go, go / 2, true);
            println!("seed {seed} go {go}: alone {a:?}, led {b:?}");
            alone += usize::from(a.0 == End::Across);
            led += usize::from(b.0 == End::Across);
        }
    }
    println!("harder goes across: alone {alone} of 18, led {led} of 18");
    assert!(led > alone, "a good lead does better than none");
}

#[test]
#[ignore] // a look at one harder go, untouched
fn one_harder_go() {
    let mut s = Sim::new(1);
    s.begin(6, 3);
    println!(
        "tide {:.1} wind {:.1} beach {:.0} half {:.0} herd {}",
        s.water.tide,
        s.water.wind,
        s.water.beach,
        s.water.half,
        s.herd.len()
    );
    for k in 0..(60 * 115) {
        s.run(1.0 / 60.0);
        if k % 600 == 0 {
            println!("{}", status(&s));
            let w: Vec<String> = s
                .herd
                .iter()
                .filter(|d| d.at == At::Water)
                .take(6)
                .map(|d| format!("({:.0},{:.0} c{:.1})", d.p[0], d.p[1], d.circling))
                .collect();
            println!("   {}", w.join(" "));
        }
    }
}

#[test]
#[ignore] // how fast a go runs as it goes: `-- --ignored hurry_tail --nocapture`
fn hurry_tail() {
    let mut s = Sim::new(0x5EED_2026);
    s.begin(9, 4);
    let mut real = 0.0;
    for k in 0..(60 * 140) {
        let h = s.hurry();
        s.run(h / 60.0);
        real += 1.0 / 60.0;
        if k % 300 == 0 {
            println!("real {real:5.1} hurry {h} {}", status(&s));
        }
        if !s.playing() {
            println!("ended at real {real:.1}: {:?}", s.phase);
            break;
        }
    }
}
