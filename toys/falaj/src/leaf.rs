//! The leaf round the picture, as the 1315 copy's leaves are made: the text block ruled off in a jadwal
//! (a band of gold between ink lines, a fine blue line outside it), the scribe's naskh above the picture
//! and below it, its sections parted by gold roundels, the first words in red; and the verso's hand
//! showing faintly through the paper. The script is the pen's rhythm of naskh (its letters' heights,
//! bowls, loops and dots, drawn right to left), not words: nothing on the leaf is to be read.

use crate::brush::{ink, mix, Brush};
use crate::level::Rng;
use crate::page::SPINE_X;

/// The text panel above the picture, and the one below it (folio units).
pub const TEXT_TOP: f64 = 16.0;
pub const TEXT_BOTTOM: f64 = 64.0;
pub const FOOT_TOP: f64 = 802.0;
const FOOT_BOTTOM: f64 = 832.0;
const X0: f64 = 12.0;
const X1: f64 = 378.0;

/// The jadwal round the text block, and across it where the picture meets the text. `won`: seconds since
/// a go was won, when the gold of the rulings catches the light all the way round, a glint running along it.
pub fn frame(b: &mut Brush, won: Option<f64>) {
    let gold = |b: &mut Brush, a: [f64; 2], c: [f64; 2], horiz: bool| {
        let (dx, dy) = if horiz { (0.0, 1.0) } else { (1.0, 0.0) };
        let band = [
            [a[0] - dx * 1.3, a[1] - dy * 1.3],
            [c[0] - dx * 1.3, c[1] - dy * 1.3],
            [c[0] + dx * 1.3, c[1] + dy * 1.3],
            [a[0] + dx * 1.3, a[1] + dy * 1.3],
        ];
        b.fill(&band, ink::GOLD, 1.0);
        for s in [-1.7, 1.7] {
            b.pen(
                &[
                    [a[0] + dx * s, a[1] + dy * s],
                    [c[0] + dx * s, c[1] + dy * s],
                ],
                0.45,
                ink::INK,
                0.95,
            );
        }
    };
    let (y0, y1) = (TEXT_TOP - 4.0, FOOT_BOTTOM + 2.0);
    gold(b, [X0, y0], [X1, y0], true);
    gold(b, [X0, y1], [X1, y1], true);
    gold(b, [X0, y0], [X0, y1], false);
    gold(b, [X1, y0], [X1, y1], false);
    gold(b, [X0, TEXT_BOTTOM], [X1, TEXT_BOTTOM], true);
    gold(b, [X0, FOOT_TOP], [X1, FOOT_TOP], true);
    // the fine blue line outside, ruled with the same straightedge
    let o = 4.0;
    let blue = mix(ink::LAPIS, ink::WHITE, 0.15);
    let outer = [
        [X0 - o, y0 - o],
        [X1 + o, y0 - o],
        [X1 + o, y1 + o],
        [X0 - o, y1 + o],
        [X0 - o, y0 - o],
    ];
    b.pen(&outer, 0.5, blue, 0.9);
    if let Some(k) = won {
        shine(b, k, y0, y1);
    }
}

/// Glints going round the frame's gold, two laps in the seconds a won go is shown.
fn shine(b: &mut Brush, k: f64, y0: f64, y1: f64) {
    let (w, h) = (X1 - X0, y1 - y0);
    let lap = 2.0 * (w + h);
    let at = |u: f64| -> [f64; 2] {
        let u = u.rem_euclid(lap);
        if u < w {
            [X0 + u, y0]
        } else if u < w + h {
            [X1, y0 + u - w]
        } else if u < 2.0 * w + h {
            [X1 - (u - w - h), y1]
        } else {
            [X0, y1 - (u - 2.0 * w - h)]
        }
    };
    let fade = (k / 0.4).min(1.0) * (1.0 - ((k - 3.6) / 0.9).clamp(0.0, 1.0));
    for j in 0..6 {
        let u = k * lap / 2.2 + j as f64 * lap / 6.0;
        for t in 0..4 {
            let a = (fade * (1.0 - t as f64 * 0.22)) as f32;
            b.glint(at(u - t as f64 * 5.0), 6.0, 0.9 * a);
        }
    }
}

/// The text above the picture and below it: three lines over, one under, split by the channel where it
/// runs out of the picture.
pub fn panels(b: &mut Brush) {
    let mut r = Rng::new(1206);
    for (k, y) in [27.0, 41.0, 55.0].iter().enumerate() {
        line(b, &mut r, *y, X1 - 8.0, X0 + 8.0, k == 0);
    }
    line(b, &mut r, 820.0, X1 - 8.0, SPINE_X + 12.0, false);
    line(b, &mut r, 820.0, SPINE_X - 12.0, X0 + 8.0, false);
}

