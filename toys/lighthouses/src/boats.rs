//! The ships, cut as simply as Laguionie cut his figures: a hull, a wheelhouse or a funnel, a mast and a
//! sail, jointed at the waterline so they roll; a masthead lantern. A ship lost in the fog rolls more and
//! its lantern dims; one that saw red flushes with it as it turns. A wreck heels over and goes down. The
//! night's tally runs along the top of the sky: a white boat for each ship through.

use crate::cut::{ellipse, hash, mix, Kind, Look, Stand};
use crate::scene::Shot;
use crate::ships::Fate;
use crate::towers::WARM;

/// The tally's most boats shown.
const TALLY: u32 = 24;

/// A ship as it lies on the stand this drawing: where, which way, how rolled, how faded.
struct Pose {
    o: [f32; 2],
    face: f32,
    len: f32,
    sn: f32,
    cs: f32,
    alpha: f32,
    seed: f32,
}

impl Pose {
    /// A point of the ship's own figure (lengths along, up) on the stand.
    fn put(&self, a: f32, b: f32) -> [f32; 2] {
        let (a, b) = (a * self.face * self.len, b * self.len);
        [
            self.o[0] + a * self.cs + b * self.sn,
            self.o[1] + a * self.sn - b * self.cs,
        ]
    }
    fn look(&self, rgb: [f32; 3], k: f32) -> Look {
        Look {
            alpha: self.alpha,
            ..Look::paper(rgb, self.seed + k)
        }
    }
    fn cut(&self, st: &mut Stand, fig: &[(f32, f32)], rgb: [f32; 3], k: f32, shadow: bool) {
        let pts: Vec<[f32; 2]> = fig.iter().map(|&(a, b)| self.put(a, b)).collect();
        if shadow {
            st.piece(&pts, self.o, self.look(rgb, k));
        } else {
            st.flat(&pts, self.o, self.look(rgb, k));
        }
    }
}

