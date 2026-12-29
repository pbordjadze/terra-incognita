//! The setting on the folio: the sky, the ridge the falaj comes out of, the mosque and the houses that
//! drink first, the channel, the sundial and its watcher, the wadi below, the page's rulings. Drawn flat
//! in elevation as the 1315 painter drew al-Jazari's machines: every part shown whole, from the side, its
//! water in bands of blue with white waves.

use crate::brush::{ink, mix, oval, rect, Brush};
use crate::garden::STONE;
use crate::level::Rng;
use crate::sim::{Phase, Water};

/// Where the falaj comes out of the ground (the shari'a), and the spine channel's line.
pub const SHARIA: [f64; 2] = [195.0, 170.0];
pub const SPINE_X: f64 = 195.0;
pub const SPINE_TOP: f64 = 300.0;
/// The sky's top, under the leaf's text panel (`leaf.rs`).
pub const SKY_TOP: f64 = crate::leaf::TEXT_BOTTOM + 2.0;
/// The spine runs out of the picture through the bottom panel and the frame.
pub const SPINE_END: f64 = 836.0;
/// The mosque's pool and the houses' drinking step, on branches of the head channel.
const POOL: [f64; 2] = [118.0, 208.0];
const STEP: [f64; 2] = [262.0, 240.0];
/// The sundial's pole (its foot) and the ground it throws its shadow on.
pub const POLE: [f64; 2] = [168.0, 292.0];
const POLE_H: f64 = 34.0;
const DIAL_X0: f64 = 34.0;

/// What the drawing needs to know beyond the sim: the drawing's number (the waves step with it) and
/// when the watcher last raised his hand.
pub struct Moment<'a> {
    pub w: &'a Water,
    pub drawing: i64,
    /// seconds since the last athar's line was crossed
    pub since_athar: f64,
    /// how far down the spine the water runs: to the lowest open gate, or on to the wadi
    pub spine_to: f64,
}

/// The water's surface in a channel from `a` to `b` (axis-aligned), `width` folio units across when
/// full, `full` 0..1 of that: blue, with white wave marks stepping along with each drawing.
pub fn water(b: &mut Brush, a: [f64; 2], c: [f64; 2], width: f64, full: f64, step: i64) {
    if full <= 0.01 {
        return;
    }
    let w = width * (0.35 + 0.65 * full.min(1.0));
    let horiz = (c[1] - a[1]).abs() < (c[0] - a[0]).abs();
    let (x0, x1, y0, y1) = if horiz {
        (
            a[0].min(c[0]),
            a[0].max(c[0]),
            a[1] - w * 0.5,
            a[1] + w * 0.5,
        )
    } else {
        (
            a[0] - w * 0.5,
            a[0] + w * 0.5,
            a[1].min(c[1]),
            a[1].max(c[1]),
        )
    };
    b.fill(
        &rect(x0, y0, x1, y1),
        mix(ink::LAPIS, ink::VERDIGRIS, 0.35),
        1.0,
    );
    // the waves: little white arcs, one every 9 units, moving downstream a third of that a drawing
    let len = if horiz { x1 - x0 } else { y1 - y0 };
    let gap = 9.0;
    let dir = if horiz {
        (c[0] - a[0]).signum()
    } else {
        (c[1] - a[1]).signum()
    };
    let shift = (step.rem_euclid(3) as f64) * gap / 3.0;
    let mut u = shift;
    while u < len - 2.0 {
        let along = if dir >= 0.0 { u } else { len - u };
        let pts: Vec<[f64; 2]> = (0..5)
            .map(|k| {
                let q = k as f64 / 4.0;
                let off = (q * std::f64::consts::PI).sin() * w * 0.18;
                if horiz {
                    [x0 + along + q * 4.0, (y0 + y1) * 0.5 - off]
                } else {
                    // the arcs bow downstream
                    [
                        (x0 + x1) * 0.5 - w * 0.25 + q * w * 0.5,
                        y0 + along + off * dir,
                    ]
                }
            })
            .collect();
        b.pen(&pts, 0.7, ink::WHITE, 0.85);
        u += gap;
    }
}

