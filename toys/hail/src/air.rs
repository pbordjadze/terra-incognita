//! The storm's rising air made visible: strips of paper folded to a point, the point up, pulled through
//! on ones (every frame, as a cut-out animator pulls a long piece on a thread, so the eye sees which way
//! it goes), carried by the storm's own wind (`Storm::updraft`, `Storm::outflow`), not by any stone's fall:
//! fastest up the middle of the core, slower at its edges, blown out sideways under the anvil. A faster
//! strip is a bigger fold with a longer tail, as a cut-out animator swaps in a longer piece to show a
//! faster thing; still and sinking air is left to the cloth. White paper, each with its shadow.

use crate::cuts::View;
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
            chevron(p, head, rise as f32, (k.u * 0.08) as f32, ppp, a);
        }
    }
}

/// A cut strip folded to a point, its point up: the faster the air, the bigger the fold and the longer
/// the tail of paper it trails below it. `lean` tips it as the air turns sideways under the anvil.
fn chevron(p: &mut Painter, head: [f32; 2], rise: f32, lean: f32, ppp: f32, a: f32) {
    let size = (4.0 + 7.0 * rise) * ppp;
    let width = (0.9 + 0.8 * rise) * ppp;
    let tail = (6.0 + 46.0 * rise) * ppp;
    let lean = lean.clamp(-1.0, 1.0);
    let dir = [lean, -1.0f32];
    let n = (dir[0] * dir[0] + 1.0).sqrt();
    let (ux, uy) = (dir[0] / n, dir[1] / n);
    let (px, py) = (-uy, ux);
    let arm = |s: f32| {
        [
            head[0] - ux * size + px * size * 0.8 * s,
            head[1] - uy * size + py * size * 0.8 * s,
        ]
    };
    let paper = [0.98, 0.97, 0.92, 0.92 * a];
    let shadow = [0.02, 0.04, 0.14, 0.38 * a];
    let sh = 1.2 * ppp;
    let off = |q: [f32; 2]| [q[0] + sh, q[1] + sh * 1.4];
    let end = [head[0] - ux * tail, head[1] - uy * tail];
    for (col, o) in [(shadow, true), (paper, false)] {
        let m = |q: [f32; 2]| if o { off(q) } else { q };
        let w = if o { width + 0.4 * ppp } else { width };
        p.line(m(head), m(arm(1.0)), w, 0.7, col);
        p.line(m(head), m(arm(-1.0)), w, 0.7, col);
        // the tail thins to nothing: two pieces, the lower thinner
        let mid = [(head[0] + end[0]) * 0.5, (head[1] + end[1]) * 0.5];
        p.line(m(head), m(mid), w * 0.8, 0.7, col);
        p.line(m(mid), m(end), w * 0.45, 0.7, col);
    }
}
