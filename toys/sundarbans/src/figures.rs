//! The figures, painted as a patua paints a scroll's panel: every figure flat, in profile, outlined in
//! lamp-soot black and filled with a few pigments (vermilion, indigo, turmeric, the yellow clay gopimati,
//! conch-shell white and their mixtures). Each is drawn twice, first its outline (the black, a little
//! wider) and then its colours over it, so the black shows only at the edges, as the patua's line does.

use crate::creeks::{Tree, TreeKind};
use crate::go::{Critter, Go, Hive};
use toy_kit::paint::Painter;

pub const INK: [f32; 4] = [0.085, 0.07, 0.065, 1.0];
pub const CHALK: [f32; 4] = [0.95, 0.91, 0.82, 1.0];
pub const VERMILION: [f32; 4] = [0.80, 0.21, 0.11, 1.0];
pub const INDIGO: [f32; 4] = [0.17, 0.22, 0.46, 1.0];
pub const TURMERIC: [f32; 4] = [0.93, 0.70, 0.15, 1.0];
pub const CLAY: [f32; 4] = [0.74, 0.60, 0.37, 1.0];
pub const GREEN: [f32; 4] = [0.27, 0.44, 0.22, 1.0];
pub const DEEP_GREEN: [f32; 4] = [0.15, 0.29, 0.16, 1.0];
pub const WOOD: [f32; 4] = [0.45, 0.27, 0.14, 1.0];
pub const SKIN: [f32; 4] = [0.66, 0.40, 0.25, 1.0];
pub const GREY: [f32; 4] = [0.58, 0.57, 0.55, 1.0];
pub const PINK: [f32; 4] = [0.90, 0.58, 0.55, 1.0];

/// Where a panel lies on the screen: its grid's top left (px) and the pixels a cell.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub o: [f32; 2],
    pub s: f32,
}

impl Place {
    pub fn px(&self, c: [f32; 2]) -> [f32; 2] {
        [self.o[0] + c[0] * self.s, self.o[1] + c[1] * self.s]
    }
}

/// A brush in one of its two passes: the outline's black (wider by `w`) or the colour.
#[derive(Clone, Copy)]
pub struct Brush {
    pub outline: bool,
    pub w: f32,
}

impl Brush {
    fn c(&self, c: [f32; 4]) -> [f32; 4] {
        if self.outline {
            INK
        } else {
            c
        }
    }
    fn r(&self, r: f32) -> f32 {
        if self.outline {
            r + self.w
        } else {
            r
        }
    }
    pub fn disc(&self, p: &mut Painter, c: [f32; 2], r: f32, col: [f32; 4]) {
        p.disc(c, self.r(r), 0.8, self.c(col));
    }
    pub fn line(&self, p: &mut Painter, a: [f32; 2], b: [f32; 2], r: f32, col: [f32; 4]) {
        p.line(a, b, self.r(r), 0.8, self.c(col));
    }
}

/// Both passes of a figure: `f(brush)` paints it once in each.
pub fn figure(p: &mut Painter, s: f32, mut f: impl FnMut(&mut Painter, Brush)) {
    let w = (s * 0.11).max(1.2);
    f(p, Brush { outline: true, w });
    f(p, Brush { outline: false, w });
}

