//! What flies: dust off the rock at a clash or a stamp, chips of rock that go over the edge and fall into
//! the valley, stones kicked over a brink. Each is a few dabs of paint on the sheet it's on.

use crate::brush::{hex, mix, Hand, Rng};
use crate::view::View;

#[derive(Clone, Copy, Debug)]
pub struct Bit {
    /// where (s, x, z; m) and how fast
    pub p: [f64; 3],
    pub v: [f64; 3],
    pub age: f64,
    pub life: f64,
    pub dust: bool,
    /// a breath steaming in the cold (drawn pale, rising)
    pub breath: bool,
    pub size: f64,
}

/// The most bits at once (a storm of clashes can't grow it).
const MOST: usize = 160;

#[derive(Default)]
pub struct Fx {
    pub bits: Vec<Bit>,
    rng: Option<Rng>,
}

impl Fx {
    fn rng(&mut self) -> &mut Rng {
        self.rng.get_or_insert_with(|| Rng::new(9))
    }

    fn push(&mut self, b: Bit) {
        if self.bits.len() < MOST {
            self.bits.push(b);
        }
    }

    /// A clash at `s` on the lane `x`, as hard as `k` (0..1).
    pub fn clash(&mut self, s: f64, x: f64, k: f64) {
        let k = k.clamp(0.0, 1.0);
        for _ in 0..(6.0 + 14.0 * k) as usize {
            let r = self.rng();
            let a = r.unit() * std::f64::consts::TAU;
            let sp = r.range(0.4, 1.6) * (0.4 + k);
            let b = Bit {
                p: [s, x, 0.15 + r.unit() * 0.5],
                v: [a.cos() * sp, a.sin() * sp, r.range(0.0, 0.6)],
                age: 0.0,
                life: r.range(0.7, 1.4),
                dust: true,
                breath: false,
                size: r.range(0.12, 0.25),
            };
            self.push(b);
        }
        for _ in 0..(2.0 + 8.0 * k) as usize {
            let r = self.rng();
            let a = r.unit() * std::f64::consts::TAU;
            let sp = r.range(1.5, 4.5) * (0.3 + k);
            let b = Bit {
                p: [s, x, 0.9],
                v: [a.cos() * sp * 0.5, a.sin() * sp, r.range(1.0, 3.0)],
                age: 0.0,
                life: 3.0,
                dust: false,
                breath: false,
                size: r.range(0.025, 0.05),
            };
            self.push(b);
        }
    }

    /// A puff of dust at a hoof.
    pub fn puff(&mut self, s: f64, x: f64, k: f64) {
        for _ in 0..(2.0 + 4.0 * k) as usize {
            let r = self.rng();
            let a = r.unit() * std::f64::consts::TAU;
            let b = Bit {
                p: [s, x, 0.05],
                v: [a.cos() * 0.4, a.sin() * 0.4, 0.2],
                age: 0.0,
                life: r.range(0.4, 0.8),
                dust: true,
                breath: false,
                size: r.range(0.07, 0.14) * (0.6 + k),
            };
            self.push(b);
        }
    }

    /// A breath steaming from a ram's nostrils at (s, x), blown out toward `ahead` (+1 toward seat 1),
    /// as heavy as `k` (0..1): a winded ram's breath shows in the November air.
    pub fn breath(&mut self, s: f64, x: f64, ahead: f64, k: f64) {
        for _ in 0..(1.0 + 2.0 * k) as usize {
            let r = self.rng();
            let b = Bit {
                p: [s, x + r.signed() * 0.05, 0.85],
                v: [ahead * r.range(0.4, 0.8), r.signed() * 0.15, 0.25],
                age: 0.0,
                life: r.range(0.6, 1.0),
                dust: true,
                breath: true,
                size: r.range(0.06, 0.1) * (0.7 + 0.5 * k),
            };
            self.push(b);
        }
    }

