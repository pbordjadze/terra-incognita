//! The crates and the cart, on cels as the rest (`cels.rs`). The crate at the net's low end takes the
//! olives as they roll off it, heaped as high as they fill it; a player's full crate is carried down to the
//! mule cart waiting on the cart track, set on its bed in the player's colour, and its kilos chalked on its
//! boards a stroke each, in fives, as a tally is kept; the fullest crate on the cart gets an olive sprig
//! laid on its heap. When the crew walks on to the next tree, the cart rolls on with them: the next
//! player's turn. Up to four crates ride on it; a fifth pushes the oldest off the back.

use crate::cels::{mix, Cel, View, EARTH_SHADE, INK, LEAF};
use crate::harvest::{best, Harvest, Phase, CRATE_HALF, CRATE_X, MARKS};
use crate::tree::{Ripe, OLIVES};

const WOOD: [f32; 3] = [0.72, 0.53, 0.31];
const WOOD_DARK: [f32; 3] = [0.46, 0.30, 0.17];
const INSIDE: [f32; 3] = [0.30, 0.19, 0.11];
const CHALK: [f32; 3] = [0.96, 0.94, 0.86];
const IRON: [f32; 3] = [0.25, 0.23, 0.22];
const STRAW: [f32; 3] = [0.80, 0.64, 0.36];
/// How much bigger a player's crate is drawn on the cart, near the camera.
pub const MARK_SIZE: f32 = 1.5;
/// Each player's colour, painted on their crate: red, blue, green, yellow.
pub const PLAYERS: [[f32; 3]; MARKS] = [
    [0.78, 0.19, 0.13],
    [0.18, 0.33, 0.70],
    [0.20, 0.52, 0.26],
    [0.92, 0.72, 0.16],
];
/// The cart's bed: its middle across the screen, how far below the tree's foot (m), its wheels.
const CART_X: f32 = 0.47;
pub const BED: f32 = 2.45;
const WHEEL: f32 = 0.42;
const SLOT: f32 = 1.36;

/// Where the cart's bed is (px: its middle, its top).
fn bed(v: &View) -> [f32; 2] {
    [v.size[0] * CART_X, v.ground + BED * v.s]
}

/// Slot `i`'s middle on the bed (px across), `i` may run past the ends as crates slide.
fn slot(v: &View, i: f32) -> f32 {
    bed(v)[0] + (i - (MARKS as f32 - 1.0) * 0.5) * SLOT * v.s
}

/// A crate at `c` (px, its bottom middle), `k` times its size, `held` olives heaped in it; a player's
/// crate painted in their colour with `tally` kilos chalked on it.
pub fn crate_at(
    cel: &mut Cel,
    c: [f32; 2],
    k: f32,
    held: [u16; 3],
    colour: Option<u8>,
    tally: u16,
) {
    let s = cel.v.s * k;
    let w = CRATE_HALF * s;
    let hgt = 1.2 * w;
    // the inside, seen over the front from a little above: the back boards in shadow
    let rr = w * 0.16;
    let (l, r) = (c[0] - w + rr, c[0] + w - rr);
    let y = c[1] - hgt - rr * 0.6;
    cel.ink_line([l, y], [r, y], rr);
    cel.paint_line([l, y], [r, y], rr, INSIDE);
    heap(cel, c, w, hgt, held, k);
    // the front: three boards with gaps between, painted the player's colour if it is theirs
    let paint = colour.map_or(WOOD, |n| PLAYERS[n as usize % MARKS]);
    let bh = hgt * 0.27;
    for b in 0..3 {
        let y = c[1] - bh * 0.5 - b as f32 * hgt * 0.365;
        let (a, z) = ([c[0] - w + bh * 0.5, y], [c[0] + w - bh * 0.5, y]);
        cel.ink_line(a, z, bh * 0.5);
        cel.paint_line(a, z, bh * 0.5, paint);
        // the grain, drawn with the pen
        cel.pen(
            [a[0] + w * 0.2, y - bh * 0.1],
            [z[0] - w * 0.5, y - bh * 0.1],
            0.35,
            mix(paint, INK, 0.35),
        );
    }
    // the corner posts, a nail head at each board
    for sx in [-1.0, 1.0] {
        let x = c[0] + sx * (w - bh * 0.2);
        cel.ink_line([x, c[1]], [x, c[1] - hgt], bh * 0.22);
        cel.paint_line([x, c[1]], [x, c[1] - hgt], bh * 0.22, WOOD_DARK);
        for b in 0..3 {
            let y = c[1] - bh * 0.5 - b as f32 * hgt * 0.365;
            cel.paint_disc([x, y], bh * 0.09, INK);
        }
    }
    if tally > 0 {
        chalk(cel, c, w, hgt, tally, k);
    }
}