pub fn tree(p: &mut Painter, pl: &Place, t: &Tree) {
    let s = pl.s;
    let f = pl.px(t.p);
    match t.kind {
        TreeKind::Sundari => {
            let h = s * (2.2 + 1.0 * t.shape);
            // three greens, as a patua mixes indigo into turmeric more or less
            let leaf = match (t.shape * 3.0) as u32 {
                0 => GREEN,
                1 => [0.36, 0.52, 0.22, 1.0],
                _ => [0.22, 0.40, 0.26, 1.0],
            };
            figure(p, s, |p, b| {
                b.line(p, f, [f[0], f[1] - h], s * 0.18, WOOD);
                let c = [f[0], f[1] - h - s * 0.3];
                let r = s * (0.9 + 0.3 * t.shape);
                b.disc(p, [c[0] - r * 0.8, c[1] + r * 0.2], r, leaf);
                b.disc(p, [c[0] + r * 0.8, c[1] + r * 0.2], r, leaf);
                b.disc(p, [c[0], c[1] - r * 0.55], r * 1.05, leaf);
            });
            // now and then a crown in flower, dotted vermilion
            if (t.shape * 97.0).fract() < 0.18 {
                let c = [f[0], f[1] - h - s * 0.3];
                for k in 0..6 {
                    let a = k as f32 * 1.05 + t.shape * 5.0;
                    p.disc(
                        [c[0] + a.cos() * s * 0.75, c[1] + a.sin() * s * 0.5],
                        s * 0.12,
                        0.6,
                        VERMILION,
                    );
                }
            }
            // the leaves drawn in, as the patua dots and dashes a crown
            let c = [f[0], f[1] - h - s * 0.3];
            for k in 0..5 {
                let a = k as f32 * 1.26 + t.shape * 3.0;
                let q = [c[0] + a.cos() * s * 0.6, c[1] + a.sin() * s * 0.45];
                p.line(
                    q,
                    [q[0] + s * 0.18, q[1] - s * 0.22],
                    s * 0.06,
                    0.6,
                    DEEP_GREEN,
                );
            }
        }
        TreeKind::Golpata => {
            figure(p, s, |p, b| {
                for k in 0..5 {
                    let a = -std::f32::consts::FRAC_PI_2
                        + (k as f32 - 2.0) * 0.42
                        + (t.shape - 0.5) * 0.3;
                    let l = s * (1.9 + 0.5 * ((k + 1) % 2) as f32);
                    let tip = [f[0] + a.cos() * l, f[1] + a.sin() * l];
                    b.line(p, f, tip, s * 0.15, GREEN);
                }
            });
            for k in 0..5 {
                let a =
                    -std::f32::consts::FRAC_PI_2 + (k as f32 - 2.0) * 0.42 + (t.shape - 0.5) * 0.3;
                for j in 1..4 {
                    let l = s * 0.5 * j as f32;
                    let q = [f[0] + a.cos() * l, f[1] + a.sin() * l];
                    let n = [-a.sin() * s * 0.32, a.cos() * s * 0.32];
                    p.line(
                        [q[0] - n[0], q[1] - n[1]],
                        [q[0] + n[0], q[1] + n[1]],
                        s * 0.05,
                        0.6,
                        DEEP_GREEN,
                    );
                }
            }
        }
        TreeKind::Goran => {
            figure(p, s, |p, b| {
                b.disc(p, [f[0] - s * 0.45, f[1] - s * 0.5], s * 0.55, DEEP_GREEN);
                b.disc(p, [f[0] + s * 0.45, f[1] - s * 0.55], s * 0.6, DEEP_GREEN);
            });
        }
    }
}

/// A giant honey bee's comb, hung under a branch, glowing; its bees about it, scattering in the smoke.
pub fn hive(p: &mut Painter, pl: &Place, h: &Hive, t: f32) {
    let s = pl.s;
    let c = pl.px(h.p);
    let r = s * 1.45 * h.size;
    figure(p, s, |p, b| {
        b.line(
            p,
            [c[0] - s * 1.6, c[1] - r - s * 0.2],
            [c[0] + s * 1.4, c[1] - r - s * 0.45],
            s * 0.17,
            WOOD,
        );
    });
    if h.taken {
        figure(p, s, |p, b| {
            b.disc(p, [c[0], c[1] - r * 0.7], r * 0.35, CHALK);
        });
        return;
    }
    let pulse = 0.5 + 0.5 * (t * 2.2 + h.p[0]).sin();
    p.glow(
        c,
        c,
        r * 1.6,
        r * 1.6,
        [1.0, 0.75, 0.25, 0.20 + 0.12 * pulse],
    );
    figure(p, s, |p, b| {
        b.line(
            p,
            [c[0], c[1] - r * 0.6],
            [c[0], c[1] + r * 0.35],
            r * 0.78,
            TURMERIC,
        );
    });
    // the comb's cells, little rings of honey
    for k in 0..7 {
        let a = k as f32 * 2.4;
        let q = [
            c[0] + a.cos() * r * 0.4,
            c[1] - r * 0.15 + a.sin() * r * 0.55,
        ];
        p.ring(q, r * 0.12, r * 0.06, 0.6, [0.62, 0.38, 0.08, 1.0]);
    }
    let scatter = (h.smoke / 2.4).min(1.0);
    for k in 0..14 {
        let kf = k as f32;
        let a = t * (1.4 + 0.15 * kf) + kf * 0.9;
        let rad =
            r * (1.3 + 0.35 * (kf * 1.7).sin()) + scatter * s * 3.0 * (0.5 + (kf * 0.37).fract());
        let q = [c[0] + a.cos() * rad, c[1] + a.sin() * rad * 0.7];
        p.disc(q, s * 0.16, 0.6, INK);
        p.disc([q[0] + s * 0.1, q[1] - s * 0.14], s * 0.1, 0.6, CHALK);
    }
}

