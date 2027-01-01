//! The rest of the drawing on the cel: the far bank's trees with their fireflies (`bank.rs`), small with
//! distance, and the nipa palm's fronds arching over the boat from the near bank, inked dark against the
//! sky. The fronds are the nearest thing in the picture: they catch a little of the river's light when it
//! flashes as one.

use crate::bank::{Bank, FAR_DOTS};
use crate::cel::{Drawing, GLOW};
use crate::river::{Rng, DUSK_S, WATER};
use toy_kit::paint::Painter;

/// The far bank's ink by night and by day (paler than the near trees': further off, in more air).
const FAR_INK: [f32; 3] = [0.016, 0.026, 0.04];
const FAR_DAY: [f32; 3] = [0.17, 0.2, 0.2];
const FROND_INK: [f32; 4] = [0.008, 0.014, 0.018, 1.0];

/// A nipa frond: where its stalk comes in (fractions of the glass), which way (radians, 0 rightward,
/// down positive), its length (of the glass's width) and how much it droops.
const FRONDS: [([f32; 2], f32, f32, f32); 4] = [
    ([-0.06, 0.03], 0.12, 0.56, 0.5),
    ([-0.08, 0.2], -0.1, 0.36, 0.55),
    ([1.06, -0.01], 3.0, 0.62, 0.46),
    ([1.08, 0.15], 3.25, 0.34, 0.6),
];
/// Leaflet pairs along a frond.
const LEAFLETS: usize = 30;

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