/// A channel's stone banks from `a` to `c`.
pub fn banks(b: &mut Brush, a: [f64; 2], c: [f64; 2], width: f64) {
    let horiz = (c[1] - a[1]).abs() < (c[0] - a[0]).abs();
    let h = width * 0.5 + 1.2;
    if horiz {
        b.fill(
            &rect(a[0].min(c[0]), a[1] - h, a[0].max(c[0]), a[1] + h),
            ink::STONE,
            0.7,
        );
        b.pen(&[[a[0], a[1] - h], [c[0], c[1] - h]], 0.9, ink::INK, 0.9);
        b.pen(&[[a[0], a[1] + h], [c[0], c[1] + h]], 0.9, ink::INK, 0.9);
    } else {
        b.fill(
            &rect(a[0] - h, a[1].min(c[1]), a[0] + h, a[1].max(c[1])),
            ink::STONE,
            0.7,
        );
        b.pen(&[[a[0] - h, a[1]], [c[0] - h, c[1]]], 0.9, ink::INK, 0.9);
        b.pen(&[[a[0] + h, a[1]], [c[0] + h, c[1]]], 0.9, ink::INK, 0.9);
    }
}

/// The sky: a bare page by day, the sun going down over the ridge; by night a lapis ground set with gold
/// stars, one rising over the ridge for each athar.
pub fn sky(b: &mut Brush, m: &Moment) {
    let w = m.w;
    let d = w.day();
    dial_stones(b, m);
    if w.plan.night {
        b.fill(&rect(16.0, SKY_TOP, 374.0, 160.0), ink::LAPIS, 1.0);
        let mut r = Rng::new(77);
        for _ in 0..34 {
            let p = [r.range(22.0, 368.0), r.range(SKY_TOP + 6.0, 118.0)];
            star(b, p, r.range(0.8, 1.8), 0.8);
        }
        // the falaj's stars: each rises over the ridge at its athar and climbs
        let n = w.plan.athars;
        let mut r = Rng::new(w.plan.seed ^ 0x57A2);
        for k in 1..=n {
            let x = r.range(40.0, 350.0);
            let since = w.t - k as f64 * w.plan.athar;
            if since < 0.0 {
                continue;
            }
            let y = ridge_y(x) - 4.0 - (since * 2.2).min(ridge_y(x) - SKY_TOP - 14.0);
            let fresh = (1.0 - since / 2.0).max(0.0);
            star(b, [x, y], 4.2 + 2.0 * fresh, 1.0);
            if fresh > 0.0 {
                b.glint([x, y], 9.0, 0.6 * fresh as f32);
            }
        }
        // dawn at the go's end: the sky over the ridge pales
        if d > 0.85 {
            let a = ((d - 0.85) / 0.15) as f32;
            b.fill(&rect(16.0, 110.0, 374.0, 160.0), ink::PINK, 0.5 * a);
        }
    } else {
        // the afternoon sun goes down to the ridge in the west (the page's right)
        // it touches the ridge at the go's end: sunset is the go's end
        let c = [262.0 + 70.0 * d, SKY_TOP + 30.0 + 62.0 * d * d];
        sun(b, c, m.drawing);
    }
}

fn star(b: &mut Brush, c: [f64; 2], r: f64, a: f32) {
    for k in 0..4 {
        let ang = k as f64 * std::f64::consts::FRAC_PI_4;
        let (s, co) = ang.sin_cos();
        b.pen(
            &[[c[0] - co * r, c[1] - s * r], [c[0] + co * r, c[1] + s * r]],
            0.55 * r.min(2.0),
            ink::GOLD,
            a,
        );
    }
    b.dab(c, r * 0.4, ink::ORPIMENT, a);
}

fn sun(b: &mut Brush, c: [f64; 2], drawing: i64) {
    // its rays step round, as a wheel turned by the water would
    let turn = (drawing.rem_euclid(16)) as f64 * std::f64::consts::TAU / 128.0;
    for k in 0..16 {
        let a = turn + k as f64 * std::f64::consts::TAU / 16.0;
        let (s, co) = a.sin_cos();
        let r1 = if k % 2 == 0 { 25.0 } else { 20.0 };
        b.pen(
            &[
                [c[0] + co * 15.0, c[1] + s * 15.0],
                [c[0] + co * r1, c[1] + s * r1],
            ],
            1.5,
            ink::GOLD,
            0.95,
        );
    }
    b.oval(c, [13.0, 13.0], ink::GOLD, 0.9);
    b.glint(c, 22.0, 0.25);
}

/// The ridge's line (its front), folio units down from the top at `x`.
pub fn ridge_y(x: f64) -> f64 {
    142.0 - 16.0 * (x * 0.021).sin() - 9.0 * (x * 0.057 + 1.3).sin() - 5.0 * (x * 0.13).cos()
}