/// The smoke a crew's torch of leaves puts up between the boat and a comb.
pub fn smoke(p: &mut Painter, pl: &Place, from: [f32; 2], to: [f32; 2], amount: f32, t: f32) {
    let s = pl.s;
    let a = pl.px(from);
    let b = pl.px(to);
    for k in 0..7 {
        let u = ((t * 0.7 + k as f32 / 7.0) % 1.0) * (0.3 + 0.7 * amount.min(1.0));
        let q = [
            a[0] + (b[0] - a[0]) * u + (t * 2.0 + k as f32).sin() * s * 0.5,
            a[1] - s * 1.8 + (b[1] - a[1]) * u - u * s * 3.0,
        ];
        let r = s * (0.5 + 1.1 * u);
        p.ring(
            q,
            r,
            s * 0.06,
            0.8,
            [INK[0], INK[1], INK[2], 0.5 * (1.0 - u)],
        );
        p.disc(q, r, 0.8, [GREY[0], GREY[1], GREY[2], 0.75 * (1.0 - u)]);
    }
}

/// The boat in profile, as every figure on a scroll is: a country boat with upturned ends, its thatched
/// shelter, the crew rowing, the pots of honey; listing when it sits on the mud.
pub fn boat(p: &mut Painter, pl: &Place, go: &Go, t: f32) {
    let s = pl.s * 1.6;
    let b = go.boat;
    let at = pl.px(b.p);
    // which way it faces: its heading's side
    let dir = if b.heading.cos() < -0.15 { -1.0 } else { 1.0 };
    let list = b.list * 0.22;
    let rot = |q: [f32; 2]| -> [f32; 2] {
        let (sn, cs) = list.sin_cos();
        let x = q[0] * dir;
        [at[0] + x * cs - q[1] * sn, at[1] + x * sn + q[1] * cs]
    };
    let l = s * 1.9;
    let hull = |x: f32| -> f32 {
        let u = x / l;
        s * 0.25 - s * 0.9 * u.powi(4)
    };
    let oar = (b.oar * std::f32::consts::TAU).sin();
    figure(p, s, |p, br| {
        // the oars first, behind
        let o0 = rot([l * 0.45, -s * 0.5]);
        let o1 = rot([l * 0.45 - s * 0.9 * oar * b.pull - s * 0.6, s * 0.9]);
        br.line(p, o0, o1, s * 0.07, WOOD);
        let r0 = rot([-l * 0.85, -s * 0.6]);
        let r1 = rot([-l * 1.25, s * 0.7]);
        br.line(p, r0, r1, s * 0.08, WOOD);
        // the shelter of golpata thatch on its bamboo hoops
        br.line(
            p,
            rot([-l * 0.35, -s * 0.35]),
            rot([l * 0.15, -s * 0.35]),
            s * 0.42,
            CLAY,
        );
        // the hull
        let n = 7;
        for i in 0..n {
            let x0 = -l + 2.0 * l * i as f32 / n as f32;
            let x1 = -l + 2.0 * l * (i + 1) as f32 / n as f32;
            br.line(p, rot([x0, hull(x0)]), rot([x1, hull(x1)]), s * 0.22, WOOD);
        }
        // the crew: one rowing at the bow, one at the steering oar
        for (x, lean) in [(l * 0.45, oar * 0.25 * b.pull), (-l * 0.8, 0.1)] {
            let hip = rot([x, -s * 0.1]);
            let neck = rot([x + s * lean, -s * 0.85]);
            br.line(p, hip, neck, s * 0.16, SKIN);
            br.line(p, hip, rot([x, s * 0.12]), s * 0.2, VERMILION);
            br.disc(p, rot([x + s * lean, -s * 1.08]), s * 0.2, INK);
        }
        // the honey, in clay pots on the shelter
        for k in 0..go.combs.min(5) {
            let x = -l * 0.25 + k as f32 * s * 0.42;
            br.disc(p, rot([x, -s * 0.85]), s * 0.17, [0.62, 0.30, 0.16, 1.0]);
        }
    });
    // the headcloths, gamchha in white and red check
    for x in [l * 0.45 + s * oar * 0.25 * b.pull, -l * 0.8 + s * 0.1] {
        p.line(
            rot([x - s * 0.18, -s * 1.12]),
            rot([x + s * 0.18, -s * 1.12]),
            s * 0.06,
            0.6,
            CHALK,
        );
    }
    // the hull's painted band and its eye at the bow, as boats on the rivers are painted
    p.line(
        rot([-l * 0.7, hull(-l * 0.7) - s * 0.02]),
        rot([l * 0.7, hull(l * 0.7) - s * 0.02]),
        s * 0.05,
        0.6,
        TURMERIC,
    );
    p.disc(
        rot([l * 0.78, hull(l * 0.78) - s * 0.06]),
        s * 0.07,
        0.6,
        CHALK,
    );
    // ripples at the bow when it moves
    if b.pull > 0.2 && b.list < 0.1 {
        let k = (t * 3.0).fract();
        p.ring(
            rot([l * 1.1, s * 0.35]),
            s * (0.2 + 0.6 * k),
            s * 0.05,
            0.7,
            [CHALK[0], CHALK[1], CHALK[2], 1.0 - k],
        );
    }
}

