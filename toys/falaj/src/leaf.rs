//! The leaf round the picture, as the 1315 copy's leaves are made: the text block ruled off in a jadwal
//! (a band of gold between ink lines, a fine blue line outside it), the panels above the picture and below
//! it illuminated as a heading is, with the one real word فلج in gold in the top one; and the verso's hand
//! showing faintly through the paper.

use crate::brush::{ink, mix, oval, rect, Brush};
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

/// The panels above the picture and below it, illuminated as a chapter's heading is: a lapis band with a gold
/// scroll of vine, and in the top one a cartouche holding the one word فلج, falaj, written with the reed pen
/// in ink, gold laid in its strokes. The bottom band is split by the channel where it runs out of the
/// picture.
pub fn panels(b: &mut Brush) {
    let (y0, y1) = (TEXT_TOP + 4.0, TEXT_BOTTOM - 4.0);
    let mid = (y0 + y1) * 0.5;
    band(b, X0 + 6.0, X1 - 6.0, y0, y1);
    let cart = [SPINE_X, mid];
    scroll(b, X0 + 10.0, cart[0] - 66.0, mid, 8.0, 34.0);
    scroll(b, cart[0] + 66.0, X1 - 10.0, mid, 8.0, 34.0);
    cartouche(b, cart, [54.0, 17.5]);
    word(b, [cart[0], mid + 1.0], 0.86);
    let (f0, f1) = (FOOT_TOP + 4.0, FOOT_BOTTOM - 4.0);
    let fm = (f0 + f1) * 0.5;
    band(b, X0 + 6.0, SPINE_X - 12.0, f0, f1);
    band(b, SPINE_X + 12.0, X1 - 6.0, f0, f1);
    scroll(b, X0 + 10.0, SPINE_X - 16.0, fm, 5.0, 22.0);
    scroll(b, SPINE_X + 16.0, X1 - 10.0, fm, 5.0, 22.0);
}

/// A band of lapis ground, ruled in ink with a gold line inside.
fn band(b: &mut Brush, x0: f64, x1: f64, y0: f64, y1: f64) {
    let r = rect(x0, y0, x1, y1);
    b.fill(&r, ink::LAPIS, 1.0);
    b.outline(&r, 0.7);
    let g = [
        [x0 + 1.6, y0 + 1.6],
        [x1 - 1.6, y0 + 1.6],
        [x1 - 1.6, y1 - 1.6],
        [x0 + 1.6, y1 - 1.6],
        [x0 + 1.6, y0 + 1.6],
    ];
    b.pen(&g, 0.5, ink::GOLD, 0.9);
}

/// The vine scroll: a gold stem waving along the band, a curl off each wave ending in a white trefoil,
/// and red dots between, as a headpiece's ground is filled.
fn scroll(b: &mut Brush, x0: f64, x1: f64, y: f64, amp: f64, period: f64) {
    let stem: Vec<[f64; 2]> = (0..=((x1 - x0) / 1.5) as usize)
        .map(|k| {
            let x = x0 + k as f64 * 1.5;
            [
                x,
                y + amp * (std::f64::consts::TAU * (x - x0) / period).sin(),
            ]
        })
        .collect();
    b.pen(&stem, 1.3, ink::INK, 0.9);
    b.pen(&stem, 0.8, ink::GOLD, 1.0);
    let half = period * 0.5;
    let mut k = 0;
    let mut x = x0 + period * 0.25;
    while x < x1 - 4.0 {
        // at each crest the curl turns into the hollow of the wave
        let up = if k % 2 == 0 { -1.0 } else { 1.0 };
        let c = [x + half * 0.3, y + up * amp * 0.55];
        let curl: Vec<[f64; 2]> = (0..=10)
            .map(|j| {
                let t = j as f64 / 10.0;
                let a = std::f64::consts::PI * (1.0 + 1.3 * t);
                let r = amp * 0.5 * (1.0 - 0.55 * t);
                [c[0] + r * a.cos(), c[1] - up * r * a.sin()]
            })
            .collect();
        b.pen(&curl, 0.7, ink::GOLD, 1.0);
        if let Some(&e) = curl.last() {
            for j in 0..3 {
                let a = j as f64 * 2.1 - 1.57;
                let s = amp * 0.16;
                b.dab(
                    [e[0] + a.cos() * s, e[1] + a.sin() * s],
                    s * 0.9,
                    ink::WHITE,
                    1.0,
                );
            }
        }
        b.dab(
            [x + half * 0.5, y - up * amp * 0.75],
            amp * 0.12,
            ink::VERMILION,
            1.0,
        );
        x += half;
        k += 1;
    }
}