impl Shot<'_> {
    fn pose(&self, s: &crate::ships::Ship) -> Option<Pose> {
        let at = &self.at;
        let d = s.d.max(-0.12);
        let u = at.unit(d);
        let c = at.px(s.x, d, 0.0);
        let face = if s.h.sin().abs() > 0.08 {
            s.h.sin().signum()
        } else if hash(s.seed, 1.0) > 0.5 {
            1.0
        } else {
            -1.0
        };
        let mut roll = (self.clock() * 1.6 + s.seed).sin() * (0.04 + 0.14 * (1.0 - s.fix));
        let mut sink = 0.0;
        let mut alpha = 1.0;
        match s.fate {
            Fate::Wrecked => {
                roll += face * (s.age * 0.35).min(1.1);
                sink = (s.age * 0.05).min(0.25);
                alpha = (1.0 - (s.age - 3.5) / 2.5).clamp(0.0, 1.0);
            }
            Fate::Through => alpha = (1.0 - s.age / 2.5).clamp(0.0, 1.0),
            Fate::Sailing => {}
        }
        let (sn, cs) = roll.sin_cos();
        (alpha > 0.01).then_some(Pose {
            o: [c[0], c[1] + sink * u],
            face,
            len: u * 0.22,
            sn,
            cs,
            alpha,
            seed: s.seed,
        })
    }

    pub fn ship(&self, st: &mut Stand, i: usize) {
        let Some(s) = self.w.ships.get(i) else {
            return;
        };
        let Some(pose) = self.pose(s) else {
            return;
        };
        let p = &self.p;
        let hull = p.lit(match s.kind {
            0 => p.at([0.2, 0.12, 0.1], [0.5, 0.26, 0.2]),
            1 => p.at([0.08, 0.08, 0.1], [0.2, 0.2, 0.24]),
            _ => p.at([0.12, 0.2, 0.3], [0.25, 0.42, 0.6]),
        });
        let paint = p.lit(p.at([0.5, 0.5, 0.48], [0.94, 0.92, 0.86]));
        let red = s.warned * 0.6;
        let sail = mix(
            p.lit(p.at([0.52, 0.38, 0.26], [0.86, 0.66, 0.44])),
            [0.9, 0.25, 0.2],
            red,
        );
        let body = [
            (-0.5, 0.1),
            (0.42, 0.12),
            (0.56, 0.2),
            (0.36, -0.06),
            (-0.42, -0.06),
        ];
        pose.cut(st, &body, hull, 1.0, true);
        let top = match s.kind {
            0 => {
                pose.cut(
                    st,
                    &[(0.04, 0.1), (0.04, 0.95), (0.08, 0.95), (0.08, 0.1)],
                    hull,
                    2.0,
                    false,
                );
                pose.cut(
                    st,
                    &[(0.03, 0.18), (0.03, 0.9), (-0.4, 0.22)],
                    sail,
                    3.0,
                    true,
                );
                pose.cut(st, &[(0.1, 0.85), (0.46, 0.2), (0.1, 0.2)], sail, 4.0, true);
                (0.06, 0.98)
            }
            1 => {
                pose.cut(
                    st,
                    &[(-0.25, 0.12), (-0.25, 0.3), (0.2, 0.3), (0.2, 0.12)],
                    paint,
                    2.0,
                    true,
                );
                let funnel = mix(hull, sail, red.max(0.3));
                pose.cut(
                    st,
                    &[(-0.1, 0.3), (-0.12, 0.55), (0.02, 0.55), (0.0, 0.3)],
                    funnel,
                    3.0,
                    true,
                );
                pose.cut(
                    st,
                    &[(0.28, 0.12), (0.28, 0.7), (0.31, 0.7), (0.31, 0.12)],
                    hull,
                    4.0,
                    false,
                );
                (0.295, 0.72)
            }
            _ => {
                pose.cut(
                    st,
                    &[(-0.32, 0.12), (-0.32, 0.36), (-0.08, 0.36), (-0.08, 0.12)],
                    paint,
                    2.0,
                    true,
                );
                pose.cut(
                    st,
                    &[(0.12, 0.12), (0.12, 0.8), (0.15, 0.8), (0.15, 0.12)],
                    hull,
                    3.0,
                    false,
                );
                pose.cut(
                    st,
                    &[(-0.45, 0.14), (-0.45, 0.55), (-0.34, 0.2)],
                    sail,
                    4.0,
                    true,
                );
                (0.135, 0.82)
            }
        };
        self.ship_light(st, s, &pose, pose.put(top.0, top.1));
    }

    /// A sailing ship's masthead lantern (dim when it is unsure) and the ripple of a horn reaching it; a
    /// wreck's white water.
    fn ship_light(&self, st: &mut Stand, s: &crate::ships::Ship, pose: &Pose, top: [f32; 2]) {
        let p = &self.p;
        let u = pose.len / 0.22;
        if s.fate == Fate::Sailing {
            let lamp = (0.35 + 0.65 * s.fix) * (1.0 - p.day);
            let r = (u * 0.025).max(self.at.pt(1.2));
            let halo = ellipse(top, [r * 3.0, r * 3.0], 10, 0.0);
            st.fan(top, &halo, Look::of(Kind::Glow, WARM, 0.9 * lamp, 9.0));
            if s.called > 0.02 {
                // its whistle's breath: a puff of tissue over it
                let up = 1.0 - s.called;
                let c = [top[0], top[1] - u * (0.04 + 0.1 * up)];
                let r = u * (0.03 + 0.06 * up);
                let tone = p.at([0.8, 0.82, 0.88], [0.97, 0.97, 0.97]);
                st.fan(
                    c,
                    &ellipse(c, [r * 1.4, r], 12, 0.0),
                    Look::of(Kind::Tissue, tone, 0.7 * s.called, s.seed + 5.0),
                );
            }
            if s.heard > 0.02 {
                let rr = u * (0.3 + 0.35 * (1.0 - s.heard));
                let ring = ellipse(pose.o, [rr, rr * 0.3], 18, 0.0);
                let inner = ellipse(pose.o, [rr * 0.9, rr * 0.27], 18, 0.0);
                let tone = p.at([0.75, 0.78, 0.85], [0.95, 0.95, 0.95]);
                st.band(
                    &inner,
                    &ring,
                    Look::of(Kind::Tissue, tone, 0.4 * s.heard, s.seed),
                );
            }
        } else if s.fate == Fate::Wrecked {
            self.surf(st, pose.o, pose.len * 0.7, u * 0.05, s.seed);
        }
    }

    /// The night's count along the top of the sky: a white paper boat for each ship through, a dark one
    /// for each lost, and a pin over the best night's place.
    pub fn tally(&self, st: &mut Stand) {
        let at = &self.at;
        let k = at.ppp;
        // at dawn the count comes down into the middle of the sky, larger: the night's catch
        let dawn = self.p.day;
        let size = 1.0 + 1.2 * dawn;
        let shown = (self.w.through + self.w.lost).min(TALLY) as f32;
        let step = 13.0 * k * size;
        let x0 = 22.0 * k + (at.w * 0.5 - shown * step * 0.5 - 22.0 * k) * dawn;
        let y = (at.h * 0.07).max(64.0 * k) * (1.0 - dawn) + at.hy * 0.5 * dawn;
        let boat = |st: &mut Stand, x: f32, y: f32, rgb: [f32; 3], heel: f32, seed: f32| {
            let s = 5.0 * k * size;
            let (sn, cs) = heel.sin_cos();
            let put = |a: f32, b: f32| [x + (a * cs + b * sn) * s, y + (a * sn - b * cs) * s];
            let hull = [
                put(-1.0, 0.0),
                put(1.0, 0.0),
                put(0.7, -0.45),
                put(-0.7, -0.45),
            ];
            let sail = [put(0.05, 0.1), put(0.05, 1.5), put(-0.75, 0.15)];
            st.piece(&hull, [x, y], Look::paper(rgb, seed));
            st.piece(&sail, [x, y], Look::paper(rgb, seed + 0.5));
        };
        let white = mix([0.86, 0.84, 0.78], [0.99, 0.98, 0.95], self.p.day);
        let n = self.w.through.min(TALLY);
        for i in 0..n {
            boat(st, x0 + i as f32 * step, y, white, 0.0, 500.0 + i as f32);
        }
        let dark = self.p.at([0.22, 0.24, 0.32], [0.45, 0.45, 0.5]);
        let lost = self.w.lost.min(TALLY - n);
        for i in 0..lost {
            let x = x0 + (n + i) as f32 * step + step * 0.3;
            boat(st, x, y + 3.0 * k, dark, 0.9, 600.0 + i as f32);
        }
        let best = self.w.best_yet();
        if best > 0 && best <= TALLY {
            let x = x0 + (best as f32 - 1.0) * step;
            let c = [x, y - 16.0 * k * size];
            let r = 2.4 * k;
            st.fan(
                c,
                &ellipse(c, [r * 2.5, r * 2.5], 10, 0.0),
                Look::of(Kind::Glow, WARM, 0.7, 11.0),
            );
            st.piece(&ellipse(c, [r, r], 8, 0.0), c, Look::paper(WARM, 12.0));
        }
    }
}