/// A fiddler crab, its one big red claw waving; or a mudskipper, hopping on its fins.
pub fn critter(p: &mut Painter, pl: &Place, c: &Critter, t: f32) {
    if c.out < 0.05 {
        return;
    }
    let s = pl.s * (0.5 + 0.5 * c.out);
    let wander = [(t * 0.3 + c.seed * 9.0).sin() * 0.5, 0.0];
    let at = pl.px([c.p[0] + wander[0] * c.out, c.p[1]]);
    if c.skipper {
        let hop = ((t * 1.3 + c.seed * 7.0).sin().max(0.0)).powi(6) * s * 0.6;
        let a = [at[0] - s * 0.35, at[1] - hop];
        let b = [at[0] + s * 0.35, at[1] - hop - s * 0.05];
        figure(p, s, |p, br| {
            br.line(p, a, b, s * 0.14, [0.42, 0.47, 0.50, 1.0]);
            br.line(
                p,
                a,
                [a[0] - s * 0.22, a[1] - s * 0.1],
                s * 0.08,
                [0.42, 0.47, 0.50, 1.0],
            );
        });
        p.disc([b[0] - s * 0.04, b[1] - s * 0.13], s * 0.06, 0.5, CHALK);
    } else {
        let wave = (t * 3.0 + c.seed * 11.0).sin() * 0.5 + 0.5;
        figure(p, s, |p, br| {
            for k in 0..3 {
                let x = (k as f32 - 1.0) * s * 0.12;
                br.line(
                    p,
                    [at[0] + x, at[1]],
                    [at[0] + x - s * 0.3, at[1] + s * 0.15],
                    s * 0.03,
                    VERMILION,
                );
                br.line(
                    p,
                    [at[0] + x, at[1]],
                    [at[0] + x + s * 0.3, at[1] + s * 0.15],
                    s * 0.03,
                    VERMILION,
                );
            }
            br.disc(p, at, s * 0.2, VERMILION);
            br.line(
                p,
                [at[0] + s * 0.2, at[1] - s * 0.05],
                [at[0] + s * 0.35, at[1] - s * (0.2 + 0.25 * wave)],
                s * 0.12,
                CHALK,
            );
        });
    }
}

/// A tiger's pugmarks on the mud: its pad and four toes.
pub fn pug(p: &mut Painter, pl: &Place, q: [f32; 3]) {
    let s = pl.s;
    let c = pl.px([q[0], q[1]]);
    let (sn, cs) = q[2].sin_cos();
    p.disc(c, s * 0.2, 0.7, [INK[0], INK[1], INK[2], 0.8]);
    for k in 0..4 {
        let a = (k as f32 - 1.5) * 0.5;
        let d = [a.cos() * s * 0.36, a.sin() * s * 0.36];
        let o = [c[0] + d[0] * cs - d[1] * sn, c[1] + d[0] * sn + d[1] * cs];
        p.disc(o, s * 0.08, 0.6, [INK[0], INK[1], INK[2], 0.8]);
    }
}