    /// Stones going over a brink at `s` (its sign the side).
    pub fn stones(&mut self, s: f64, x: f64, n: usize) {
        for _ in 0..n {
            let r = self.rng();
            let b = Bit {
                p: [s, x + r.signed() * 0.3, 0.05],
                v: [s.signum() * r.range(0.5, 1.5), r.signed() * 0.3, 0.3],
                age: 0.0,
                life: 3.0,
                dust: false,
                breath: false,
                size: r.range(0.03, 0.07),
            };
            self.push(b);
        }
    }

    /// Moves them: dust drifts and spreads and settles; a chip flies, lands on the rock, or falls past the
    /// bench's edge into the valley far below, shrinking.
    pub fn step(&mut self, dt: f64, on_bench: impl Fn(f64, f64) -> bool) {
        for b in &mut self.bits {
            b.age += dt;
            if b.dust {
                b.p[0] += b.v[0] * dt;
                b.p[1] += b.v[1] * dt + 0.25 * dt;
                b.p[2] += b.v[2] * dt;
                let k = (-dt / 0.5).exp();
                b.v = [b.v[0] * k, b.v[1] * k, b.v[2] * k];
                b.size += dt * 0.25;
            } else {
                b.v[2] -= 9.81 * dt;
                for i in 0..3 {
                    b.p[i] += b.v[i] * dt;
                }
                if b.p[2] < 0.0 && on_bench(b.p[0], b.p[1]) && b.p[2] > -0.3 {
                    b.p[2] = 0.0;
                    b.v = [b.v[0] * 0.3, b.v[1] * 0.3, -b.v[2] * 0.2];
                }
            }
        }
        self.bits
            .retain(|b| b.age < b.life && b.p.iter().all(|v| v.is_finite()));
    }

    pub fn paint(&self, h: &mut Hand, v: &View) {
        let dust = hex(0xd8c9a8);
        let chip = hex(0x8e8270);
        let steam = hex(0xf2efe8);
        for b in &self.bits {
            let u = b.age / b.life;
            if b.breath {
                // a soft round touch of white, thinning as it spreads
                h.rag = 0.4;
                h.dry = 0.3;
                let c = v.up(b.p[0], b.p[1], b.p[2]);
                h.dab(c, v.len(b.size), v.along, steam, (1.0 - u) * 0.5);
            } else if b.dust {
                // dust scumbled on with a dry brush, dragged the way it drifts
                h.rag = 1.0;
                h.dry = 0.9;
                let c = v.up(b.p[0], b.p[1], b.p[2]);
                let sp = (b.v[0] * b.v[0] + b.v[1] * b.v[1]).sqrt().max(1e-3);
                let d = [
                    v.along[0] * b.v[0] / sp + v.across[0] * b.v[1] / sp,
                    v.along[1] * b.v[0] / sp + v.across[1] * b.v[1] / sp,
                ];
                let l = v.len(b.size) * 1.4;
                h.stroke(
                    [c[0] - d[0] * l, c[1] - d[1] * l],
                    [c[0] + d[0] * l, c[1] + d[1] * l],
                    v.len(b.size) * 0.45,
                    mix(dust, hex(0xefe5cf), u),
                    (1.0 - u) * 0.55,
                );
            } else {
                h.rag = 0.5;
                h.dry = 0.0;
                // below the bench, the chip shrinks as it falls away from the camera
                let far = if b.p[2] < 0.0 {
                    1.0 / (1.0 - b.p[2] * 0.3)
                } else {
                    1.0
                };
                let c = if b.p[2] < 0.0 {
                    v.px(b.p[0] * (0.6 + 0.4 * far), b.p[1] * (0.6 + 0.4 * far))
                } else {
                    v.up(b.p[0], b.p[1], b.p[2])
                };
                if b.p[2] >= 0.0 {
                    h.dab(
                        v.shadow(b.p[0], b.p[1], b.p[2]),
                        v.len(b.size),
                        v.across,
                        hex(crate::ram::SHADE),
                        0.8,
                    );
                }
                h.dab(c, v.len(b.size) * far, v.along, chip, 1.0);
            }
        }
    }
}
