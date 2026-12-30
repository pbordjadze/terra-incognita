//! The storm's rising air made visible: wisps of torn tissue, a ragged head and a strip trailing under
//! it, pulled through on ones (every frame, as a cut-out animator pulls a long piece on a thread, so the
//! eye sees which way it goes), carried by the storm's own wind (`Storm::updraft`, `Storm::outflow`), not by any stone's fall:
//! fastest up the middle of the core, slower at its edges, blown out sideways under the anvil. A faster
//! wisp is bigger with a longer tail; still and sinking air is left to the cloth. White tissue, each
//! with its shadow.

use crate::cuts::View;
use crate::paper;
use crate::storm::{self, Rng, Storm};
use toy_kit::paint::Painter;

/// Strips in the air at once.
pub const STRIPS: usize = 84;

#[derive(Clone, Copy, Default)]
struct Strip {
    x: f64,
    z: f64,
    /// Its age and how long it lasts (s), and the wind it last rode (m/s up, m/s across).
    age: f64,
    life: f64,
    w: f64,
    u: f64,
}

pub struct Air {
    strips: [Strip; STRIPS],
    rng: Rng,
}

impl Air {
    pub fn new(seed: u64, s: &Storm) -> Air {
        let mut a = Air {
            strips: [Strip::default(); STRIPS],
            rng: Rng(seed | 1),
        };
        for i in 0..STRIPS {
            let mut k = a.spawn(s, true);
            k.age = a.rng.uniform() * k.life;
            a.strips[i] = k;
        }
        a
    }

    fn spawn(&mut self, s: &Storm, anywhere: bool) -> Strip {
        // most strips enter the core from under the cloud, where the storm draws its air in
        let r = &mut self.rng;
        let spread = r.uniform() + r.uniform() + r.uniform() - 1.5;
        let x = if r.uniform() < 0.8 {
            s.core + spread * 1.6
        } else {
            (r.uniform() - 0.5) * 2.0 * storm::HALF
        };
        // (fed from under the cloud, but cut in anywhere up the column too, so the column is full)
        let z = if anywhere || r.uniform() < 0.6 {
            storm::BASE - 0.4 + r.uniform() * (storm::TOP - storm::BASE - 1.2)
        } else {
            storm::BASE - 1.2 + r.uniform() * 1.2
        };
        Strip {
            x,
            z,
            age: 0.0,
            life: 3.0 + 4.0 * r.uniform(),
            w: 0.0,
            u: 0.0,
        }
    }

    /// The air `dt` seconds on (the toy's; the storm's time pressed as the stone's is).
    pub fn step(&mut self, s: &Storm, dt: f64) {
        let real = dt * storm::PRESS;
        for i in 0..STRIPS {
            let k = self.strips[i];
            let w = s.updraft(k.x, k.z);
            let u = s.outflow(k.x, k.z);
            let n = Strip {
                x: k.x + u * real / 1000.0,
                z: k.z + w * real / 1000.0,
                age: k.age + dt,
                w,
                u,
                ..k
            };
            let gone = n.age > n.life
                || n.z > storm::TOP - 0.2
                || n.z < storm::GROUND + 0.3
                || n.x.abs() > storm::HALF * 1.1;
            self.strips[i] = if gone { self.spawn(s, false) } else { n };
        }
    }

    pub fn draw(&self, p: &mut Painter, v: &View, jitter: f64) {
        let ppp = v.ppp as f32;
        for (i, k) in self.strips.iter().enumerate() {
            let fade = (k.age / 0.4).min(1.0) * ((k.life - k.age) / 0.6).clamp(0.0, 1.0);
            // only the rising air is drawn: still and sinking air is the cloth
            let rise = ((k.w - 2.0) / 22.0).clamp(0.0, 1.0);
            if fade <= 0.01 || rise <= 0.0 {
                continue;
            }
            let at = v.at(k.x, k.z);
            let j = ((i as f64 * 7.31 + jitter).sin() * 0.6) as f32;
            let head = [(at[0] as f32 + j) * ppp, at[1] as f32 * ppp];
            let a = (fade * (0.35 + 0.65 * rise)) as f32;
            let look = Wisp {
                rise: rise as f32,
                lean: (k.u * 0.08) as f32,
                phase: (k.age * 2.1) as f32 + i as f32,
                seed: i as u32 * 7919 + 1,
            };
            wisp(p, head, look, ppp, a);
        }
    }
}

/// A sliver of torn tissue riding the air, as long thin torn strips are pulled up through a cut-out
/// scene: pointed at its leading end, widest a little behind it, thinning to a thread behind, curved
/// and swaying as it goes, its edges torn a little unevenly (each sliver its own tear, `seed`). The
/// faster the air, the longer the sliver, as a cut-out animator swaps in a longer piece for a faster
/// thing. `lean` tips it as the air turns sideways under the anvil.
fn wisp(p: &mut Painter, head: [f32; 2], w: Wisp, ppp: f32, a: f32) {
    const BITS: usize = 9;
    let rise = w.rise;
    let width = (1.3 + 1.5 * rise) * ppp;
    let tail = (10.0 + 46.0 * rise) * ppp;
    let lean = (w.lean + 0.3 * (paper::hash(w.seed ^ 0x3c) - 0.5)).clamp(-1.0, 1.0);
    let n = (lean * lean + 1.0).sqrt();
    let (ux, uy) = (lean / n, -1.0 / n);
    let (px, py) = (-uy, ux);
    let bend = (paper::hash(w.seed) - 0.5) * 7.0 * ppp;
    // the sliver's spine, from its point down: a curve, swaying a little as it trails
    let spine = |k: f32| {
        let sway = (k * 3.4 + w.phase).sin() * k * 2.2 * ppp + bend * k * k;
        [
            head[0] - ux * tail * k + px * sway,
            head[1] - uy * tail * k + py * sway,
        ]
    };
    let paper = [0.98, 0.97, 0.92, 0.85 * a];
    let shadow = [0.02, 0.04, 0.14, 0.30 * a];
    let sh = 1.0 * ppp;
    for (col, o) in [(shadow, sh), (paper, 0.0)] {
        let m = |q: [f32; 2]| [q[0] + o, q[1] + o * 1.4];
        for b in 0..BITS {
            let (k0, k1) = (b as f32 / BITS as f32, (b + 1) as f32 / BITS as f32);
            let k = (k0 + k1) * 0.5;
            // pointed ahead, widest a fifth of the way back, a thread at the end
            let shape = if k < 0.2 {
                k / 0.2
            } else {
                ((1.0 - k) / 0.8).powf(0.8)
            };
            let rag = 0.85 + 0.3 * paper::hash(w.seed ^ (b as u32 * 2654));
            let wd = width * shape * rag + 0.3 * ppp;
            p.line(m(spine(k0)), m(spine(k1)), wd, 0.6, col);
        }
    }
}

/// How one wisp looks this drawing.
#[derive(Clone, Copy)]
struct Wisp {
    rise: f32,
    lean: f32,
    phase: f32,
    seed: u32,
}