/// The olives heaped in a crate, seen from a little above: rows of them over the front board's edge, as
/// many as it holds (an olive drawn for four of the tree's), mounded high when the tree was picked clean;
/// the black at the bottom (they came down first), the green on top.
fn heap(cel: &mut Cel, c: [f32; 2], w: f32, hgt: f32, held: [u16; 3], k: f32) {
    let total: u16 = held.iter().sum();
    let dots = (total as f32 / 4.0).round() as usize;
    if dots == 0 {
        return;
    }
    let per = total as f32 / dots as f32;
    let mut left = [held[2] as f32, held[1] as f32, held[0] as f32];
    let ripe = [Ripe::Black, Ripe::Turning, Ripe::Green];
    let step = 2.0 * w * 0.86 / 8.0;
    let rise = step * 0.56;
    let rim_rows = 4;
    let (mut row, mut col, mut kind) = (0usize, 0usize, 0usize);
    for i in 0..dots {
        while kind < 2 && left[kind] < per * 0.5 {
            kind += 1;
        }
        left[kind] -= per;
        // below the rim a row is eight across; above it the mound narrows
        let across = if row < rim_rows {
            8
        } else {
            8usize.saturating_sub(row - rim_rows + 1).max(1)
        };
        let x = c[0]
            + (col as f32 - (across as f32 - 1.0) * 0.5) * step
            + if row % 2 == 1 { step * 0.25 } else { 0.0 };
        let y = c[1] - hgt + rise * 0.2 - row as f32 * rise;
        let turn = (i as f32 * 2.3).sin();
        cel.olive([x, y], ripe[kind], 1.05 * k, turn);
        col += 1;
        if col >= across {
            col = 0;
            row += 1;
        }
    }
}

/// The kilos in chalk on the crate's boards: four strokes and one across for each five, three fives to
/// a board, the top board first.
fn chalk(cel: &mut Cel, c: [f32; 2], w: f32, hgt: f32, n: u16, k: f32) {
    let bh = hgt * 0.27;
    let gw = 2.0 * w * 0.84 / 3.0;
    let r = cel.v.s * 0.012 * k;
    for i in 0..n.min(30) as usize {
        let (g, j) = (i / 5, i % 5);
        let board = 2 - (g / 3).min(1);
        let y = c[1] - bh * 0.5 - board as f32 * hgt * 0.365;
        let x0 = c[0] - w * 0.84 + (g % 3) as f32 * gw + gw * 0.18;
        let dx = gw * 0.16;
        // each stroke as the hand made it, a little aslant
        let lean = ((i as f32 * 1.7).sin()) * bh * 0.06;
        let (a, b) = if j < 4 {
            let x = x0 + j as f32 * dx;
            ([x + lean, y - bh * 0.36], [x - lean, y + bh * 0.36])
        } else {
            (
                [x0 - dx * 0.4, y + bh * 0.25],
                [x0 + dx * 3.4, y - bh * 0.25],
            )
        };
        cel.p
            .line(a, b, r, 0.9, [CHALK[0], CHALK[1], CHALK[2], 1.0]);
    }
}