impl Drawing<'_> {
    /// The far bank's trees, inked and painted small, and the fireflies of those that have them.
    pub(crate) fn far_bank(&self, pt: &mut Painter) {
        let v = self.view;
        let k = v.ppp;
        let s = v.s;
        let r = self.river;
        let dawn = r.dawn();
        let ink = mix(FAR_INK, FAR_DAY, dawn * dawn);
        let ink = [ink[0], ink[1], ink[2], 1.0];
        let light = r.light() * (r.age / DUSK_S).clamp(0.0, 1.0);
        let lit = Bank::lit(r.stars);
        let travel = r.travel();
        for (i, f) in self.bank.trees.iter().enumerate() {
            let x = self.bank.x_of(i, travel);
            if !(-0.1..1.1).contains(&x) {
                continue;
            }
            let crown = [x, WATER - 0.014 - f.h * 0.8];
            let n = 70_000 + i as u64 * 50;
            let at = |p: [f32; 2], m: u64| {
                let q = v.far_px(p);
                let j = self.j(n + m);
                [q[0] + j[0] * 0.6, q[1] + j[1] * 0.6]
            };
            pt.line(at(Bank::foot(x), 0), at(crown, 1), 0.0022 * s, 0.8 * k, ink);
            let mut rng = Rng(f.seed);
            for m in 0..6 {
                let c = [
                    crown[0] + rng.s() * f.w * 0.62,
                    crown[1] + rng.s() * f.h * 0.34,
                ];
                pt.disc(at(c, 2 + m), f.w * (0.42 + 0.2 * rng.f()) * s, 1.0 * k, ink);
            }
            // once the river is one, every far tree the beat reaches lights up with it: the whole bank
            let joined = Bank::reached(x, r.won_for());
            if (f.rank as usize >= lit && !joined) || light <= 0.01 {
                continue;
            }
            for (kk, (d, _)) in self.bank.dots.iter().enumerate().take(FAR_DOTS) {
                let b = self.bank.dot_lit(i, kk) * light;
                if b <= 0.0 {
                    continue;
                }
                let p = [crown[0] + d[0] * f.w * 0.85, crown[1] + d[1] * f.h * 0.6];
                let q = at(p, 10 + kk as u64);
                pt.disc(q, 1.8 * k, 1.4 * k, [GLOW[0], GLOW[1], GLOW[2], 0.12 * b]);
                pt.disc(q, 0.6 * k, 0.4 * k, [GLOW[0], GLOW[1], GLOW[2], 0.9 * b]);
                if kk % 3 == 0 {
                    let m = v.mirror(q);
                    pt.line(
                        [m[0], m[1] - 0.5 * k],
                        [m[0], m[1] + (1.5 + 4.0 * self.sheen) * k],
                        0.45 * k,
                        0.5 * k,
                        [GLOW[0], GLOW[1], GLOW[2], 0.3 * b],
                    );
                }
            }
        }
    }

    /// Nipa fronds arching in over the boat from the near bank: a stalk curving down under its own weight
    /// and its leaflets hanging from both sides, inked as one long stroke and many short ones.
    pub(crate) fn fronds(&self, pt: &mut Painter) {
        let v = self.view;
        let k = v.ppp;
        let t = self.d as f32 / 24.0;
        let rim = self.flashing * self.river.light();
        for (fi, &(base, angle, len, droop)) in FRONDS.iter().enumerate() {
            let sway = if self.boil {
                (t * 0.45 + fi as f32 * 1.9).sin() * 0.025
            } else {
                0.0
            };
            let (dx, dy) = ((angle + sway).cos(), (angle + sway).sin());
            let l = len * v.w;
            let b = [base[0] * v.w, base[1] * v.h];
            let point = |u: f32| [b[0] + dx * l * u, b[1] + dy * l * u + droop * l * u * u];
            let n = 90_000 + fi as u64 * 400;
            const SEGS: usize = 12;
            for g in 0..SEGS {
                let (u0, u1) = (g as f32 / SEGS as f32, (g + 1) as f32 / SEGS as f32);
                let w = (2.6 - 1.8 * u0) * k;
                let (a, c) = (point(u0), point(u1));
                let (ja, jc) = (self.j(n + g as u64), self.j(n + g as u64 + 1));
                pt.line(
                    [a[0] + ja[0], a[1] + ja[1]],
                    [c[0] + jc[0], c[1] + jc[1]],
                    w,
                    0.9 * k,
                    FROND_INK,
                );
            }
            let mut rng = Rng(0x417a + fi as u64);
            for li in 0..LEAFLETS * 2 {
                let u = 0.06 + 0.92 * (li / 2) as f32 / LEAFLETS as f32 + rng.s() * 0.006;
                let p = point(u);
                let q = point(u + 0.01);
                let (tx, ty) = (q[0] - p[0], q[1] - p[1]);
                let tl = tx.hypot(ty).max(1e-3);
                let (tx, ty) = (tx / tl, ty / tl);
                let side = if li % 2 == 0 { 1.0 } else { -1.0 };
                // a long narrow leaflet, swept toward the tip, bending down under its own weight
                let (nx, ny) = (-ty * side, tx * side);
                let spread = 0.75 + 0.35 * rng.f();
                let dir = [tx * 0.7 + nx * spread, ty * 0.7 + ny * spread];
                let dl = dir[0].hypot(dir[1]).max(1e-3);
                let (ux, uy) = (dir[0] / dl, dir[1] / dl);
                let ll = l * 0.16 * (1.0 - 0.6 * u) * (0.75 + 0.5 * rng.f());
                let sag = 0.25 + 0.25 * rng.f();
                let along = |w: f32| [p[0] + ux * ll * w, p[1] + uy * ll * w + sag * ll * w * w];
                let j = self.j(n + 100 + li as u64);
                let mut last = p;
                for (g, w) in [0.35f32, 0.7, 1.0].iter().enumerate() {
                    let e = along(*w);
                    let e = [e[0] + j[0] * w, e[1] + j[1] * w];
                    let width = (1.3 - 0.4 * g as f32) * k;
                    pt.line(last, e, width, 0.8 * k, FROND_INK);
                    last = e;
                }
                if rim > 0.01 {
                    pt.glow(
                        along(0.6),
                        last,
                        0.6 * k,
                        1.2 * k,
                        [GLOW[0], GLOW[1], GLOW[2], 0.06 * rim * (0.3 + self.sheen)],
                    );
                }
            }
        }
    }
}
