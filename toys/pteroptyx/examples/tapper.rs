//! A steady tapper for a plan: plays the toy's opening river headless at the plan's frame rate, and on
//! each flash of the leftmost tree taps a firefly in the tree that agrees with it least, until the river
//! is one; prints the taps as a plan's events (points, at a 1179×2556 phone at 3 pixels a point).
//!
//!     cd toys && cargo run --release -p pteroptyx --example tapper -- [fps] [seconds] > /tmp/taps.json
//!
//! (plans/night.json's events came from it: the river won, its dawn, a star and the next night.)
use pteroptyx::cel::View;
use pteroptyx::river::{toward, River, Rng, PATCHES_A_TREE};

fn main() {
    let args: Vec<f64> = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse().ok())
        .collect();
    let fps = args.first().copied().unwrap_or(24.0);
    let seconds = args.get(1).copied().unwrap_or(60.0);
    let mut r = pteroptyx::opening();
    let view = View::new(1179.0, 2556.0, 3.0);
    let mut rng = Rng(5);
    let mut taps = Vec::new();
    let mut was = 0.0;
    let mut last: Option<f64> = None;
    let frames = (seconds * fps) as usize;
    for f in 0..frames {
        let t = f as f64 / fps;
        let dt = if f == 0 { 0.0 } else { 1.0 / fps };
        let p = r.patches();
        let lead = p[0].0;
        let due = last.is_none_or(|l| t - l > 0.5);
        if t > 1.0 && r.won_at.is_none() && was > 0.8 && lead < 0.25 && due {
            if let Some(tree) = worst(&r, &p, lead) {
                let ids: Vec<usize> = (0..r.flies.len())
                    .filter(|i| r.flies[*i].tree as usize == tree)
                    .collect();
                let at = r.flies[ids[(rng.bits() as usize) % ids.len()]].p;
                let q = view.px(at);
                let pt = [
                    (q[0] / 3.0 * 10.0).round() / 10.0,
                    (q[1] / 3.0 * 10.0).round() / 10.0,
                ];
                // (the toy's own tap: the same place, back from its point)
                let before: f32 = r.flies.iter().map(|f| f.phase).sum();
                r.pulse(view.world([pt[0] * 3.0, pt[1] * 3.0]), 0.0);
                let after: f32 = r.flies.iter().map(|f| f.phase).sum();
                let p2 = r.patches();
                if taps.len() > 20 && taps.len() < 26 {
                    eprintln!(
                        "  rel before {:.3} after {:.3}",
                        toward(p[0].0, p[tree * PATCHES_A_TREE].0),
                        toward(p2[0].0, p2[tree * PATCHES_A_TREE].0)
                    );
                }
                if taps.len() < 3 {
                    eprintln!(
                        "tap at {t:.2} on tree {tree}: {at:?} -> {:?}, moved {}",
                        view.world([pt[0] * 3.0, pt[1] * 3.0]),
                        after - before
                    );
                }
                taps.push(format!(
                    "{{\"t\": {t:.4}, \"tap\": [{}, {}]}}",
                    pt[0], pt[1]
                ));
                last = Some(t);
            }
        }
        was = lead;
        r.step(dt as f32);
        if f % (fps as usize * 5) == 0 {
            eprintln!(
                "t {t:.0}: order {:.2}, trees {:?}",
                r.order,
                (0..r.trees.len())
                    .map(|k| (p[k * PATCHES_A_TREE].0 * 100.0).round())
                    .collect::<Vec<_>>()
            );
        }
        if let Some(w) = r.won_at {
            eprintln!("won at frame {f} (t {t:.2}), night age {w:.1}");
            break;
        }
    }
    println!("[ {} ]", taps.join(",\n  "));
}

fn worst(r: &River, p: &[(f32, f32)], lead: f32) -> Option<usize> {
    (1..r.trees.len())
        .map(|t| (t, toward(p[t * PATCHES_A_TREE].0, lead).abs()))
        .filter(|(_, d)| *d > 0.04)
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(t, _)| t)
}