/// The olive sprig laid on the fullest crate's heap: a twig, its narrow leaves, three black olives.
fn sprig(cel: &mut Cel, c: [f32; 2], k: f32, full: f32) {
    let s = cel.v.s * k;
    let w = CRATE_HALF * s;
    let rows = (full * OLIVES as f32 / 4.0 / 7.0).min(11.0);
    let top = c[1] - 1.2 * w - rows * (2.0 * w * 0.86 / 8.0) * 0.56 - s * 0.02;
    let a = [c[0] - w * 0.75, top + s * 0.06];
    let b = [c[0] + w * 0.7, top - s * 0.08];
    cel.ink_line(a, b, s * 0.012);
    cel.paint_line(a, b, s * 0.012, [0.42, 0.33, 0.24]);
    for i in 0..7 {
        let u = 0.1 + i as f32 * 0.13;
        let p = [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let e = [p[0] + s * 0.11, p[1] + side * s * 0.07];
        cel.ink_line(p, e, s * 0.022);
        cel.paint_line(p, e, s * 0.022, if i % 2 == 0 { LEAF[2] } else { LEAF[1] });
    }
    for i in 0..3 {
        let u = 0.3 + i as f32 * 0.18;
        let p = [
            a[0] + (b[0] - a[0]) * u,
            a[1] + (b[1] - a[1]) * u + s * 0.04,
        ];
        cel.olive(p, Ripe::Black, 1.3 * k, 0.4);
    }
}

/// How full a crate is (1: a tree picked clean, heaped over the rim).
fn fullness(held: [u16; 3]) -> f32 {
    held.iter().sum::<u16>() as f32 / OLIVES as f32
}

/// The cart on the track below: its bed, its wheels (turned as far as it has rolled, m), the shafts off
/// to the mule beyond the right edge; on it the players' crates, the sprig on the fullest.
pub fn cart(cel: &mut Cel, h: &Harvest, rolled: f32) {
    let v = cel.v;
    let [bx, by] = bed(&v);
    let half = (MARKS as f32 * 0.5) * SLOT * v.s + v.s * 0.1;
    let thick = v.s * 0.07;
    // its shadow on the track
    let sy = by + (0.12 + 2.0 * WHEEL) * v.s;
    cel.paint_line([bx - half, sy], [bx + half, sy], v.s * 0.09, EARTH_SHADE);
    // the wheels under the bed, spoked, an iron tyre
    let turn = rolled / WHEEL;
    for wx in [-0.62, 0.62] {
        let c = [bx + wx * half, by + (0.12 + WHEEL) * v.s];
        let r = WHEEL * v.s;
        cel.ink_disc(c, r);
        cel.paint_disc(c, r, IRON);
        cel.paint_disc(c, r * 0.86, WOOD_DARK);
        cel.paint_disc(c, r * 0.74, mix(EARTH_SHADE, WOOD_DARK, 0.4));
        for k in 0..8 {
            let a = turn + k as f32 * std::f32::consts::TAU / 8.0;
            let e = [c[0] + a.cos() * r * 0.8, c[1] + a.sin() * r * 0.8];
            cel.ink_line(c, e, r * 0.045);
            cel.paint_line(c, e, r * 0.045, WOOD);
        }
        cel.ink_disc(c, r * 0.16);
        cel.paint_disc(c, r * 0.16, WOOD_DARK);
    }
    // the shafts, off to the right where the mule stands
    let sh = [bx + half, by + thick * 0.5];
    let far = [v.size[0] + v.s, by - v.s * 0.35];
    cel.ink_line(sh, far, thick * 0.4);
    cel.paint_line(sh, far, thick * 0.4, WOOD_DARK);
    // the bed: a heavy plank, its edge lit
    let (a, b) = ([bx - half, by + thick], [bx + half, by + thick]);
    cel.ink_line(a, b, thick);
    cel.paint_line(a, b, thick, WOOD_DARK);
    cel.paint_line(
        [a[0], by + thick * 0.45],
        [b[0], by + thick * 0.45],
        thick * 0.3,
        WOOD,
    );
    // the crates on it: when a fifth comes, the row moves up and the oldest goes off the back
    let k = h.carry();
    let sliding = matches!(h.phase, Phase::Carrying { .. }) && h.playing && h.marks.len() >= MARKS;
    let e = k * k * (3.0 - 2.0 * k);
    let shift = if sliding { e } else { 0.0 };
    let top = best(&h.marks).filter(|_| h.sprig_shown());
    let last = h.marks.len().saturating_sub(1);
    for (i, m) in h.marks.iter().enumerate() {
        let x = slot(&v, i as f32 - shift);
        let mut y = by;
        if sliding && i == 0 {
            // off the back and down
            y += e * e * v.s * 1.5;
        }
        let tally = match h.phase {
            Phase::Tally { .. } if i == last => h.chalked,
            _ => m.tally(),
        };
        crate_at(cel, [x, y], MARK_SIZE, m.held, Some(m.colour), tally);
        if top == Some(i) {
            sprig(cel, [x, y], MARK_SIZE, fullness(m.held));
        }
    }
}

/// The crate being filled at the net's end, or carried down to the cart.
pub fn working_crate(cel: &mut Cel, h: &Harvest, x0: f32) {
    let v = cel.v;
    let at_net = v.px(x0 + CRATE_X, 0.0, 0.62);
    if matches!(h.phase, Phase::Walking { .. }) {
        // the next tree's empty crate, waiting at the end of its net
        let c = v.px(x0 + crate::ROW + CRATE_X, 0.0, 0.62);
        crate_at(cel, c, 1.0, [0; 3], None, 0);
        return;
    }
    if matches!(h.phase, Phase::Tally { .. }) {
        return;
    }
    let k = h.carry();
    let e = k * k * (3.0 - 2.0 * k);
    let colour = h.playing.then_some((h.rounds % MARKS as u32) as u8);
    let to = if h.playing {
        let i = h.marks.len().min(MARKS - 1);
        [slot(&v, i as f32), bed(&v)[1]]
    } else {
        // the picker's crate goes off along the row to his own trailer
        [v.size[0] + v.s, at_net[1]]
    };
    let hop = (k * std::f32::consts::PI).sin() * v.s * 0.8;
    let c = [
        at_net[0] + (to[0] - at_net[0]) * e,
        at_net[1] + (to[1] - at_net[1]) * e - hop,
    ];
    let size = if h.playing {
        1.0 + (MARK_SIZE - 1.0) * e
    } else {
        1.0
    };
    // its colour painted on as it goes to the cart
    let colour = colour.filter(|_| k > 0.0);
    crate_at(cel, c, size, h.crate_held, colour, 0);
}

/// Points round an ellipse (px): `n` of them, from angle `a0` to `a1`.
fn arc(c: [f32; 2], r: [f32; 2], a0: f32, a1: f32, k: usize, n: usize) -> [f32; 2] {
    let a = a0 + (a1 - a0) * k as f32 / n as f32;
    [c[0] + a.cos() * r[0], c[1] + a.sin() * r[1]]
}

/// What the women of the crew bring to the grove and leave on the near earth (El Salto, SOURCES.md):
/// the basket (canasta) with the olives picked up from the ground, and the sieve (criba) that cleans them
/// of leaves, leaning on it; set down at each tree (`x0` m along the row).
pub fn props(cel: &mut Cel, x0: f32) {
    let v = cel.v;
    let dx = x0 * v.s;
    let y = v.ground + 4.35 * v.s;
    let s = v.s * 1.4;
    // the basket: wicker in bands, its rim, its arched handle
    let b = [v.size[0] * 0.2 + dx, y];
    let (bw, bh) = (0.42 * s, 0.36 * s);
    let band = bh / 4.0;
    for pass in 0..2 {
        for i in 0..4 {
            let yy = b[1] - band * (i as f32 + 0.5);
            let ww = bw * (0.82 + 0.06 * i as f32);
            let (a, z) = ([b[0] - ww + band * 0.5, yy], [b[0] + ww - band * 0.5, yy]);
            if pass == 0 {
                cel.ink_line(a, z, band * 0.55);
            } else {
                let straw = if i % 2 == 0 {
                    STRAW
                } else {
                    mix(STRAW, WOOD_DARK, 0.25)
                };
                cel.paint_line(a, z, band * 0.55, straw);
            }
        }
    }
    // the black olives picked up into it, over its rim
    let rim = b[1] - bh;
    for i in 0..9 {
        let x = b[0] + (i as f32 - 4.0) * bw * 0.2;
        let up = (1.0 - ((i as f32 - 4.0) / 4.5).powi(2)) * s * 0.06;
        cel.olive([x, rim - up], Ripe::Black, 1.5, (i as f32 * 1.9).sin());
    }
    let (a, z) = ([b[0] - bw * 1.02, rim], [b[0] + bw * 1.02, rim]);
    cel.ink_line(a, z, band * 0.35);
    cel.paint_line(a, z, band * 0.35, mix(STRAW, WOOD_DARK, 0.4));
    let hc = [b[0], rim];
    let n = 10;
    for k in 0..n {
        let p = arc(
            hc,
            [bw * 0.8, bh * 1.1],
            std::f32::consts::PI,
            std::f32::consts::TAU,
            k,
            n,
        );
        let q = arc(
            hc,
            [bw * 0.8, bh * 1.1],
            std::f32::consts::PI,
            std::f32::consts::TAU,
            k + 1,
            n,
        );
        cel.ink_line(p, q, s * 0.025);
        cel.paint_line(p, q, s * 0.025, STRAW);
    }
    // the sieve, a wooden hoop with its mesh, leaning on the earth beyond
    let c = [v.size[0] * 0.66 + dx, y - 0.3 * s];
    let r = [0.38 * s, 0.3 * s];
    let n = 18;
    for pass in 0..2 {
        for k in 0..n {
            let p = arc(c, r, 0.0, std::f32::consts::TAU, k, n);
            let q = arc(c, r, 0.0, std::f32::consts::TAU, k + 1, n);
            if pass == 0 {
                cel.ink_line(p, q, s * 0.04);
            } else {
                cel.paint_line(p, q, s * 0.04, WOOD);
            }
        }
    }
    for i in 1..7 {
        let u = i as f32 / 7.0 * 2.0 - 1.0;
        let h = (1.0 - u * u).sqrt();
        let x = c[0] + u * r[0] * 0.92;
        cel.pen(
            [x, c[1] - h * r[1] * 0.9],
            [x, c[1] + h * r[1] * 0.9],
            0.35,
            IRON,
        );
        let yy = c[1] + u * r[1] * 0.92;
        cel.pen(
            [c[0] - h * r[0] * 0.9, yy],
            [c[0] + h * r[0] * 0.9, yy],
            0.35,
            IRON,
        );
    }
}
