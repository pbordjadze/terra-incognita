//! The figures, painted as a patua paints a scroll's panel: every figure flat, in profile, outlined in
//! lamp-soot black and filled with a few pigments (vermilion, indigo, turmeric, the yellow clay gopimati,
//! conch-shell white and their mixtures). Each is drawn twice, first its outline (the black, a little
//! wider) and then its colours over it, so the black shows only at the edges, as the patua's line does.

use crate::creeks::{Tree, TreeKind};
use crate::go::{Critter, Go};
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

/// The band above a panel: the day's tide painted as a hill of water across it, high water in its
/// middle, the sun riding its top at the go's hour. Where the water is too low for the boat to get out of
/// the creek it is in, the hill is mud, so the sun walking toward the mud is the time left, and the
/// farther up a creek the boat goes, the sooner the mud comes. The moon in its phase at the end: the
/// bigger the tide at new and full moon, the higher the hill.
pub fn tide_strip(p: &mut Painter, pl: &Place, go: &Go, band: f32, t: f32) {
    let s = pl.s;
    let w = crate::creeks::GX as f32 * s;
    let base = pl.o[1] - band * 0.27;
    let hgt = band * 0.42;
    let x0 = pl.o[0] + w * 0.04;
    let x1 = pl.o[0] + w * 0.86;
    let y_of = |level: f32| base - (level + 2.5) / 5.0 * hgt;
    let need = go.need();
    let n = 64;
    let dx = (x1 - x0) / n as f32;
    let col = |u: f32| -> [f32; 4] {
        if go.tide_at(u) >= need {
            INDIGO
        } else {
            CLAY
        }
    };
    figure(p, s, |p, b| {
        for i in 0..n {
            let u = (i as f32 + 0.5) / n as f32;
            let x = x0 + (i as f32 + 0.5) * dx;
            let top = y_of(go.tide_at(u)).min(base - s * 0.3);
            b.line(p, [x, base], [x, top], dx * 0.62, col(u));
        }
    });
    // the painted waves on the water and the cracks of the mud
    for i in (0..n).step_by(3) {
        let u = (i as f32 + 0.5) / n as f32;
        let x = x0 + (i as f32 + 0.5) * dx;
        let top = y_of(go.tide_at(u));
        if go.tide_at(u) >= need {
            let y = top + s * 0.7;
            if y < base - s * 0.4 {
                p.line(
                    [x - dx, y],
                    [x + dx * 0.6, y - s * 0.25],
                    s * 0.07,
                    0.6,
                    CHALK,
                );
            }
        } else {
            let y = (top + base) * 0.5;
            p.line(
                [x - dx * 0.5, y],
                [x + dx * 0.5, y + s * 0.2],
                s * 0.06,
                0.6,
                INK,
            );
        }
    }
    // the boat's line: the water it needs under it to come home from where it is
    if need > -2.5 {
        let y = y_of(need);
        let mut x = x0;
        while x < x1 {
            p.line([x, y], [(x + s * 0.8).min(x1), y], s * 0.09, 0.6, VERMILION);
            x += s * 1.4;
        }
    }
    // the sun on the water's top, now
    let phi = go.phi.clamp(0.0, 1.0);
    let x = x0 + (x1 - x0) * phi;
    let r = (band * 0.11).min(s * 1.6);
    let mid = y_of(go.tide_at(phi)) - r * 1.25;
    for k in 0..12 {
        let a = k as f32 * std::f32::consts::FRAC_PI_6 + t * 0.1;
        let q0 = [x + a.cos() * r * 1.2, mid + a.sin() * r * 1.2];
        let q1 = [x + a.cos() * r * 1.55, mid + a.sin() * r * 1.55];
        p.line(q0, q1, s * 0.09, 0.7, VERMILION);
    }
    figure(p, s, |p, b| b.disc(p, [x, mid], r, VERMILION));
    p.disc([x, mid], r * 0.55, 0.8, TURMERIC);
    let mx = pl.o[0] + w * 0.935;
    moon(p, [mx, base - hgt * 0.5], r * 0.9, go.moon, s);
}

/// The honey brought home, as combs hung on a cord across the band below, one for each.
pub fn tally(p: &mut Painter, pl: &Place, band_top: f32, band: f32, combs: u32) {
    let s = pl.s;
    let w = crate::creeks::GX as f32 * s;
    let per = 24;
    let gap = w * 0.84 / per as f32;
    let n = combs.min(48);
    let rows = if n > per { 2 } else { 1 };
    for row in 0..rows {
        let y = band_top + band * (0.2 + 0.24 * row as f32);
        let x0 = pl.o[0] + w * 0.08;
        let x1 = pl.o[0] + w * 0.92;
        figure(p, s * 0.5, |p, b| {
            b.line(p, [x0, y], [x1, y], s * 0.06, CLAY)
        });
        for k in (row * per)..n.min((row + 1) * per) {
            let x = x0 + gap * ((k % per) as f32 + 0.5);
            let r = (gap * 0.4).min(band * 0.09);
            figure(p, s * 0.6, |p, b| {
                for j in 0..3 {
                    let u = j as f32 / 3.0;
                    let hw = r * (1.0 - u * u).sqrt();
                    let yy = y + r * 0.25 + u * r;
                    b.line(p, [x - hw, yy], [x + hw, yy], r * 0.28, TURMERIC);
                }
            });
        }
    }
}
