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

pub fn tree(p: &mut Painter, pl: &Place, t: &Tree, time: f32) {
    let s = pl.s;
    let f = pl.px(t.p);
    // the wind off the bay: gusts run across the forest, each crown swaying in its turn
    let gust = (0.5 + 0.5 * (time * 0.8 - t.p[0] * 0.09 + t.p[1] * 0.02).sin()).powi(3);
    let sway = s * (0.05 + 0.2 * gust) * (time * 2.4 + t.shape * 6.0).sin();
    match t.kind {
        TreeKind::Sundari => {
            // a few stand taller over the rest, their crowns in two tiers, as the old sundari do
            let tall = t.shape > 0.86;
            let h = s * (2.2 + 1.0 * t.shape) * if tall { 1.45 } else { 1.0 };
            // three greens, as a patua mixes indigo into turmeric more or less
            let leaf = match (t.shape * 3.0) as u32 {
                0 => GREEN,
                1 => [0.36, 0.52, 0.22, 1.0],
                _ => [0.22, 0.40, 0.26, 1.0],
            };
            let lean = ((t.shape * 13.0).fract() - 0.5) * s * 0.5;
            let c = [f[0] + sway + lean, f[1] - h - s * 0.3];
            let r = s * (0.9 + 0.3 * t.shape) * if tall { 0.85 } else { 1.0 };
            figure(p, s, |p, b| {
                b.line(p, f, [c[0], c[1] + s * 0.3], s * 0.18, WOOD);
                b.disc(p, [c[0] - r * 0.8, c[1] + r * 0.2], r, leaf);
                b.disc(p, [c[0] + r * 0.8, c[1] + r * 0.2], r, leaf);
                b.disc(p, [c[0], c[1] - r * 0.55], r * 1.05, leaf);
                if tall {
                    let q = [c[0] + sway * 0.5, c[1] - r * 1.6];
                    b.disc(p, q, r * 0.8, leaf);
                }
            });
            // now and then a crown in flower, dotted vermilion
            if (t.shape * 97.0).fract() < 0.18 {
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
                    let tip = [f[0] + a.cos() * l + sway, f[1] + a.sin() * l];
                    b.line(p, f, tip, s * 0.15, GREEN);
                }
            });
            for k in 0..5 {
                let a =
                    -std::f32::consts::FRAC_PI_2 + (k as f32 - 2.0) * 0.42 + (t.shape - 0.5) * 0.3;
                for j in 1..4 {
                    let l = s * 0.5 * j as f32;
                    let q = [
                        f[0] + a.cos() * l + sway * j as f32 / 4.0,
                        f[1] + a.sin() * l,
                    ];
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
        // each swims to and fro along the river, turning before the panel's edge, never past it
        let lo = 2.5;
        let span = crate::creeks::GX as f32 - 2.0 * lo;
        let u = (t * speed + kf * 23.0 + n as f32 * 7.0).rem_euclid(2.0 * span);
        let flip = (k + n).is_multiple_of(2);
        let (x, mut dir) = if u < span {
            (lo + u, 1.0)
        } else {
            (lo + 2.0 * span - u, -1.0)
        };
        let x = if flip {
            crate::creeks::GX as f32 - x
        } else {
            x
        };
        if flip {
            dir = -dir;
        }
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
    // the hill is mud up to the boat's line and water only above it: the water the boat can use
    let line_y = y_of(need).clamp(base - hgt - s, base - s * 0.3);
    figure(p, s, |p, b| {
        for i in 0..n {
            let u = (i as f32 + 0.5) / n as f32;
            let x = x0 + (i as f32 + 0.5) * dx;
            let top = y_of(go.tide_at(u)).min(base - s * 0.3);
            b.line(p, [x, base], [x, top], dx * 0.62, CLAY);
        }
    });
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32;
        if col(u) != INDIGO {
            continue;
        }
        let x = x0 + (i as f32 + 0.5) * dx;
        let top = y_of(go.tide_at(u)).min(base - s * 0.3);
        let low = line_y.max(top).min(base);
        p.line([x, low], [x, top], dx * 0.62, 0.8, INDIGO);
    }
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
            let y = (top.max(line_y) + base) * 0.5;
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
    let r = (band * 0.11).min(s * 1.6);
    let stranded = matches!(go.phase, crate::go::Phase::Stranded { .. });
    if stranded && go.amp > 0.0 && need.abs() < go.amp {
        // where the water ran out under the boat: the boat on its side on the falling slope
        let at = 1.0 - (-need / go.amp).acos() / std::f32::consts::TAU;
        aground(p, s, [x0 + (x1 - x0) * at, y_of(need)], r);
    }
    // the sun on the water's top, now; stranded past the tide's end, it sets
    let phi = go.phi.clamp(0.0, 1.0);
    let x = x0 + (x1 - x0) * phi;
    let set = if stranded {
        ((go.phi - 1.0) * 6.0).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mid = y_of(go.tide_at(phi)) - r * 1.25 * (1.0 - set) + set * r * 0.9;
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

/// The little boat on its side in the band above, at the point `q` (px) where the water ran out, `r` the
/// sun's radius.
fn aground(p: &mut Painter, s: f32, q: [f32; 2], r: f32) {
    let [x, y] = q;
    figure(p, s * 0.6, |p, b| {
        b.line(
            p,
            [x - r * 0.9, y - r * 0.5],
            [x + r * 0.7, y - r * 0.1],
            r * 0.28,
            WOOD,
        );
    });
    p.line(
        [x - r * 0.6, y - r * 0.55],
        [x + r * 0.5, y - r * 0.27],
        r * 0.07,
        0.6,
        VERMILION,
    );
}

/// The honey brought home, as pots of it stood in a row on a shelf across the band below, one a comb;
/// today's `fresh` are set down as `grow` goes 0 to 1.
pub fn tally(
    p: &mut Painter,
    pl: &Place,
    band_top: f32,
    band: f32,
    combs: u32,
    fresh: u32,
    grow: f32,
) {
    let s = pl.s;
    let w = crate::creeks::GX as f32 * s;
    let per = 16;
    let gap = w * 0.84 / per as f32;
    let n = combs.min(per * 2);
    let rows = if n > per { 2 } else { 1 };
    let h = (gap * 0.9).min(band * 0.2);
    for row in 0..rows {
        let y = band_top + band * 0.12 + h * 1.15 * (row + 1) as f32;
        let x0 = pl.o[0] + w * 0.08;
        let x1 = pl.o[0] + w * 0.92;
        figure(p, s * 0.5, |p, b| {
            b.line(p, [x0, y + s * 0.1], [x1, y + s * 0.1], s * 0.1, WOOD)
        });
        for k in (row * per)..n.min((row + 1) * per) {
            let x = x0 + gap * ((k % per) as f32 + 0.5);
            let g = if k + fresh >= n { grow } else { 1.0 };
            crate::comb::pot(p, s * 0.6, [x, y], h, g);
        }
    }
}