/// River fish, as the patuas fill their water with them.
pub fn fish(p: &mut Painter, pl: &Place, t: f32, n: u32) {
    let s = pl.s;
    for k in 0..3 {
        let kf = k as f32;
        let speed = 1.2 + 0.4 * kf;
        let dir = if (k + n).is_multiple_of(2) { 1.0 } else { -1.0 };
        let span = 72.0;
        let x = ((t * speed * dir + kf * 23.0 + n as f32 * 7.0).rem_euclid(span)) - 4.0;
        let y = crate::creeks::RIVER_ROW + 6.5 + kf * 3.2;
        let c = pl.px([x, y]);
        let tail = [c[0] - dir * s * 0.75, c[1]];
        let wag = (t * 5.0 + kf).sin() * s * 0.15;
        figure(p, s, |p, b| {
            b.line(
                p,
                tail,
                [tail[0] - dir * s * 0.3, tail[1] - s * 0.25 + wag],
                s * 0.08,
                VERMILION,
            );
            b.line(
                p,
                tail,
                [tail[0] - dir * s * 0.3, tail[1] + s * 0.25 + wag],
                s * 0.08,
                VERMILION,
            );
            b.line(
                p,
                [c[0] - dir * s * 0.45, c[1]],
                [c[0] + dir * s * 0.35, c[1]],
                s * 0.28,
                CHALK,
            );
        });
        for j in 0..3 {
            let x = c[0] - dir * s * (0.25 - 0.2 * j as f32);
            p.line(
                [x, c[1] - s * 0.2],
                [x, c[1] + s * 0.2],
                s * 0.04,
                0.5,
                INDIGO,
            );
        }
        p.disc([c[0] + dir * s * 0.3, c[1] - s * 0.06], s * 0.05, 0.5, INK);
    }
}

/// The band above a panel: the sun crossing it with the tide's hours, the moon in its phase, and a
/// tiger walking far off.
pub fn band_above(p: &mut Painter, pl: &Place, go: &Go, band: f32, t: f32) {
    let s = pl.s;
    let w = crate::creeks::GX as f32 * s;
    let mid = pl.o[1] - band * 0.36;
    // the sun, left to right with the go's hours
    let x = pl.o[0] + w * (0.08 + 0.84 * go.phi.clamp(0.0, 1.0));
    let r = (band * 0.17).min(s * 1.7);
    for k in 0..12 {
        let a = k as f32 * std::f32::consts::FRAC_PI_6 + t * 0.1;
        let q0 = [x + a.cos() * r * 1.2, mid + a.sin() * r * 1.2];
        let q1 = [x + a.cos() * r * 1.55, mid + a.sin() * r * 1.55];
        p.line(q0, q1, s * 0.09, 0.7, VERMILION);
    }
    figure(p, s, |p, b| b.disc(p, [x, mid], r, VERMILION));
    p.disc([x, mid], r * 0.55, 0.8, TURMERIC);
    // the moon (its age sets the tide's range: springs at new and full, neaps at the quarters)
    let mx = if go.phi < 0.5 {
        pl.o[0] + w * 0.86
    } else {
        pl.o[0] + w * 0.14
    };
    moon(p, [mx, mid], r * 0.8, go.moon, s);
}

/// A tiger, far off, walking along the band below the panel, as the scroll's tigers walk.
pub fn far_tiger(p: &mut Painter, pl: &Place, go: &Go, band: f32, t: f32) {
    let s = pl.s;
    let w = crate::creeks::GX as f32 * s;
    let top = pl.o[1] + crate::creeks::GY as f32 * s;
    let walk = (t * 0.012 + go.n as f32 * 0.37).fract();
    let tx = pl.o[0] + w * (0.15 + 0.7 * walk);
    tiger(p, [tx, top + band * 0.6], (band * 0.07).min(s * 1.3), t);
}

fn moon(p: &mut Painter, c: [f32; 2], r: f32, age: f32, s: f32) {
    figure(p, s, |p, b| b.disc(p, c, r, INDIGO));
    let f = age / 29.53;
    // the lit part, row by row: a terminator at cos of the phase's angle
    let rows = 14;
    let ang = f * std::f32::consts::TAU;
    for i in 0..rows {
        let y = -r + (i as f32 + 0.5) * 2.0 * r / rows as f32;
        let half = (r * r - y * y).max(0.0).sqrt();
        let term = half * ang.cos();
        let (a, b) = if f < 0.5 {
            (term, half)
        } else {
            (-half, -term)
        };
        if b - a > 0.5 {
            p.line(
                [c[0] + a, c[1] + y],
                [c[0] + b, c[1] + y],
                r / rows as f32,
                0.6,
                CHALK,
            );
        }
    }
}