/// The ridge: Mamluk rocks, lobed, banded in pink, ochre and lilac, each lobe's edge drawn in.
pub fn ridge(b: &mut Brush, night: bool) {
    let back: Vec<[f64; 2]> = (0..=36)
        .map(|k| {
            let x = 14.0 + k as f64 * 362.0 / 36.0;
            [x, ridge_y(x) - 22.0 - 10.0 * (x * 0.09 + 2.0).sin().abs()]
        })
        .collect();
    let front: Vec<[f64; 2]> = (0..=36)
        .map(|k| {
            let x = 14.0 + k as f64 * 362.0 / 36.0;
            [x, ridge_y(x)]
        })
        .collect();
    let shade = if night { 0.35 } else { 0.0 };
    let mut poly = back.clone();
    poly.push([376.0, 175.0]);
    poly.push([14.0, 175.0]);
    b.fill(&poly, mix(ink::LILAC, ink::LAPIS, shade), 1.0);
    b.pen(&back, 1.0, ink::INK, 0.85);
    let mut poly = front.clone();
    poly.push([376.0, 182.0]);
    poly.push([14.0, 182.0]);
    b.fill(&poly, mix(ink::PINK, ink::UMBER, shade), 1.0);
    b.pen(&front, 1.2, ink::INK, 0.9);
    // the lobes: scallops drawn along the face, and bands of ochre in them
    let mut r = Rng::new(1315);
    for row in 0..3 {
        let y_off = 9.0 + row as f64 * 10.0;
        let mut x = 18.0 + r.range(0.0, 12.0);
        while x < 370.0 {
            let w = r.range(16.0, 30.0);
            let c = [x + w * 0.5, ridge_y(x + w * 0.5) + y_off];
            let arc = oval(
                c,
                [w * 0.5, 5.0],
                std::f64::consts::PI,
                std::f64::consts::TAU,
                8,
            );
            if row == 1 {
                let mut band = arc.clone();
                band.push([c[0] + w * 0.5, c[1] + 3.0]);
                band.push([c[0] - w * 0.5, c[1] + 3.0]);
                b.fill(&band, mix(ink::OCHRE, ink::UMBER, shade), 0.8);
            }
            b.pen(&arc, 0.6, ink::INK, 0.6);
            x += w + r.range(2.0, 8.0);
        }
    }
    // the tunnel's mouth, where the water comes out of the hill
    let m = SHARIA;
    let arch = oval(
        [m[0], m[1] - 2.0],
        [10.0, 11.0],
        std::f64::consts::PI,
        std::f64::consts::TAU,
        10,
    );
    let mut mouth = arch.clone();
    mouth.push([m[0] + 10.0, m[1] + 4.0]);
    mouth.push([m[0] - 10.0, m[1] + 4.0]);
    b.fill(&mouth, ink::INK, 0.9);
    b.outline(&mouth, 1.2);
}

/// The mosque and its pool, the houses and their drinking step, and the head channel feeding them.
pub fn village(b: &mut Brush, m: &Moment) {
    let w = m.w;
    let drinks = w.drink > 0.0;
    let full = if drinks { 1.0 } else { 0.0 };
    // the head channel down from the tunnel, and the two little branches that drink first
    banks(b, [SPINE_X, SHARIA[1] + 4.0], [SPINE_X, SPINE_TOP], 9.0);
    banks(b, [POOL[0] + 18.0, POOL[1]], [SPINE_X - 5.0, POOL[1]], 4.0);
    banks(b, [SPINE_X + 5.0, STEP[1]], [STEP[0] - 6.0, STEP[1]], 4.0);
    water(
        b,
        [SPINE_X, SHARIA[1] + 4.0],
        [SPINE_X, SPINE_TOP],
        9.0,
        w.flow(),
        m.drawing,
    );
    water(
        b,
        [SPINE_X - 5.0, POOL[1]],
        [POOL[0] + 18.0, POOL[1]],
        4.0,
        full,
        m.drawing,
    );
    water(
        b,
        [SPINE_X + 5.0, STEP[1]],
        [STEP[0] - 6.0, STEP[1]],
        4.0,
        full,
        m.drawing,
    );
    mosque(b, drinks, m.drawing);
    houses(b, drinks);
}

