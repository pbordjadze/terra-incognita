//! The game's balance without pictures: for each go number, casts from every perch at many moments of
//! the afternoon, and how many get across (caught on what) or fall; then whole goes left alone.
//! `cd toys && cargo run --release -p barkspider --example balance -- [goes] [seeds]`
use barkspider::play::{Ev, Phase, Play};
use std::collections::BTreeMap;

/// What became of one cast: 0 nothing yet, 1 water, 2 tangled, 3 slipped, 4 across.
fn outcome(e: &Ev, res: u8) -> u8 {
    match e {
        Ev::Water if res == 0 => 1,
        Ev::Tangled if res == 0 => 2,
        Ev::Slipped if res == 0 => 3,
        Ev::Tight(_) if res == 0 => 4,
        _ => res,
    }
}

/// One cast from a perch after waiting `k` steps of half a second into the go.
fn cast(n: u32, seed: u64, k: u32, perch: f64, kinds: &mut BTreeMap<String, u32>) -> u8 {
    let mut p = Play::new(n, 1000 + seed, Vec::new(), [true; 3]);
    p.line = None;
    p.events.clear();
    for _ in 0..(k * 30 + 60) {
        p.run(1.0 / 60.0);
    }
    p.line = None;
    p.lost.clear();
    p.phase = Phase::Perch;
    p.perch = perch;
    p.target = perch;
    p.events.clear();
    p.cast();
    let mut res = 0;
    for _ in 0..(60 * 30) {
        p.run(1.0 / 60.0);
        for e in p.events.drain(..) {
            if let Ev::Snagged(k) = e {
                *kinds.entry(format!("{k:?}")).or_insert(0) += 1;
            }
            res = outcome(&e, res);
        }
        if res != 0 && res != 3 {
            break;
        }
    }
    res
}

/// Casts from every perch at many moments, as one line a perch.
fn casts(n: u32, seeds: u64) -> Vec<String> {
    let mut rows = Vec::new();
    for perch in [3.0, 6.0, 9.0, 12.0, 15.0] {
        let mut count = [0u32; 5];
        let mut kinds = BTreeMap::new();
        for seed in 0..seeds {
            for k in 0..12 {
                count[cast(n, seed, k, perch, &mut kinds) as usize] += 1;
            }
        }
        let total: u32 = count.iter().sum();
        let pc = |i: usize| count[i] * 100 / total;
        rows.push(format!(
            "perch {perch:>4}: across {:>3}% water {:>3}% tangled {:>3}% slipped {:>3}% {kinds:?}",
            pc(4),
            pc(1),
            pc(2),
            pc(3)
        ));
    }
    rows
}

/// Walks her along the bridge to the post nearest the swarm and lets go there.
fn aim_at_swarm(p: &mut Play) {
    if p.phase != Phase::Across || p.held {
        return;
    }
    let Some(l) = p.bridge() else { return };
    let (a, b) = (l.p[0], l.end());
    let sw = p.go.swarm;
    let x =
        p.go.posts
            .iter()
            .map(|q| q.x)
            .min_by(|x, y| (x - sw).abs().total_cmp(&(y - sw).abs()))
            .unwrap_or(sw);
    p.u_target = ((x - a[0]) / (b[0] - a[0])).clamp(0.05, 0.95);
    p.idle = 0.0;
    if (p.u - p.u_target).abs() < 0.01 {
        p.held = true;
        p.release();
    }
}

/// Whole goes, left alone or aimed, summed over the seeds: (caught, seconds, webs, tears, wins).
fn whole(n: u32, seeds: u64, aim: bool) -> (u32, f64, u32, u32, u32) {
    let (mut caught, mut secs, mut webs, mut tears, mut wins) = (0, 0.0, 0, 0, 0);
    for seed in 0..seeds {
        let mut p = Play::new(n, 2000 + seed, Vec::new(), [true; 3]);
        let mut t = 0.0;
        while !p.turned() && t < 400.0 {
            if aim {
                aim_at_swarm(&mut p);
            }
            p.run(1.0 / 30.0);
            t += 1.0 / 30.0;
            for e in p.events.drain(..) {
                match e {
                    Ev::Caught(..) => caught += 1,
                    Ev::Anchored => webs += 1,
                    Ev::Tear => tears += 1,
                    Ev::Won => wins += 1,
                    _ => {}
                }
            }
        }
        secs += t;
        if std::env::var("BAL_SAY").is_ok() {
            if let Some(w) = &p.web {
                let (h, r, sl) = (w.hub, w.r, w.slack);
                println!(
                    "    seed {seed}: hub {:.1},{:.1} r {r:.2} slack {sl:.2} swarm {:.1} caught {}",
                    h[0],
                    h[1],
                    p.go.swarm,
                    w.caught.len()
                );
            }
        }
    }
    (caught, secs, webs, tears, wins)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let goes: u32 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(6);
    let seeds: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(6);
    for n in 0..goes {
        let rows = casts(n, seeds);
        let g = Play::new(n, 1000, Vec::new(), [true; 3]).go;
        println!(
            "go {n}: river {:.1} m, wind {:.2} ± {:.2}, rain {}",
            g.w, g.wind.mean, g.wind.amp, g.rain
        );
        for r in rows {
            println!("  {r}");
        }
        // left alone, a whole go; then with the web dropped by the swarm
        for aim in [false, true] {
            let (caught, secs, webs, tears, wins) = whole(n, seeds, aim);
            println!(
                "  {}: {:.0} s a go, webs {webs}/{seeds}, tears {tears}, won {wins}/{seeds}, {:.1} caught a go",
                if aim { "aimed" } else { "alone" },
                secs / seeds as f64,
                caught as f64 / seeds as f64
            );
        }
    }
}
