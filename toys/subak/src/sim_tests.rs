//! The year's balance: the plays a newcomer and a planner make, and what each harvests.
use crate::sim::*;

/// Plays a year: `plan` gives, for each field, when it is planted (None: left to itself).
fn play(kind: Kind, seed: u64, plan: &dyn Fn(usize, usize) -> Option<f64>) -> Year {
    let mut y = Year::new(kind, seed);
    let n = y.fields.len();
    while !y.over() {
        for i in 0..n {
            if let Some(at) = plan(i, n) {
                if y.t >= at {
                    y.plant(i, true);
                }
            }
        }
        let pace = y.pace();
        y.step(pace / 60.0);
        y.events.clear();
    }
    y
}

fn show(name: &str, y: &Year) -> String {
    let h: Vec<String> = y
        .fields
        .iter()
        .map(|f| format!("{:.2}({:.2}p {:.2}d)", f.harvest(), f.harm, f.dry))
        .collect();
    let worst = y.fields.iter().map(|f| f.harvest()).fold(1.0, f64::min);
    let _ = h;
    format!("{name}:{}{:.2}", if y.gold() { "GOLD" } else { "-" }, worst)
}

#[test]
#[ignore] // a table for tuning, read by eye: cargo test -p subak --lib -- --ignored --nocapture table
fn table() {
    for level in 0..7 {
        for seed in 1..3u64 {
            let k = Kind::of(level, seed);
            let mut row = format!(
                "L{level} s{seed} n{} cap{:.1} dry{} p{:?} |",
                k.n,
                k.cap,
                k.dry,
                k.pests_in.map(|p| p.0)
            );
            row += &format!(" {}", show("together", &play(k, seed, &|_, _| Some(1.0))));
            row += &format!(" {}", show("alone", &play(k, seed, &|_, _| None)));
            for gap in [5.0, 7.0] {
                let two = play(k, seed, &move |i, n| {
                    Some(if i < n / 2 { 1.0 } else { 1.0 + gap })
                });
                row += &format!(" {}", show(&format!("two+{gap}"), &two));
                let three = play(k, seed, &move |i, n| Some(1.0 + gap * (3 * i / n) as f64));
                row += &format!(" {}", show(&format!("three+{gap}"), &three));
            }
            let stagger = play(k, seed, &|i, _| Some(1.0 + 3.0 * i as f64));
            row += &format!(" {}", show("stagger3", &stagger));
            println!("{row}");
        }
    }
}

#[test]
fn a_newcomer_planting_together_wins_the_first_year() {
    for seed in 1..20 {
        assert!(
            play(Kind::of(0, seed), seed, &|_, _| Some(1.0)).gold(),
            "seed {seed}"
        );
    }
}

#[test]
fn left_alone_the_first_year_is_lost() {
    let lost = (1..20)
        .filter(|&s| !play(Kind::of(0, s), s, &|_, _| None).gold())
        .count();
    assert!(lost >= 15, "{lost}");
}

#[test]
fn every_year_ends() {
    for level in 0..12 {
        let y = play(Kind::of(level, 3), 3, &|_, _| None);
        assert!(y.over() && y.done.is_some());
    }
}

#[test]
#[ignore] // cargo test -p subak --lib -- --ignored --nocapture detail
fn detail() {
    let k = Kind::of(1, 1);
    for (name, y) in [
        ("together", play(k, 1, &|_, _| Some(1.0))),
        (
            "two+6",
            play(k, 1, &|i, n| Some(if i < n / 2 { 1.0 } else { 7.0 })),
        ),
        (
            "three+6",
            play(k, 1, &|i, n| Some(1.0 + 6.0 * (3 * i / n) as f64)),
        ),
    ] {
        println!("{name}");
        for f in &y.fields {
            println!(
                "  planted {:?} harvest {:.2} harm {:.2} dry {:.2}",
                f.planted.map(|p| (p * 10.0).round() / 10.0),
                f.harvest(),
                f.harm,
                f.dry
            );
        }
    }
}

/// Every plan of up to three runs of neighbours planted together, in any order, a gap apart: how many win.
fn solutions(level: u32, seed: u64) -> (usize, usize, String) {
    let k = Kind::of(level, seed);
    let n = k.n;
    let (mut wins, mut tried, mut best) = (0, 0, (0.0, String::new()));
    let orders: [[usize; 3]; 6] = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for a in 1..=n {
        for b in a..=n {
            let blocks = [0..a, a..b, b..n];
            for g in [3.0, 4.0, 5.0, 6.0, 7.0] {
                for o in &orders {
                    tried += 1;
                    let starts: Vec<f64> = (0..n)
                        .map(|i| {
                            let blk = blocks.iter().position(|r| r.contains(&i)).unwrap_or(0);
                            1.0 + g * o[blk] as f64
                        })
                        .collect();
                    let y = play(k, seed, &|i, _| Some(starts[i]));
                    let worst = y.fields.iter().map(|f| f.harvest()).fold(1.0, f64::min);
                    if y.gold() {
                        wins += 1;
                    }
                    if worst > best.0 {
                        best = (
                            worst,
                            format!("cuts {a},{b} gap {g} order {o:?} worst {worst:.2}"),
                        );
                    }
                }
            }
        }
    }
    (wins, tried, best.1)
}

#[test]
#[ignore] // cargo test -p subak --lib -- --ignored --nocapture winnable
fn winnable() {
    for level in 0..9 {
        for seed in 1..4u64 {
            let (w, t, best) = solutions(level, seed);
            println!(
                "L{level} s{seed} {:?}: {w}/{t} win; best {best}",
                Kind::of(level, seed)
            );
        }
    }
}
