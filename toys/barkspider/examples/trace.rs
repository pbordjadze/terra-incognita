//! One go traced, event by event: `cargo run --release -p barkspider --example trace -- [go] [seed] [aim]`
//! (aim: drop the web over the post nearest the mayflies, as a reader who read the river would).
use barkspider::play::{Phase, Play};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n: u32 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
    let seed: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(2000);
    let aim = a.get(3).is_some();
    let mut p = Play::new(n, seed, Vec::new(), [true; 3]);
    println!(
        "river {:.1} swarm {:.1} posts {:?}",
        p.go.w,
        p.go.swarm,
        p.go.posts
            .iter()
            .map(|q| (q.x, q.top, q.kind))
            .collect::<Vec<_>>()
    );
    let mut t = 0.0;
    let mut last = p.phase;
    while !p.turned() && t < 300.0 {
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
                p.u_target = ((x - a[0]) / (b[0] - a[0])).clamp(0.04, 0.96);
                p.idle = 0.0;
                if (p.u - p.u_target).abs() < 0.01 {
                    p.held = true;
                    p.release();
                }
            }
        }
        p.run(1.0 / 30.0);
        t += 1.0 / 30.0;
        if std::env::var("TRACE_WEB").is_ok() && ((t * 30.0) as u64).is_multiple_of(60) {
            if let Some(w) = &p.web {
                let inside = p
                    .bugs
                    .b
                    .iter()
                    .filter(|b| (b.p[0] - w.hub[0]).hypot(b.p[1] - w.hub[1]) < w.r)
                    .count();
                let near = p
                    .bugs
                    .b
                    .iter()
                    .filter(|b| (b.p[0] - w.hub[0]).abs() < 3.0)
                    .count();
                println!("{t:6.2}   web hub {:.1?} r {:.2} built {:.2} bugs {} inside {inside} within 3 m {near}", w.hub, w.r, w.built, p.bugs.b.len());
            }
        }
        let evs = std::mem::take(&mut p.events);
        for e in evs {
            println!(
                "{t:6.2} {e:?} perch {:.1} spider {:.1?}",
                p.perch,
                p.spider()
            );
        }
        if std::mem::discriminant(&p.phase) != std::mem::discriminant(&last) {
            println!("{t:6.2}   -> {:?} light {:.2}", p.phase, p.light);
            last = p.phase;
        }
    }
}
