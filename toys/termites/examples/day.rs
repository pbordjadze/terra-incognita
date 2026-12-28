//! The mound's day without pictures, for tuning: each strategy played over several seeds and seasons, with
//! the garden's state every two hours and how the go ended.
//!
//!     cd toys && cargo run --release -p termites --example day -- [won-days] [verbose]
use termites::mound::{self, Mound, Phase};

type Policy = fn(&Mound) -> [bool; mound::DOORS];

fn idle(m: &Mound) -> [bool; mound::DOORS] {
    std::array::from_fn(|i| m.doors[i].open)
}

/// One sensible plan: the apex open from late morning to mid-afternoon (the day's stale air), shut in the
/// gusts and at night; one side tunnel shut at night against the cold.
fn sensible(m: &Mound) -> [bool; mound::DOORS] {
    let c = m.clock();
    let mut d = [false, false, false, true, true, true];
    d[mound::APEX] = (10.0..14.0).contains(&c) || (m.stale > 0.0 && m.wind < 0.6);
    if c >= 20.0 || c < 6.0 {
        d[mound::BASE_L] = m.chill == 0.0 && m.tn > 27.0;
    }
    d
}

/// A watcher: answers what the colony shows (alarm) with the obvious fix.
fn watcher(m: &Mound) -> [bool; mound::DOORS] {
    let mut d = idle(m);
    if m.stale > 0.0 || m.heat > 0.0 {
        d[mound::APEX] = m.wind < 0.8;
    }
    if m.dry > 0.0 || m.chill > 0.0 || m.wind > 0.8 {
        d[mound::APEX] = false;
        d[mound::FLANK_L] = false;
        d[mound::FLANK_R] = false;
    }
    if m.chill > 0.0 {
        d[mound::BASE_L] = false;
    }
    if m.heat > 0.0 || m.stale > 0.3 {
        d[mound::BASE_L] = true;
        d[mound::BASE_R] = true;
        d[mound::FOOT] = true;
    }
    d
}

/// An expert: every half second, tries all 64 ways the tunnels could stand for the next stretch of the day
/// and takes the one that hurts the garden least (a bound on what a planner can do).
fn expert(m: &Mound) -> [bool; mound::DOORS] {
    let now = idle(m);
    let mut best = (f64::MAX, now);
    for k in 0..64u32 {
        let want: [bool; mound::DOORS] = std::array::from_fn(|i| k >> i & 1 == 1);
        let mut c = m.clone();
        let mut cost: f64 = 0.0;
        for (i, &w) in want.iter().enumerate() {
            if c.doors[i].open != w {
                c.toggle(i);
                cost += 0.002;
            }
        }
        for _ in 0..90 {
            c.run(1.0 / 15.0);
            if c.phase != Phase::Play {
                break;
            }
        }
        cost += (1.0 - c.health)
            + if matches!(c.phase, Phase::Lost(..)) {
                10.0
            } else {
                0.0
            };
        if cost < best.0 {
            best = (cost, want);
        }
    }
    best.1
}

fn play(name: &str, p: Policy, won: u32, seed: u64, verbose: bool) -> (bool, f64, f64) {
    let mut m = Mound::new(seed);
    m.won = won;
    m.begin(seed);
    m.events.clear();
    let dt = 1.0 / 30.0;
    let mut t: f64 = 0.0;
    let mut next = 0.0;
    let mut taps = 0;
    while m.phase == Phase::Play && t < 200.0 {
        let want = if name == "expert" && (t * 2.0).fract() > 0.07 {
            idle(&m)
        } else {
            p(&m)
        };
        for (i, &w) in want.iter().enumerate() {
            if m.doors[i].open != w {
                m.toggle(i);
                taps += 1;
            }
        }
        m.run(dt);
        t += dt;
        if verbose && m.h >= next {
            println!(
                "  {name} h {:5.1} ta {:5.1} tf {:5.1} tc {:5.1} tn {:5.1} co2 {:4.1}/{:4.1} wet {:.2} q {:+.2} wind {:.2} hp {:.2} {}",
                m.clock(), m.ta, m.tf, m.tc, m.tn, m.cn, m.cm, m.wet, m.q, m.wind, m.health, m.doors.iter().map(|d| if d.open { 'o' } else { '.' }).collect::<String>()
            );
            next = m.h + 1.0;
        }
    }
    let ok = matches!(m.phase, Phase::Won(_));
    if verbose {
        println!(
            "  {name}: {:?} at {:.1} h after {t:.0} s, {taps} taps",
            m.phase,
            m.clock()
        );
    }
    (ok, m.clock(), t)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let won: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
    let verbose = args.get(2).is_some();
    for (name, p) in [
        ("idle", idle as Policy),
        ("sensible", sensible),
        ("watcher", watcher),
        ("expert", expert),
    ] {
        let mut wins = 0;
        let mut ends = Vec::new();
        for seed in 1..=12u64 {
            let (ok, h, t) = play(name, p, won, seed, verbose && seed == 1);
            wins += ok as u32;
            ends.push(format!("{}{:.0}@{:.0}s", if ok { "W" } else { "L" }, h, t));
        }
        println!("{name:9} won {wins}/12  {}", ends.join(" "));
    }
}
