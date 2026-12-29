//! A steady tapper for a plan: plays the toy's opening river headless at the plan's frame rate, as the toy
//! plays it (ticks of a 120th of a second on the keeper's clock, `sim.rs`), and on each flash of the
//! leftmost tree taps a firefly in the tree that agrees with it least, until the river is one; prints the
//! taps as a plan's events (points, at a 1179×2556 phone at 3 pixels a point).
//!
//!     cd toys && cargo run --release -p pteroptyx --example tapper -- [fps] [seconds] [lag] [from]
//!
//! With a `lag` (s), a friend taps too, from `from` seconds, choosing among the trees the first tapper
//! didn't just tap, its taps reaching the keeper `lag` late (as `plans/together.json`'s friend's do), and
//! the two lists are printed one after the other. (plans/night.json's events came from it alone, and
//! plans/together.json's from it with a friend at a lag of 0.12 s.)
use pteroptyx::cel::View;
use pteroptyx::river::{toward, River, Rng, PATCHES_A_TREE};
use pteroptyx::sim::{Input, Key, What, HZ};

struct Tapper {
    rng: Rng,
    taps: Vec<String>,
    last: Option<f64>,
}

impl Tapper {
    fn new(seed: u64) -> Tapper {
        Tapper {
            rng: Rng(seed),
            taps: Vec::new(),
            last: None,
        }
    }

    /// A tap in `tree`, as a plan's event at `t` (and the world point the toy will take from it).
    fn tap(&mut self, r: &River, view: &View, tree: usize, t: f64) -> [f32; 2] {
        let ids: Vec<usize> = (0..r.flies.len())
            .filter(|i| r.flies[*i].tree as usize == tree)
            .collect();
        let at = r.flies[ids[(self.rng.bits() as usize) % ids.len()]].p;
        let q = view.px(at);
        let pt = [
            (q[0] / 3.0 * 10.0).round() / 10.0,
            (q[1] / 3.0 * 10.0).round() / 10.0,
        ];
        // (a hair before the frame's time, so the check plays it on that frame)
        self.taps.push(format!(
            "{{\"t\": {:.4}, \"tap\": [{}, {}]}}",
            t - 0.00005,
            pt[0],
            pt[1]
        ));
        self.last = Some(t);
        view.world([pt[0] * 3.0, pt[1] * 3.0])
    }

    fn due(&self, t: f64) -> bool {
        self.last.is_none_or(|l| t - l > 0.5)
    }
}

fn main() {
    let args: Vec<f64> = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse().ok())
        .collect();
    let fps = args.first().copied().unwrap_or(24.0);
    let seconds = args.get(1).copied().unwrap_or(60.0);
    let lag = args.get(2).copied();
    let from = args.get(3).copied().unwrap_or(2.5);
    let mut w = pteroptyx::opening_world();
    w.advance(0);
    let view = View::new(1179.0, 2556.0, 3.0);
    let (mut me, mut friend) = (Tapper::new(5), Tapper::new(9));
    let mut on_way: Vec<(f64, [f32; 2])> = Vec::new();
    let mut seq = 0;
    let mut was = 0.0;
    let frames = (seconds * fps) as usize;
    for f in 0..frames {
        let t = f as f64 / fps;
        let p = w.river.patches();
        let lead = p[0].0;
        let beat = t > 1.0 && w.river.won_at.is_none() && was > 0.8 && lead < 0.25;
        let mut mine = None;
        if beat && me.due(t) {
            if let Some(tree) = worst(&w.river, &p, lead, None) {
                let at = me.tap(&w.river, &view, tree, t);
                mine = Some(tree);
                let (x, y) = What::q(at);
                w.add(Input {
                    tick: w.tick,
                    key: Key::Seq(seq),
                    seat: 0,
                    what: What::Tap { x, y, late: 0 },
                });
                seq += 1;
            }
        }
        if let Some(lag) = lag {
            if beat && t >= from && friend.due(t) {
                if let Some(tree) = worst(&w.river, &p, lead, mine) {
                    let at = friend.tap(&w.river, &view, tree, t);
                    on_way.push((t + lag, at));
                }
            }
            for (_, at) in on_way.iter().filter(|(due, _)| *due <= t) {
                let (x, y) = What::q(*at);
                w.add(Input {
                    tick: w.tick,
                    key: Key::Seq(seq),
                    seat: 1,
                    what: What::Tap {
                        x,
                        y,
                        late: (lag * 1000.0) as u16,
                    },
                });
                seq += 1;
            }
            on_way.retain(|(due, _)| *due > t);
        }
        was = lead;
        w.advance((t * HZ).floor() as u64);
        if f % (fps as usize * 5) == 0 {
            eprintln!(
                "t {t:.0}: order {:.2}, trees {:?}",
                w.river.order,
                (0..w.river.trees.len())
                    .map(|k| (p[k * PATCHES_A_TREE].0 * 100.0).round())
                    .collect::<Vec<_>>()
            );
        }
        if let Some(won) = w.river.won_at {
            eprintln!("won at frame {f} (t {t:.2}), night age {won:.1}");
            break;
        }
    }
    println!("[ {} ]", me.taps.join(",\n  "));
    if lag.is_some() {
        println!("[ {} ]", friend.taps.join(",\n  "));
    }
}

/// The tree whose rhythm is furthest from the leftmost's (other than `not`), if any is far enough off.
fn worst(r: &River, p: &[(f32, f32)], lead: f32, not: Option<usize>) -> Option<usize> {
    (1..r.trees.len())
        .filter(|t| Some(*t) != not)
        .map(|t| (t, toward(p[t * PATCHES_A_TREE].0, lead).abs()))
        .filter(|(_, d)| *d > 0.04)
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(t, _)| t)
}
