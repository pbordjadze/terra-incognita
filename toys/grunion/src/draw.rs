//! What the hand draws over the scene at each exposure (sheet.rs): the grunion in charcoal, each a grey
//! body with its back pressed dark and its silver flank rubbed out, drawn again a little differently each
//! exposure; a female upright and sinking into the sand as she drills,
//! the males curved round her; the hollow she leaves; hatchlings and washed-out eggs; and the two gold
//! sparkles where a spawning finished (Paint by Moonlight's fill moment). Colours are the sheet's
//! channels: charcoal, blue pastel, gold pastel.

use crate::beach::Beach;
use crate::fish::{Fish, School, State, LEN};
use crate::view::{View, SEA_D};
use toy_kit::paint::Painter;

/// Draws in the sheet's pixels: `k` sheet pixels a point.
pub struct Hand<'a> {
    pub p: &'a mut Painter,
    pub v: &'a View,
    pub k: f32,
    /// the exposure's number
    pub n: u64,
}

impl Hand<'_> {
    fn at(&self, x: f32, up: f32, lift: f32) -> Option<[f32; 2]> {
        self.v
            .beach(x, up, lift)
            .map(|q| [q[0] * self.k, q[1] * self.k])
    }
    /// sheet pixels a metre at `up`
    fn px_m(&self, up: f32) -> f32 {
        self.v.scale_at(SEA_D - up) * self.k
    }
    fn line(&mut self, a: [f32; 2], b: [f32; 2], r: f32, c: [f32; 4]) {
        self.p.line(a, b, r.max(0.6), 0.9, c);
    }

    /// A small number from a fish and this exposure: the hand never draws a fish twice the same.
    fn wobble(&self, seed: f32, k: usize) -> f32 {
        let h =
            (seed * 12.9898 + k as f32 * 78.233 + (self.n % 997) as f32 * 37.719).sin() * 43758.547;
        h.fract() * 2.0 - 1.0
    }

    /// A fish lying on the sand (or under the swash's thin water), bent by its wriggle.
    fn lying(&mut self, f: &Fish, wet: bool) {
        let bend = match f.state {
            State::Flipping => f.phase.sin() * 0.5,
            State::Riding => f.phase.sin() * 0.25,
            _ => 0.0,
        };
        let (s, c) = f.heading.sin_cos();
        // a flip lifts it off the sand
        let lift = if f.state == State::Flipping {
            (f.phase * 0.5).sin().max(0.0).powi(6) * 0.05
        } else {
            0.0
        };
        let mut spine = [[0.0f32; 2]; 7];
        for (k, q) in spine.iter_mut().enumerate() {
            let t = k as f32 / 6.0;
            let along = (t - 0.5) * LEN;
            let side = (std::f32::consts::PI * t).sin() * bend * LEN * 0.3 - bend * LEN * 0.12;
            let Some(p) = self.at(
                f.x + s * along + c * side,
                f.up - c * along + s * side,
                lift,
            ) else {
                return;
            };
            *q = p;
        }
        let w = self.px_m(f.up) * LEN * 0.07;
        self.body(&spine, w, f, if wet { 0.08 } else { 0.0 });
    }

    /// A grunion in charcoal along its spine, tail (0) to snout (6): a grey body smudged in, its back
    /// pressed darker along one side, its silver flank rubbed out along the other, a soft forked tail. Each
    /// exposure the hand draws it again, a little differently.
    fn body(&mut self, spine: &[[f32; 2]; 7], w: f32, f: &Fish, lighter: f32) {
        let seed = f.x * 17.0 + f.round[1] * 3.0 + if f.female { 0.5 } else { 0.0 };
        let mut sp = *spine;
        let jit = (w * 0.12).max(0.3);
        for (k, q) in sp.iter_mut().enumerate() {
            q[0] += self.wobble(seed, k) * jit;
            q[1] += self.wobble(seed + 3.1, k) * jit;
        }
        // its own grey, and which side its back is turned to
        let grey = 0.48 + 0.12 * self.wobble(seed, 99).abs() - lighter;
        let back = if (seed * 7.3).sin() > 0.0 { 1.0 } else { -1.0 };
        let soft = (w * 0.4).max(0.9);
        // the body's half-width from tail (0) to snout (6)
        const PROFILE: [f32; 7] = [0.3, 0.6, 0.9, 1.0, 0.95, 0.8, 0.45];
        let normal = |a: [f32; 2], b: [f32; 2]| {
            let d = [b[0] - a[0], b[1] - a[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
            [-d[1] / l, d[0] / l]
        };
        // a soft charcoal contour round the body, then the body's grey inside it
        for k in 0..6 {
            let r = w * (PROFILE[k] + PROFILE[k + 1]) * 0.5 + (w * 0.22).max(0.5);
            self.p
                .line(sp[k], sp[k + 1], r, soft, [0.82, 0.0, 0.0, 0.8]);
        }
        for k in 0..6 {
            let r = w * (PROFILE[k] + PROFILE[k + 1]) * 0.5;
            self.p
                .line(sp[k], sp[k + 1], r.max(0.6), soft, [grey, 0.0, 0.0, 0.95]);
        }
        // the tail: two soft grey flicks
        let (t0, t1) = (sp[0], sp[1]);
        let d = [t0[0] - t1[0], t0[1] - t1[1]];
        let n = [-d[1] * 0.45, d[0] * 0.45];
        for sg in [1.0f32, -1.0] {
            let tip = [
                t0[0] + d[0] * 0.45 + n[0] * sg,
                t0[1] + d[1] * 0.45 + n[1] * sg,
            ];
            self.p.line(
                t0,
                tip,
                (w * 0.35).max(0.6),
                soft,
                [grey + 0.1, 0.0, 0.0, 0.9],
            );
        }
        // the back, pressed dark along one side; the silver flank rubbed out along the other
        for k in 1..6 {
            let nm = normal(sp[k], sp[k + 1]);
            let off = |q: [f32; 2], o: f32| [q[0] + nm[0] * o, q[1] + nm[1] * o];
            let r = w * PROFILE[k];
            self.p.line(
                off(sp[k], r * 0.5 * back),
                off(sp[k + 1], r * 0.5 * back),
                (r * 0.3).max(0.5),
                soft * 0.6,
                [0.8, 0.0, 0.0, 0.85],
            );
            if k < 5 {
                self.p.line(
                    off(sp[k], -r * 0.25 * back),
                    off(sp[k + 1], -r * 0.25 * back),
                    (r * 0.3).max(0.5),
                    soft,
                    [0.14, 0.0, 0.0, 0.8],
                );
            }
        }
        // the eye: a dark point near the snout
        let e = [
            sp[5][0] * 0.6 + sp[6][0] * 0.4,
            sp[5][1] * 0.6 + sp[6][1] * 0.4,
        ];
        self.p
            .disc(e, (w * 0.22).max(0.5), 0.5, [0.97, 0.0, 0.0, 0.9]);
    }

    /// A female drilled in tail first and buried to her pectoral fins: only her head shows, a short wedge
    /// wide at the sand and tapering to a sharp snout tipped well over to one side, a big dark eye set low,
    /// in a pale-rimmed crater of churned wet sand wider than she is.
    fn upright(&mut self, f: &Fish) {
        let rise = match f.state {
            State::Drilling => 1.0 - (f.t / 2.6).min(1.0) * 0.55,
            _ => 0.45,
        };
        let drilling = f.state == State::Drilling;
        let sway =
            (f.phase * if drilling { 2.0 } else { 0.4 }).sin() * if drilling { 0.12 } else { 0.03 };
        let Some(base) = self.at(f.x, f.up, 0.0) else {
            return;
        };
        let seed = f.x * 17.0 + f.round[1] * 3.0 + 0.5;
        let m = self.px_m(f.up);
        // the crater: churned sand, darker inside, its rim kicked up pale
        let cr = m * 0.06;
        use std::f32::consts::FRAC_PI_6;
        let ring = |a: f32| [base[0] + a.cos() * cr, base[1] + a.sin() * cr * 0.38];
        self.p
            .disc(base, cr * 0.65, cr * 0.45, [0.86, 0.0, 0.0, 0.7]);
        // the rim: a broken arc of paler sand thrown up round the crater, heaviest on the near side
        for k in 0..12 {
            if (self.wobble(seed, k + 20) > 0.55) || k % 6 == 5 {
                continue;
            }
            let (a0, a1) = (k as f32 * FRAC_PI_6, (k + 1) as f32 * FRAC_PI_6);
            let near = 0.5 + 0.5 * a0.sin().max(0.0);
            let rim = 0.42 - 0.2 * near + 0.08 * self.wobble(seed, k).abs();
            self.p.line(
                ring(a0),
                ring(a1),
                (cr * 0.06 * near).max(0.5),
                (cr * 0.1).max(0.8),
                [rim, 0.0, 0.0, 0.6],
            );
        }
        // her head: a wedge leaning well over (35 to 50 degrees), its base on the sand wider than it is tall
        let side = if (seed * 7.3).sin() > 0.0 { 1.0 } else { -1.0 };
        let lean = side * (0.62 + 0.2 * self.wobble(seed, 5).abs()) + sway;
        let h = m * LEN * 0.6 * rise;
        let tip = [base[0] + lean.sin() * h, base[1] - lean.cos() * h];
        let half = m * LEN * 0.15;
        let bl = [base[0] - half, base[1] + half * 0.12];
        let br = [base[0] + half, base[1] - half * 0.12];
        let soft = (half * 0.15).max(0.8);
        // a soft charcoal contour, then her grey filled in from the sand to the snout
        for (tone, grow) in [(0.85, 0.12), (0.45, 0.0)] {
            for k in 0..=8 {
                let u = k as f32 / 8.0;
                let at_base = [bl[0] + (br[0] - bl[0]) * u, bl[1] + (br[1] - bl[1]) * u];
                let r = (half * (0.16 + grow)).max(0.6);
                self.p.line(at_base, tip, r, soft, [tone, 0.0, 0.0, 0.92]);
            }
        }
        let lerp =
            |a: [f32; 2], b: [f32; 2], t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        // her back, pressed darker along the upper edge of the wedge
        let (hi, lo) = if side > 0.0 { (bl, br) } else { (br, bl) };
        self.p.line(
            lerp(hi, tip, 0.05),
            lerp(hi, tip, 0.85),
            (half * 0.16).max(0.6),
            soft,
            [0.9, 0.0, 0.0, 0.9],
        );
        // the silver gill cover, rubbed out in an arc behind the eye
        self.p.line(
            lerp(lo, hi, 0.15),
            lerp(lerp(lo, hi, 0.55), tip, 0.35),
            (half * 0.1).max(0.5),
            soft,
            [0.1, 0.0, 0.0, 0.9],
        );
        // the eye: big, dark, ringed in silver, set low near the sand
        let e = lerp(lerp(bl, br, 0.5), tip, 0.4);
        self.p
            .disc(e, (half * 0.36).max(1.0), 0.7, [0.1, 0.0, 0.0, 1.0]);
        self.p
            .disc(e, (half * 0.22).max(0.7), 0.6, [0.97, 0.0, 0.0, 1.0]);
        // the mouth: a short line back from the snout
        self.p.line(
            lerp(tip, lerp(bl, br, 0.5), 0.03),
            lerp(tip, lo, 0.25),
            (half * 0.05).max(0.4),
            0.6,
            [0.95, 0.0, 0.0, 0.9],
        );
    }

    /// A male lying flat on the sand beside her, his snout at her side and his body stretched away from
    /// her, barely bent: a whole fish, drawn as the others are.
    fn curled(&mut self, f: &Fish) {
        let (cx, cu) = (f.round[0], f.round[1]);
        let a0 = ((f.up - cu) / 0.8).atan2(f.x - cx);
        let wr = (f.phase * 0.8).sin() * 0.05;
        // which way his body sweeps, his own
        let turn = if f.heading.cos() > 0.0 { 1.0 } else { -1.0 };
        // his snout at the crater's rim, his body lying off along it, pressed round her
        let snout = [cx + a0.cos() * 0.04, cu + a0.sin() * 0.04 * 0.8];
        let mut spine = [[0.0f32; 2]; 7];
        for (k, q) in spine.iter_mut().enumerate() {
            // tail (k = 0) out on the sand to snout (6) at her side
            let t = 1.0 - k as f32 / 6.0;
            let a = a0 + turn * (0.95 + 0.25 * t + wr);
            let Some(p) = self.at(
                snout[0] + a.cos() * LEN * 0.95 * t,
                snout[1] + a.sin() * LEN * 0.95 * t * 0.8,
                0.0,
            ) else {
                return;
            };
            *q = p;
        }
        let w = self.px_m(f.up) * LEN * 0.07;
        self.body(&spine, w, f, 0.0);
    }

    pub fn school(&mut self, s: &School, beach: &Beach) {
        for n in &s.nests {
            // the hollow she drilled, smoothed away by the sand in a while
            let fade = (1.0 - n.age / 14.0).max(0.0);
            if fade <= 0.0 {
                continue;
            }
            if let Some(b) = self.at(n.x, n.up, 0.0) {
                // a soft scuff in the wet sand, not a mark
                let w = self.px_m(n.up) * 0.03;
                self.p.line(
                    [b[0] - w, b[1]],
                    [b[0] + w, b[1]],
                    w * 0.3,
                    w * 0.5,
                    [0.72, 0.0, 0.0, 0.5 * fade],
                );
            }
        }
        for f in &s.fish {
            match f.state {
                // she is drawn after, over the males against her
                State::Drilling | State::Laying => {}
                State::Curled => self.curled(f),
                State::Gone => {}
                _ => self.lying(f, beach.covered(f.x, f.up)),
            }
        }
        for f in &s.fish {
            if matches!(f.state, State::Drilling | State::Laying) {
                self.upright(f);
            }
        }
        for sp in &s.specks {
            let Some(b) = self.at(sp.x, sp.up, 0.0) else {
                continue;
            };
            let m = self.px_m(sp.up);
            if sp.hatchling {
                let l = m * 0.02;
                let a = (sp.life * 7.0 + sp.x * 40.0).sin();
                self.line(
                    b,
                    [b[0] + l * a, b[1] - l * 0.5],
                    m * 0.003,
                    [0.88, 0.0, 0.0, 1.0],
                );
            } else {
                self.p
                    .disc(b, (m * 0.004).max(0.7), 0.5, [0.1, 0.0, 0.3, 1.0]);
            }
        }
        for sp in &s.sparkles {
            let age = sp[2];
            if age < 0.0 {
                continue;
            }
            let Some(b) = self.at(sp[0], sp[1], 0.03) else {
                continue;
            };
            let grow = (age / 0.15).min(1.0);
            let fade = (1.0 - (age - 0.3).max(0.0) / 0.6).max(0.0);
            let m = self.px_m(sp[1]) * 0.024 * grow;
            let c = [0.02, 0.0, 0.95, fade];
            // Paint by Moonlight's sparkle, as a glint of moonlight on wet scales: a faint halo, a soft bright
            // core, and four fine rays of their own lengths, fading out from it; never the same twice
            let tw = 0.75 + 0.25 * self.wobble(sp[0] * 13.0, 1);
            self.p
                .disc(b, m * 0.5, m * 0.5, [c[0], c[1], c[2], c[3] * 0.25]);
            self.p.disc(b, m * 0.18, (m * 0.2).max(1.0), c);
            let rot = 0.2 * self.wobble(sp[1] * 11.0, 2);
            for (j, (dx, dy)) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.25), (0.0, -1.25)]
                .into_iter()
                .enumerate()
            {
                let len = m * tw * (0.75 + 0.35 * self.wobble(sp[0] * 7.0, j + 3).abs());
                let (dx, dy) = (dx - dy * rot, dy + dx * rot);
                for seg in 0..3 {
                    let (t0, t1) = (seg as f32 / 3.0, (seg + 1) as f32 / 3.0);
                    let p0 = [b[0] + dx * len * t0, b[1] + dy * len * t0];
                    let p1 = [b[0] + dx * len * t1, b[1] + dy * len * t1];
                    let r = (m * 0.05 * (1.0 - t0 * 0.7)).max(0.4);
                    let a = c[3] * (1.0 - t0) * (1.0 - t0);
                    self.p
                        .line(p0, p1, r, (m * 0.04).max(0.8), [c[0], c[1], c[2], a]);
                }
            }
        }
    }
}