fn mosque(b: &mut Brush, drinks: bool, drawing: i64) {
    // the prayer hall: whitewashed, flat roofed, a dome over its mihrab, a crenellated parapet
    let (x0, x1, y0, y1) = (40.0, 136.0, 176.0, 200.0);
    b.fill(&rect(x0, y0, x1, y1), ink::WHITE, 1.0);
    b.outline(&rect(x0, y0, x1, y1), 1.0);
    for k in 0..8 {
        let x = x0 + 4.0 + k as f64 * 12.0;
        b.fill(&rect(x, y0 - 4.0, x + 6.0, y0), ink::WHITE, 1.0);
        b.outline(&rect(x, y0 - 4.0, x + 6.0, y0), 0.6);
    }
    let dome = oval(
        [66.0, y0 - 4.0],
        [13.0, 14.0],
        std::f64::consts::PI,
        std::f64::consts::TAU,
        14,
    );
    b.fill(&dome, ink::WHITE, 1.0);
    b.pen(&dome, 1.0, ink::INK, 0.9);
    b.pen(&[[66.0, y0 - 18.0], [66.0, y0 - 25.0]], 0.8, ink::GOLD, 1.0);
    b.dab([66.0, y0 - 26.0], 1.4, ink::GOLD, 1.0);
    // arched doors in vermilion
    for k in 0..3 {
        let cx = 84.0 + k as f64 * 18.0;
        let arch = oval(
            [cx, y0 + 12.0],
            [4.5, 6.0],
            std::f64::consts::PI,
            std::f64::consts::TAU,
            8,
        );
        let mut door = arch.clone();
        door.push([cx + 4.5, y1]);
        door.push([cx - 4.5, y1]);
        b.fill(&door, ink::VERMILION, 0.9);
        b.outline(&door, 0.6);
    }
    // the washing pool beside it, fed first
    let p = rect(POOL[0] - 22.0, POOL[1] - 5.0, POOL[0] + 18.0, POOL[1] + 6.0);
    b.fill(&p, ink::STONE, 1.0);
    if drinks {
        b.fill(
            &rect(POOL[0] - 20.0, POOL[1] - 3.0, POOL[0] + 16.0, POOL[1] + 4.0),
            mix(ink::LAPIS, ink::VERDIGRIS, 0.35),
            1.0,
        );
        let s = drawing.rem_euclid(3) as f64 * 3.0;
        for k in 0..4 {
            let x = POOL[0] - 18.0 + s + k as f64 * 9.0;
            b.pen(
                &[[x, POOL[1]], [x + 2.0, POOL[1] - 1.0], [x + 4.0, POOL[1]]],
                0.6,
                ink::WHITE,
                0.8,
            );
        }
    } else {
        b.fill(
            &rect(POOL[0] - 20.0, POOL[1] - 3.0, POOL[0] + 16.0, POOL[1] + 4.0),
            ink::SOIL,
            1.0,
        );
        b.pen(
            &[
                [POOL[0] - 14.0, POOL[1]],
                [POOL[0] - 6.0, POOL[1] + 2.0],
                [POOL[0] + 2.0, POOL[1] - 1.0],
            ],
            0.5,
            ink::UMBER,
            0.8,
        );
    }
    b.outline(&p, 0.9);
}

fn houses(b: &mut Brush, drinks: bool) {
    // mud-brick houses, flat roofs and small square windows, stepping up the slope
    let blocks = [
        (236.0, 182.0, 268.0, 226.0),
        (266.0, 190.0, 304.0, 230.0),
        (302.0, 178.0, 340.0, 226.0),
        (336.0, 194.0, 372.0, 232.0),
    ];
    for (i, &(x0, y0, x1, y1)) in blocks.iter().enumerate() {
        let c = if i % 2 == 0 {
            ink::OCHRE
        } else {
            mix(ink::OCHRE, ink::PINK, 0.5)
        };
        b.fill(&rect(x0, y0, x1, y1), c, 1.0);
        b.outline(&rect(x0, y0, x1, y1), 0.9);
        for k in 0..2 {
            let wx = x0 + 7.0 + k as f64 * ((x1 - x0) - 18.0);
            b.fill(&rect(wx, y0 + 8.0, wx + 5.0, y0 + 14.0), ink::INK, 0.85);
        }
        b.fill(
            &rect(
                x0 + (x1 - x0) * 0.4,
                y1 - 13.0,
                x0 + (x1 - x0) * 0.4 + 7.0,
                y1,
            ),
            ink::UMBER,
            1.0,
        );
    }
    // the drinking step: a stone basin, a jar on it, full when the water reaches it
    let s = STEP;
    b.fill(
        &rect(s[0] - 6.0, s[1] - 4.0, s[0] + 10.0, s[1] + 5.0),
        ink::STONE,
        1.0,
    );
    if drinks {
        b.fill(
            &rect(s[0] - 5.0, s[1] - 2.0, s[0] + 9.0, s[1] + 3.0),
            mix(ink::LAPIS, ink::VERDIGRIS, 0.35),
            1.0,
        );
    }
    b.outline(&rect(s[0] - 6.0, s[1] - 4.0, s[0] + 10.0, s[1] + 5.0), 0.8);
    let jar = oval(
        [s[0] + 16.0, s[1] - 2.0],
        [5.0, 6.5],
        0.0,
        std::f64::consts::TAU,
        12,
    );
    b.fill(&jar, ink::VERMILION, 0.95);
    b.outline(&jar, 0.7);
    b.fill(
        &rect(s[0] + 14.0, s[1] - 11.0, s[0] + 18.0, s[1] - 7.0),
        ink::VERMILION,
        0.95,
    );
}

