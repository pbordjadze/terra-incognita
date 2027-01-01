//! The ships, cut as simply as Laguionie cut his figures: a hull, a wheelhouse or a funnel, a mast and a
//! sail, jointed at the waterline so they roll; a masthead lantern. A ship lost in the fog rolls more and
//! its lantern dims; one that saw red flushes with it as it turns. A wreck heels over and goes down, and
//! what is left of it stays on the rocks till the night is over. A ship brought through sails on and rides
//! at anchor beyond the Raz: the night's count is the row of lanterns, then of sails at dawn, along the
//! horizon. The lanterns are laid after the fog, glowing dimly through it.

use crate::cut::{ellipse, hash, mix, Kind, Look, Stand};
use crate::keepers::clip_above;
use crate::scene::Shot;
use crate::ships::Fate;
use crate::towers::WARM;

/// The most ships riding at anchor along the horizon, and the most wrecks left on the rocks (and which).
const FLEET: u32 = 24;
const WRECK_ROCKS: [usize; 6] = [2, 4, 1, 8, 3, 6];

/// Where each kind of ship's masthead lantern is (lengths along, up).
fn masthead(kind: u8) -> (f32, f32) {
    match kind {
        0 => (0.06, 0.98),
        1 => (0.295, 0.72),
        _ => (0.135, 0.82),
    }
}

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
        match s.kind {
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
            }
        }
        self.ship_light(st, s, &pose);
    }

    /// A wreck's white water (a horn reaching a sailing ship is seen in its lantern, `lanterns`).
    fn ship_light(&self, st: &mut Stand, s: &crate::ships::Ship, pose: &Pose) {
        let u = pose.len / 0.22;
        if s.fate == Fate::Wrecked {
            self.surf(st, pose.o, pose.len * 0.7, u * 0.05, s.seed);
        }
    }

    /// Each sailing ship's masthead lantern (dim when it is unsure, dimmer inside a bank, but seen through
    /// its paper; turned up when a horn reaches it), and the breath of its whistle rising out of the fog:
    /// a strip of paper in the colour of the light whose keeper it is calling, blown towards that tower.
    pub fn lanterns(&self, st: &mut Stand) {
        let p = &self.p;
        let night = 1.0 - p.day;
        for s in self.w.ships.iter().filter(|s| s.fate == Fate::Sailing) {
            let Some(pose) = self.pose(s) else {
                continue;
            };
            let (a, b) = masthead(s.kind);
            let top = pose.put(a, b);
            let u = pose.len / 0.22;
            let veil = 0.3 + 0.7 * (-2.5 * self.w.fog(s.x, s.d)).exp();
            let heard = s.heard * s.heard;
            let lamp = ((0.35 + 0.65 * s.fix) * veil + 0.6 * heard).min(1.2) * night;
            let r = (u * 0.025).max(self.at.pt(1.2)) * (1.0 + 0.8 * heard);
            let halo = ellipse(top, [r * 3.0, r * 3.0], 10, 0.0);
            st.fan(top, &halo, Look::of(Kind::Glow, WARM, 0.9 * lamp, 9.0));
            if s.called > 0.02 {
                // a thin strip of paper puffed up from the masthead, blown towards the tower it calls,
                // shrinking as the whistle dies
                let up = 1.0 - s.called;
                let to = self.lantern(s.light());
                let side = (to[0] - top[0]).signum();
                let c = [
                    top[0] + side * u * (0.04 + 0.3 * up),
                    top[1] - u * (0.05 + 0.14 * up),
                ];
                let half = u * (0.05 + 0.08 * up) * s.called.sqrt();
                let thick = (u * 0.026 * s.called.sqrt()).max(self.at.pt(1.5));
                let curve = |off: f32| {
                    (0..=6).map(move |j| {
                        let a = (j as f32 / 6.0 - 0.5) * 1.5;
                        [
                            c[0] + side * (half * 0.6 * (a.cos() - 1.0) + off),
                            c[1] + half * a.sin(),
                        ]
                    })
                };
                let mut pts: Vec<[f32; 2]> = curve(0.0).collect();
                let outer: Vec<[f32; 2]> = curve(thick).collect();
                pts.extend(outer.into_iter().rev());
                st.flat(&pts, c, Look::paper(self.strips(s.light()), s.seed + 5.0));
            }
        }
    }

    /// The ships brought through tonight, at anchor along the horizon beyond the Raz, filling from the
    /// west (clear of Ar-Men's tower); the newest rises into its place.
    pub fn fleet(&self, st: &mut Stand) {
        let at = &self.at;
        let p = &self.p;
        let n = self.w.through.min(FLEET);
        let step = at.w * 0.025;
        let ar = self.lantern(crate::sea::AR_MEN)[0];
        let mut x = at.w * 0.035;
        let hull = p.lit(p.at([0.1, 0.1, 0.13], [0.3, 0.24, 0.22]));
        let sail = p.lit(p.at([0.5, 0.46, 0.42], [1.0, 0.92, 0.8]));
        let night = 1.0 - p.day;
        for i in 0..n {
            if (x - ar).abs() < at.w * 0.045 {
                x += at.w * 0.09;
            }
            let d = 1.2 + 0.2 * (i % 2) as f32;
            let water = at.px(0.0, d, 0.0)[1];
            let u = at.unit(d);
            let len = u * 0.1;
            let rise = if i + 1 == n {
                crate::sea::smooth01(self.w.arrived / 1.5)
            } else {
                1.0
            };
            let o = [
                x + (hash(i as f32, 4.0) - 0.5) * step * 0.4,
                water + (1.0 - rise) * len * 1.3,
            ];
            let face = if hash(i as f32, 5.0) > 0.5 { 1.0 } else { -1.0 };
            let put = |a: f32, b: f32| [o[0] + a * face * len, o[1] - b * len];
            let keel = clip_above(
                &[
                    put(-0.5, 0.12),
                    put(0.5, 0.12),
                    put(0.36, -0.05),
                    put(-0.38, -0.05),
                ],
                water,
            );
            let canvas = clip_above(&[put(0.04, 0.14), put(0.04, 0.95), put(-0.42, 0.18)], water);
            let jib = clip_above(&[put(0.08, 0.9), put(0.44, 0.16), put(0.08, 0.16)], water);
            st.piece(&canvas, o, Look::paper(sail, 500.0 + i as f32));
            st.piece(&jib, o, Look::paper(sail, 530.0 + i as f32));
            st.piece(&keel, o, Look::paper(hull, 560.0 + i as f32));
            if night > 0.05 && rise > 0.6 {
                let c = put(0.06, 1.0);
                let r = (len * 0.09).max(at.pt(1.0));
                st.fan(
                    c,
                    &ellipse(c, [r * 3.0, r * 3.0], 8, 0.0),
                    Look::of(Kind::Glow, WARM, 0.8 * night, 590.0),
                );
            }
            x += step;
        }
    }

    /// What is left of tonight's wrecks on rock `i` (centre `c`, half width `rx`, height `ry`): a hull
    /// heeled over and a broken mast. A ship still going down is not yet among them.
    pub fn wreck_on(&self, st: &mut Stand, i: usize, c: [f32; 2], rx: f32, ry: f32) {
        let sinking = self
            .w
            .ships
            .iter()
            .filter(|s| s.fate == Fate::Wrecked)
            .count() as u32;
        let left = self
            .w
            .lost
            .saturating_sub(sinking)
            .min(WRECK_ROCKS.len() as u32) as usize;
        let p = &self.p;
        let wood = p.lit(p.at([0.12, 0.08, 0.07], [0.36, 0.24, 0.18]));
        for j in (0..left).filter(|&j| WRECK_ROCKS[j] == i) {
            let s = 1.0 + 0.3 * hash(j as f32, 2.0);
            let o = [c[0] + (hash(j as f32, 1.0) - 0.5) * rx, c[1] - ry * 0.4];
            let (sn, cs) = (0.5f32 * if j % 2 == 0 { 1.0 } else { -1.0 }).sin_cos();
            let l = rx * 0.7 * s;
            let put = |a: f32, b: f32| {
                [
                    o[0] + a * cs * l + b * sn * l,
                    o[1] + a * sn * l - b * cs * l,
                ]
            };
            let hull = [
                put(-0.5, 0.1),
                put(0.5, 0.15),
                put(0.35, -0.08),
                put(-0.4, -0.08),
            ];
            st.piece(&hull, o, Look::paper(wood, 620.0 + j as f32));
            let mast = [
                put(0.0, 0.1),
                put(0.05, 0.9),
                put(0.1, 0.88),
                put(0.07, 0.1),
            ];
            st.flat(&mast, o, Look::paper(wood, 630.0 + j as f32));
        }
    }
}
