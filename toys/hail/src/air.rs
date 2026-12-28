//! The storm's air made visible: thin strips of paper, cut in several lengths and laid on the cloth on
//! twos, carried by the storm's own wind (`Storm::updraft`, `Storm::outflow`), not by any stone's fall:
//! fastest up the middle of the core, slower at its edges, still or sinking outside it, blown out
//! sideways under the anvil. A faster strip is a longer one, as a cut-out animator swaps in a longer piece
//! to show a faster thing. The strips are white paper, each with its shadow on the cloth.

use crate::cuts::View;
use crate::storm::{self, Rng, Storm};
use toy_kit::paint::Painter;

/// Strips in the air at once.
pub const STRIPS: usize = 72;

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
            if fade <= 0.01 {
                continue;
            }
            let at = v.at(k.x, k.z);
            // the strip trails behind its motion, as long as it is fast (points)
            let len = (k.w * 3.2).clamp(-36.0, 96.0) + 3.0;
            let lean = (k.u * 2.4).clamp(-40.0, 40.0);
            let j = ((i as f64 * 7.31 + jitter).sin() * 0.6) as f32;
            let head = [(at[0] as f32 + j) * ppp, at[1] as f32 * ppp];
            let tail = [head[0] - (lean as f32) * ppp, head[1] + (len as f32) * ppp];
            let width = (0.9 + 0.5 * ((i * 37 % 11) as f32 / 10.0)) * ppp;
            let a = fade as f32;
            let sh = 1.2 * ppp;
            p.line(
                [head[0] + sh, head[1] + sh * 1.4],
                [tail[0] + sh, tail[1] + sh * 1.4],
                width + 0.4 * ppp,
                1.2 * ppp,
                [0.02, 0.04, 0.14, 0.40 * a],
            );
            p.line(head, tail, width, 0.7, [0.98, 0.97, 0.92, 0.88 * a]);
            // the strip's leading end, folded over: which way it is going
            if len > 12.0 {
                p.disc(head, width * 1.9, 0.7, [0.98, 0.97, 0.92, 0.95 * a]);
            }
        }
    }
}