/// The cartouche: a buff field with a gold edge and a gold finial at each end.
fn cartouche(b: &mut Brush, c: [f64; 2], r: [f64; 2]) {
    let edge = oval(c, r, 0.0, std::f64::consts::TAU, 40);
    b.fill(&edge, mix(ink::WHITE, ink::ORPIMENT, 0.12), 1.0);
    b.pen(&edge, 2.2, ink::GOLD, 1.0);
    b.outline(&edge, 0.5);
    for s in [-1.0, 1.0] {
        let tip = [
            [c[0] + s * (r[0] - 1.0), c[1] - 4.0],
            [c[0] + s * (r[0] + 9.0), c[1]],
            [c[0] + s * (r[0] - 1.0), c[1] + 4.0],
        ];
        b.fill(&tip, ink::GOLD, 1.0);
        b.outline(&tip, 0.5);
        b.dab([c[0] + s * (r[0] + 9.5), c[1]], 1.4, ink::VERMILION, 1.0);
    }
}

/// فلج, falaj, as a scribe's reed pen writes it, in ink with a line of gold laid in it: the fa's head and its
/// dot, joined along the line to the tall lam, and the final jim's head with its bowl swung under the line
/// and its dot inside. Drawn in units of a box 60 wide (its baseline at 0, up negative), centred on `at`.
fn word(b: &mut Brush, at: [f64; 2], k: f64) {
    let p = |x: f64, y: f64| [at[0] + (x - 33.0) * k, at[1] + (y + 6.0) * k];
    let head: Vec<[f64; 2]> = (0..=12)
        .map(|a| {
            let a = a as f64 / 12.0 * std::f64::consts::TAU;
            p(51.0 + 4.0 * a.cos(), -6.0 + 3.6 * a.sin())
        })
        .collect();
    let strokes: [&[[f64; 2]]; 5] = [
        &head,
        &[p(55.0, -5.0), p(55.0, -1.0), p(52.0, 0.0), p(37.0, 0.0)],
        &[p(38.0, -26.0), p(37.5, -3.0), p(35.0, 0.0), p(31.0, 0.0)],
        &[p(31.0, 0.0), p(26.0, -6.0), p(22.0, -8.5), p(12.0, -9.5)],
        &[
            p(17.0, -8.4),
            p(12.0, -4.0),
            p(9.5, 2.0),
            p(11.5, 8.0),
            p(17.0, 11.5),
            p(26.0, 12.5),
            p(34.0, 11.0),
            p(39.0, 7.5),
        ],
    ];
    let dots = [p(51.0, -14.0), p(21.0, 1.5)];
    for (w, c) in [(3.4, ink::INK), (1.3, ink::GOLD)] {
        for s in strokes {
            b.pen(s, w * k, c, 1.0);
        }
        // the dots are the nib's own lozenge
        for d in dots {
            let r = if c == ink::INK { 2.5 } else { 1.1 } * k;
            let lozenge = [
                [d[0], d[1] - r],
                [d[0] + r, d[1]],
                [d[0], d[1] + r],
                [d[0] - r, d[1]],
            ];
            b.fill(&lozenge, c, 1.0);
        }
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