/// The sundial: a pole and lines scored on the ground, a line for each athar of the go; the pole's
/// shadow, and the watcher at its end who raises his hand as the shadow's tip crosses a line (as the
/// scribe of al-Jazari's elephant clock does at each half hour). At night the dial is dark and each
/// risen star is marked on it in gold.
pub fn sundial(b: &mut Brush, m: &Moment) {
    let w = m.w;
    let n = w.plan.athars as usize;
    let ground = [
        [DIAL_X0 - 6.0, POLE[1] - 6.0],
        [POLE[0] + 6.0, POLE[1] - 6.0],
        [POLE[0] + 12.0, POLE[1] + 16.0],
        [DIAL_X0 - 12.0, POLE[1] + 16.0],
    ];
    b.fill(&ground, mix(ink::SOIL, ink::STONE, 0.4), 1.0);
    b.outline(&ground, 0.8);
    // a line an athar: those the shadow has crossed inked over, those to come in red, and the last, the
    // go's end, long and in gold
    let passed = (w.t / w.plan.athar).floor() as usize;
    for k in 0..=n {
        let x = tip_x(k as f64 / n as f64);
        if k == n {
            b.pen(
                &[[x + 1.0, POLE[1] - 9.0], [x - 2.0, POLE[1] + 9.0]],
                1.8,
                ink::GOLD,
                1.0,
            );
            b.dab([x + 1.0, POLE[1] - 10.0], 2.0, ink::GOLD, 1.0);
            b.glint([x, POLE[1]], 8.0, 0.3);
        } else {
            let c = if k <= passed {
                ink::INK
            } else {
                ink::VERMILION
            };
            b.pen(&[[x, POLE[1] - 5.0], [x - 1.5, POLE[1] + 5.0]], 0.9, c, 0.9);
        }
    }
    let d = w.day();
    dial_stones(b, m);
    if w.plan.night {
        for k in 1..=passed.min(n) {
            let x = (tip_x((k - 1) as f64 / n as f64) + tip_x(k as f64 / n as f64)) * 0.5;
            star(b, [x, POLE[1]], 2.2, 1.0);
        }
    } else {
        // the shadow from the pole's foot to its tip, lengthening as the sun goes down
        let tip = tip_x(d);
        b.pen(
            &[[POLE[0], POLE[1]], [tip, POLE[1] + 1.0]],
            2.4,
            ink::INK,
            0.55,
        );
        b.dab([tip, POLE[1] + 1.0], 1.6, ink::INK, 0.7);
    }
    b.pen(
        &[[POLE[0], POLE[1]], [POLE[0], POLE[1] - POLE_H]],
        1.6,
        ink::UMBER,
        1.0,
    );
    b.dab([POLE[0], POLE[1] - POLE_H], 1.5, ink::INK, 1.0);
    watcher(b, m, [POLE[0] + 6.0, POLE[1] + 4.0]);
}

