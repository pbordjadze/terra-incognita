//! The game's balance without pictures: for each go number, casts from every perch at many moments of
//! the afternoon, and how many get across (caught on what) or fall; then whole goes left alone.
//! `cd toys && cargo run --release -p barkspider --example balance -- [goes] [seeds]`
use barkspider::play::{Ev, Phase, Play};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let goes: u32 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(6);
    let seeds: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(6);
    for n in 0..goes {
        let mut rows = Vec::new();
        for perch in [3.0, 6.0, 9.0, 12.0, 15.0] {
            let (mut ok, mut water, mut tangle, mut slip, mut total) = (0, 0, 0, 0, 0);
            let mut kinds = std::collections::BTreeMap::new();
            for seed in 0..seeds {
                for k in 0..12 {
                    let mut p = Play::new(n, 1000 + seed, Vec::new(), [true; 3]);
                    p.line = None;
                    p.events.clear();
                    // wait to a moment, then cast from the perch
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
                    total += 1;
                    let mut res = 0;
                    for _ in 0..(60 * 30) {
                        p.run(1.0 / 60.0);
                        for e in p.events.drain(..) {
                            match e {
                                Ev::Water if res == 0 => res = 1,
                                Ev::Tangled if res == 0 => res = 2,
                                Ev::Slipped if res == 0 => res = 3,
                                Ev::Tight(_) if res == 0 => res = 4,
                                Ev::Snagged(k) => *kinds.entry(format!("{k:?}")).or_insert(0) += 1,
                                _ => {}
                            }
                        }
                        if res != 0 && res != 3 {
                            break;
                        }
                    }
                    match res {
                        4 => ok += 1,
                        1 => water += 1,
                        2 => tangle += 1,
                        3 => slip += 1,
                        _ => {}
                    }
                }
            }
            rows.push(format!(
                "perch {perch:>4}: across {:>3}% water {:>3}% tangled {:>3}% slipped {:>3}% {kinds:?}",
                ok * 100 / total,
                water * 100 / total,
                tangle * 100 / total,
                slip * 100 / total
            ));
        }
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
            let (mut caught, mut secs, mut webs, mut tears) = (0, 0.0, 0, 0);
            for seed in 0..seeds {
                let mut p = Play::new(n, 2000 + seed, Vec::new(), [true; 3]);
                let mut t = 0.0;
                while !p.turned() && t < 400.0 {
                    if aim && p.phase == Phase::Across && !p.held {
                        if let Some(l) = p.bridge() {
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
                    }
                    p.run(1.0 / 30.0);
                    t += 1.0 / 30.0;
                    for e in p.events.drain(..) {
                        match e {
                            Ev::Caught(..) => caught += 1,
                            Ev::Anchored => webs += 1,
                            Ev::Tear => tears += 1,
                            _ => {}
                        }
                    }
                }
                secs += t;
                if std::env::var("BAL_SAY").is_ok() {
                    if let Some(w) = &p.web {
                        println!("    seed {seed}: hub {:.1},{:.1} r {:.2} slack {:.2} swarm {:.1} caught {}", w.hub[0], w.hub[1], w.r, w.slack, p.go.swarm, w.caught.len());
                    }
                }
            }
            println!(
                "  {}: {:.0} s a go, webs {webs}/{seeds}, tears {tears}, {:.1} caught a go",
                if aim { "aimed" } else { "alone" },
                secs / seeds as f64,
                caught as f64 / seeds as f64
            );
        }
    }
}