/// One line of the scribe's hand from `x1` leftward to `x0`, its baseline at `y`.
fn line(b: &mut Brush, r: &mut Rng, y: f64, x1: f64, x0: f64, rubric: bool) {
    let mut x = x1;
    let mut words = 0;
    while x > x0 + 10.0 {
        let w = r.range(12.0, 30.0).min(x - x0);
        // the first words of the first line in red, as a chapter's opening is
        let c = if rubric && words < 2 {
            ink::VERMILION
        } else {
            ink::INK
        };
        word(b, r, [x, y], w, c);
        x -= w + r.range(3.0, 6.0);
        words += 1;
        // a section's end: a gold roundel, ink-ringed, with its three dots
        if words % 5 == 0 && x > x0 + 16.0 {
            let c = [x - 3.0, y - 2.5];
            b.dab(c, 2.6, ink::GOLD, 1.0);
            b.ring(c, 2.9, 0.35, ink::INK, 0.9);
            for k in 0..3 {
                let a = k as f64 * std::f64::consts::TAU / 3.0 - 1.57;
                b.dab(
                    [c[0] + a.cos() * 1.1, c[1] + a.sin() * 1.1],
                    0.4,
                    ink::VERMILION,
                    0.9,
                );
            }
            x -= 9.0;
        }
    }
}

/// A word of naskh, `w` long ending at `at` (its right end; the pen goes leftward): a joined run along
/// the line with teeth, tall alifs and lams rising from it, loops on it, a bowl below it at the end, and
/// dots over and under.
fn word(b: &mut Brush, r: &mut Rng, at: [f64; 2], w: f64, c: [f32; 3]) {
    let (x1, y) = (at[0], at[1]);
    let h = 3.0;
    let mut x = x1;
    let pen = 1.05;
    while x > x1 - w + 3.0 {
        let step = r.range(2.6, 4.6);
        let kind = r.f();
        if kind < 0.2 {
            // an alif or a lam: a tall stroke, broad at its head
            b.pen(&[[x + 0.6, y - h * 2.6], [x, y]], pen * 1.1, c, 0.92);
        } else if kind < 0.32 {
            // a loop sitting on the line (mim, waw, fa)
            b.ring([x - 1.2, y - 1.3], 1.25, 0.45, c, 0.92);
        } else if kind < 0.45 {
            // a tooth
            b.pen(&[[x, y], [x - 0.3, y - h * 0.8]], pen * 0.7, c, 0.92);
        }
        // the joining stroke along the line
        b.pen(&[[x, y], [x - step, y + 0.1]], pen, c, 0.92);
        if r.f() < 0.28 {
            let d = if r.f() < 0.6 {
                [x - step * 0.5, y - h * 1.5]
            } else {
                [x - step * 0.5, y + h * 0.9]
            };
            b.dab(d, 0.55, c, 0.92);
            if r.f() < 0.3 {
                b.dab([d[0] - 1.3, d[1]], 0.55, c, 0.92);
            }
        }
        x -= step;
    }
    // the word's end: a bowl swung down under the line and up again (nun, ya), or a stroke down (ra)
    if r.f() < 0.55 {
        let bowl: Vec<[f64; 2]> = (0..=8)
            .map(|k| {
                let a = k as f64 / 8.0 * std::f64::consts::PI;
                [x - 3.5 + 3.5 * a.cos(), y + 3.2 * a.sin()]
            })
            .collect();
        b.pen(&bowl, pen * 1.2, c, 0.92);
    } else {
        b.pen(&[[x, y], [x - 2.5, y + 3.0]], pen * 1.2, c, 0.92);
    }
}

/// The verso's writing showing through the paper: lines of the scribe's hand, faint and backwards, as on
/// every leaf of the 1315 copy, where the text of the other side shows through round the picture.
pub fn verso(b: &mut Brush) {
    let mut r = Rng::new(715);
    let tone = mix(ink::UMBER, ink::SOIL, 0.3);
    for line in 0..27 {
        let y = 80.0 + line as f64 * 27.0;
        let mut x = 346.0 - r.range(0.0, 20.0);
        let end = 40.0 + r.range(0.0, 30.0);
        while x > end {
            let w = r.range(14.0, 40.0);
            let mut pts = Vec::with_capacity(12);
            let mut u = 0.0;
            while u < w {
                let up = if r.f() < 0.3 {
                    r.range(4.0, 9.0)
                } else {
                    r.range(0.0, 2.0)
                };
                pts.push([x - u, y - up]);
                pts.push([x - u - 1.5, y + r.range(0.0, 1.5)]);
                u += r.range(2.5, 5.0);
            }
            b.pen(&pts, 0.9, tone, 0.05);
            x -= w + r.range(4.0, 9.0);
        }
    }
}