/// A white stone in each athar of the dial, as the owners' stones are: the shadow inks it over as it
/// crosses, and as each athar passes the stone just spent glints in gold, with the stone each open
/// garden spent in the same half hour (`garden::stones`): the dial is the ruler their time is measured by.
fn dial_stones(b: &mut Brush, m: &Moment) {
    let w = m.w;
    let n = w.plan.athars as usize;
    let gone = w.day() * n as f64;
    let cell = (tip_x(0.0) - tip_x(1.0)) / n as f64;
    let r = [
        STONE[0].min(cell * 0.4),
        STONE[1].min(cell * 0.4) * STONE[1] / STONE[0],
    ];
    let y = POLE[1] + 9.0;
    for k in 0..n {
        let c = [tip_x((k as f64 + 0.5) / n as f64), y];
        b.oval(c, r, ink::WHITE, 0.7);
        let used = (gone - k as f64).clamp(0.0, 1.0);
        if used > 0.0 {
            // spent from the edge in, as the garden's are
            let a = std::f64::consts::TAU * used;
            let mut pie = vec![c];
            pie.extend(oval(
                c,
                r,
                -std::f64::consts::FRAC_PI_2,
                -std::f64::consts::FRAC_PI_2 + a,
                12,
            ));
            b.fill(&pie, ink::INK, 0.88);
        }
    }
    if let Some(k) = athar_pulse(m) {
        let last = (gone.floor() as usize).clamp(1, n) - 1;
        let c = [tip_x((last as f64 + 0.5) / n as f64), y];
        b.dab(c, r[0] + 1.0, ink::GOLD, 0.7 * k);
        b.glint(c, 18.0, 0.9 * k);
        b.ring(c, r[0] + 3.0, 1.8, ink::GOLD, k);
    }
}

/// How bright the gold pulse of the athar just passed is now, if it still shows.
pub fn athar_pulse(m: &Moment) -> Option<f32> {
    let s = m.since_athar;
    if m.w.phase != Phase::Running || m.w.t < m.w.plan.athar * 0.5 || !(0.0..1.4).contains(&s) {
        return None;
    }
    Some((1.0 - s / 1.4).powf(0.7) as f32)
}

/// Where the shadow's tip lies at `d` of the go (0..1).
pub fn tip_x(d: f64) -> f64 {
    POLE[0] - 14.0 - (POLE[0] - 14.0 - DIAL_X0) * d
}

/// The watcher: a seated figure in a red robe and white turban, his arm on a pin, raised for a moment
/// at each athar, both arms when the go is won.
fn watcher(b: &mut Brush, m: &Moment, foot: [f64; 2]) {
    let x = foot[0] + 8.0;
    let y = foot[1];
    let robe = [
        [x - 7.0, y],
        [x + 7.0, y],
        [x + 4.0, y - 15.0],
        [x - 4.0, y - 15.0],
    ];
    b.fill(&robe, ink::VERMILION, 1.0);
    b.outline(&robe, 0.8);
    b.oval(
        [x, y - 19.0],
        [3.6, 4.0],
        mix(ink::PINK, ink::WHITE, 0.4),
        0.6,
    );
    let turban = oval([x, y - 22.0], [4.6, 2.8], 0.0, std::f64::consts::TAU, 10);
    b.fill(&turban, ink::WHITE, 1.0);
    b.outline(&turban, 0.6);
    let won = matches!(m.w.phase, Phase::Won(_));
    // the arm turns on its pin at the shoulder: down, or up for the athar
    let up = won || m.since_athar < 1.2;
    let arm = |b: &mut Brush, side: f64, up: bool| {
        let sh = [x + side * 3.5, y - 13.0];
        let hand = if up {
            [sh[0] + side * 4.0, sh[1] - 10.0]
        } else {
            [sh[0] + side * 3.0, sh[1] + 8.0]
        };
        b.pen(&[sh, hand], 2.2, ink::VERMILION, 1.0);
        b.pen(&[sh, hand], 0.5, ink::INK, 0.9);
        b.dab(hand, 1.3, mix(ink::PINK, ink::WHITE, 0.4), 1.0);
    };
    arm(b, -1.0, up);
    arm(b, 1.0, won);
}

/// The spine channel below the gardens: the water no one's gate takes runs on down it, through the text
/// and out of the picture's frame to the wadi below the leaf.
pub fn wadi(b: &mut Brush, m: &Moment) {
    banks(b, [SPINE_X, SPINE_TOP], [SPINE_X, SPINE_END], 7.0);
    if m.spine_to > SPINE_TOP {
        water(
            b,
            [SPINE_X, SPINE_TOP],
            [SPINE_X, m.spine_to.min(SPINE_END)],
            7.0,
            1.0,
            m.drawing,
        );
    }
}