fn tiger(p: &mut Painter, at: [f32; 2], s: f32, t: f32) {
    let step = (t * 2.0).sin();
    figure(p, s, |p, b| {
        for (x, ph) in [(-1.3, 0.0), (-0.9, 1.0), (0.9, 1.0), (1.3, 0.0)] {
            let sw = if ph > 0.5 { step } else { -step } * s * 0.3;
            b.line(
                p,
                [at[0] + x * s, at[1]],
                [at[0] + x * s + sw, at[1] + s * 1.1],
                s * 0.16,
                TURMERIC,
            );
        }
        b.line(
            p,
            [at[0] - 1.7 * s, at[1] - 0.2 * s],
            [at[0] - 2.6 * s, at[1] - 1.1 * s],
            s * 0.1,
            TURMERIC,
        );
        b.line(
            p,
            [at[0] - 1.4 * s, at[1]],
            [at[0] + 1.4 * s, at[1]],
            s * 0.5,
            TURMERIC,
        );
        b.disc(p, [at[0] + 2.0 * s, at[1] - 0.35 * s], s * 0.55, TURMERIC);
    });
    for k in 0..6 {
        let x = at[0] + (-1.2 + 0.48 * k as f32) * s;
        p.line(
            [x, at[1] - s * 0.45],
            [x + s * 0.15, at[1] + s * 0.1],
            s * 0.08,
            0.6,
            INK,
        );
    }
    p.disc([at[0] + 2.25 * s, at[1] - 0.5 * s], s * 0.08, 0.6, INK);
}

/// A comb for every comb brought home, row on row under the sun, as the notches of a tally.
pub fn tally(p: &mut Painter, pl: &Place, band_top: f32, band: f32, combs: u32) {
    let s = pl.s;
    let w = crate::creeks::GX as f32 * s;
    let per = 30;
    let gap = w * 0.84 / per as f32;
    for k in 0..combs.min(60) {
        let row = (k / per) as f32;
        let x = pl.o[0] + w * 0.08 + gap * ((k % per) as f32 + 0.5);
        let y = band_top + band * (0.27 + 0.11 * row);
        let r = (gap * 0.36).min(band * 0.1);
        figure(p, s, |p, b| {
            b.line(p, [x, y - r * 0.6], [x, y + r * 0.4], r, TURMERIC)
        });
    }
}

/// A chital, the spotted deer of the forest, grazing: its head down to the floor and up again.
pub fn deer(p: &mut Painter, pl: &Place, d: [f32; 3], t: f32) {
    let s = pl.s * 1.1;
    let at = pl.px([d[0], d[1]]);
    let dir = if d[2] < 0.5 { 1.0 } else { -1.0 };
    let graze = ((t * 0.5 + d[2] * 9.0).sin() * 0.5 + 0.5).powi(2);
    let coat = [0.72, 0.42, 0.20, 1.0];
    let body = [at[0], at[1] - s * 1.0];
    let neck = [at[0] + dir * s * 0.8, at[1] - s * 1.2];
    let head = [neck[0] + dir * s * 0.45, neck[1] - s * (0.55 - 1.2 * graze)];
    figure(p, s, |p, b| {
        for x in [-0.55, -0.35, 0.45, 0.65] {
            b.line(
                p,
                [at[0] + x * s, body[1]],
                [at[0] + x * s, at[1]],
                s * 0.07,
                coat,
            );
        }
        b.line(
            p,
            [at[0] - s * 0.6, body[1]],
            [at[0] + s * 0.6, body[1]],
            s * 0.32,
            coat,
        );
        b.line(p, neck, head, s * 0.13, coat);
        b.disc(p, head, s * 0.2, coat);
    });
    for k in 0..5 {
        let x = at[0] + (k as f32 - 2.0) * s * 0.24;
        p.disc(
            [x, body[1] - s * 0.08 * (k % 2) as f32],
            s * 0.06,
            0.5,
            CHALK,
        );
    }
    // the stag's antlers
    if d[2] > 0.3 {
        p.line(
            head,
            [head[0] - dir * s * 0.1, head[1] - s * 0.55],
            s * 0.04,
            0.5,
            INK,
        );
        p.line(
            [head[0] - dir * s * 0.05, head[1] - s * 0.3],
            [head[0] + dir * s * 0.2, head[1] - s * 0.45],
            s * 0.04,
            0.5,
            INK,
        );
    }
}
