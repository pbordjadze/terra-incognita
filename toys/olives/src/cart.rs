//! The crates and the cart, on cels as the rest (`cels.rs`). The crate at the net's low end takes the
//! olives as they roll off it, heaped as high as they fill it; a player's full crate is carried down to the
//! mule cart waiting on the cart track, set on its bed in the player's colour, and its kilos chalked on its
//! boards a stroke each, in fives, as a tally is kept; the fullest crate on the cart gets an olive sprig
//! laid on its heap. When the crew walks on to the next tree, the cart rolls on with them: the next
//! player's turn. Four crates fill it; as a fifth comes the full cart goes off to the mill and an empty one
//! comes in for it.

use crate::cels::{mix, Cel, View, EARTH_SHADE, INK, LEAF};
use crate::harvest::{Harvest, Phase, Sprig, CRATE_HALF, CRATE_X, MARKS};
use crate::tree::{Ripe, OLIVES};

const WOOD: [f32; 3] = [0.72, 0.53, 0.31];
const WOOD_DARK: [f32; 3] = [0.46, 0.30, 0.17];
const INSIDE: [f32; 3] = [0.30, 0.19, 0.11];
const CHALK: [f32; 3] = [0.96, 0.94, 0.86];
const IRON: [f32; 3] = [0.25, 0.23, 0.22];
/// Each player's colour, painted on their crate: red, blue, green, yellow.
pub const PLAYERS: [[f32; 3]; MARKS] = [
    [0.78, 0.19, 0.13],
    [0.18, 0.33, 0.70],
    [0.20, 0.52, 0.26],
    [0.92, 0.72, 0.16],
];
/// The mule's length along the track (m), and the most a slot on the bed takes (m).
const MULE: f32 = 1.7;
/// How big the mule is drawn (its own metres to the track's).
const MULE_SIZE: f32 = 1.15;
const SLOT_MOST: f32 = 1.5;

/// Where the cart stands, low on the near earth: its bed's left end and top (px), a slot's width (px),
/// how big a player's crate is drawn there, its wheels' radius (px).
pub struct Lay {
    pub left: f32,
    pub top: f32,
    pub slot: f32,
    pub mark: f32,
    pub wheel: f32,
}

pub fn lay(v: &View) -> Lay {
    let wide = v.size[0] / v.s;
    let below = (v.size[1] - v.ground) / v.s;
    let bed = (wide - MULE - 0.25).min(MARKS as f32 * SLOT_MOST);
    let slot = bed / MARKS as f32;
    let left = ((wide - bed - MULE) * 0.5).max(0.05);
    Lay {
        left: left * v.s,
        top: v.ground + (below * 0.52).clamp(2.4, 4.0) * v.s,
        slot: slot * v.s,
        mark: (slot * 0.97 / (2.0 * CRATE_HALF)).min(1.75),
        wheel: 0.5 * v.s,
    }
}

/// Slot `i`'s middle on the bed (px across), `i` may run past the ends as crates slide.
fn slot(l: &Lay, i: f32) -> f32 {
    l.left + (i + 0.5) * l.slot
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
        chalk(cel, c, w, hgt, tally);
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
    let rise = step * 0.72;
    let rim_rows = 3;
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
        cel.olive([x, y], ripe[kind], 1.3 * k, turn);
        col += 1;
        if col >= across {
            col = 0;
            row += 1;
        }
    }
}

/// The kilos in chalk on the crate's front, big enough to count from arm's length: four upright strokes
/// and one across for each five, three fives to a row, one row tall across the boards (two rows, the top
/// first, past fifteen).
fn chalk(cel: &mut Cel, c: [f32; 2], w: f32, hgt: f32, n: u16) {
    let n = n.min(30) as usize;
    let rows = if n > 15 { 2 } else { 1 };
    let gw = 2.0 * w * 0.9 / 3.0;
    let dx = gw * 0.2;
    let r = gw * 0.045;
    let half = if rows == 1 { hgt * 0.36 } else { hgt * 0.19 };
    let chalk = [CHALK[0], CHALK[1], CHALK[2], 0.95];
    for i in 0..n {
        let (g, j) = (i / 5, i % 5);
        let mid = match (rows, g / 3) {
            (1, _) => c[1] - hgt * 0.5,
            (_, 0) => c[1] - hgt * 0.73,
            _ => c[1] - hgt * 0.27,
        };
        let x0 = c[0] - w * 0.9 + (g % 3) as f32 * gw + gw * 0.17;
        // each stroke as the hand made it, a little aslant and a little longer or shorter
        let lean = (0.07 + 0.03 * (i as f32 * 1.7).sin()) * half;
        let long = 1.0 + 0.06 * (i as f32 * 2.9).sin();
        let (a, b) = if j < 4 {
            let x = x0 + j as f32 * dx;
            ([x + lean, mid - half * long], [x - lean, mid + half * long])
        } else {
            (
                [x0 - dx * 0.6, mid + half * 0.55],
                [x0 + dx * 3.6, mid - half * 0.55],
            )
        };
        cel.p.line(a, b, r, 0.9, chalk);
    }
}

/// The top of a crate's heap (px), `full` 0..1 of a tree.
fn heap_top(cel: &Cel, c: [f32; 2], k: f32, full: f32) -> [f32; 2] {
    let s = cel.v.s * k;
    let w = CRATE_HALF * s;
    let rows = (full * OLIVES as f32 / 4.0 / 6.5).min(12.0);
    [
        c[0],
        c[1] - 1.2 * w - rows * (2.0 * w * 0.86 / 8.0) * 0.72 - s * 0.02,
    ]
}

/// The olive sprig on a heap's top `c` (px): a twig, its narrow leaves, three black olives; `turn` its
/// tilt (radians) as it flies.
fn sprig(cel: &mut Cel, c: [f32; 2], k: f32, turn: f32) {
    let s = cel.v.s * k;
    let w = CRATE_HALF * s;
    let (co, si) = (turn.cos(), turn.sin());
    let rot = |dx: f32, dy: f32| [c[0] + dx * co - dy * si, c[1] + dx * si + dy * co];
    let a = rot(-w * 0.75, s * 0.06);
    let b = rot(w * 0.7, -s * 0.08);
    cel.ink_line(a, b, s * 0.012);
    cel.paint_line(a, b, s * 0.012, [0.42, 0.33, 0.24]);
    for i in 0..7 {
        let u = 0.1 + i as f32 * 0.13;
        let p = [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let d = [s * 0.11, side * s * 0.07];
        let e = [p[0] + d[0] * co - d[1] * si, p[1] + d[0] * si + d[1] * co];
        cel.ink_line(p, e, s * 0.022);
        cel.paint_line(p, e, s * 0.022, if i % 2 == 0 { LEAF[2] } else { LEAF[1] });
    }
    for i in 0..3 {
        let u = 0.3 + i as f32 * 0.18;
        let p = [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
        let p = [p[0] - si * s * 0.04, p[1] + co * s * 0.04];
        cel.olive(p, Ripe::Black, 1.3 * k, 0.4 + turn);
    }
}

/// How full a crate is (1: a tree picked clean, heaped over the rim).
fn fullness(held: [u16; 3]) -> f32 {
    held.iter().sum::<u16>() as f32 / OLIVES as f32
}

/// The cart low on the near earth, `dx` (px) along from where it stands: its bed, its two wheels (turned
/// as far as it has rolled, m), the shafts to the mule, walking 0..1.
fn rig(cel: &mut Cel, l: &Lay, rolled: f32, dx: f32, walking: f32) {
    let v = cel.v;
    let by = l.top;
    let (x0, x1) = (
        l.left - 0.08 * v.s + dx,
        l.left + MARKS as f32 * l.slot + 0.08 * v.s + dx,
    );
    let thick = v.s * 0.08;
    let ground = by + thick + 0.1 * v.s + 2.0 * l.wheel;
    // the shadow under the cart and the mule
    cel.paint_line(
        [x0, ground],
        [x1 + MULE * v.s, ground],
        v.s * 0.08,
        EARTH_SHADE,
    );
    let ms = v.s * MULE_SIZE;
    let mule = [x1 + 0.6 * v.s, ground];
    cel.mule(mule, ms, rolled / MULE_SIZE, walking.sqrt());
    // the shafts, from the bed to the mule's collar
    let collar = [mule[0] + 0.42 * ms, ground - 0.86 * ms];
    let sh = [x1 - 0.1 * v.s, by + thick * 0.5];
    cel.ink_line(sh, collar, thick * 0.35);
    cel.paint_line(sh, collar, thick * 0.35, WOOD_DARK);
    // the wheels under the bed, spoked, an iron tyre
    let turn = rolled * v.s / l.wheel;
    for wx in [0.22, 0.78] {
        let c = [x0 + (x1 - x0) * wx, by + thick + 0.1 * v.s + l.wheel];
        let r = l.wheel;
        cel.ink_disc(c, r);
        cel.paint_disc(c, r, IRON);
        cel.paint_disc(c, r * 0.87, WOOD_DARK);
        cel.paint_disc(c, r * 0.76, mix(EARTH_SHADE, WOOD_DARK, 0.4));
        for k in 0..10 {
            let a = turn + k as f32 * std::f32::consts::TAU / 10.0;
            let e = [c[0] + a.cos() * r * 0.82, c[1] + a.sin() * r * 0.82];
            cel.ink_line(c, e, r * 0.04);
            cel.paint_line(c, e, r * 0.04, WOOD);
        }
        cel.ink_disc(c, r * 0.17);
        cel.paint_disc(c, r * 0.17, WOOD_DARK);
    }
    // the bed: a heavy plank, its edge lit
    let (a, b) = ([x0, by + thick], [x1, by + thick]);
    cel.ink_line(a, b, thick);
    cel.paint_line(a, b, thick, WOOD_DARK);
    cel.paint_line(
        [a[0], by + thick * 0.45],
        [b[0], by + thick * 0.45],
        thick * 0.3,
        WOOD,
    );
}

/// How far (px) the full cart has gone off to the right and the empty one has still to come in from the
/// left, `u` 0..1 of the cart's leaving: the one pulls away slowly then faster, the other slows to a stop.
fn leave_offsets(v: &View, u: f32) -> (f32, f32) {
    let far = v.size[0] * 1.15;
    let out = (u / 0.6).clamp(0.0, 1.0);
    let inn = ((u - 0.4) / 0.6).clamp(0.0, 1.0);
    let inn = 1.0 - (1.0 - inn) * (1.0 - inn);
    (out * out * far, -(1.0 - inn) * far)
}

/// The cart low on the near earth with the players' crates on it, the sprig on the fullest (flying to a
/// new fullest); when it is full and a fifth crate comes, off it goes to the mill and an empty one comes.
pub fn cart(cel: &mut Cel, h: &Harvest, rolled: f32) {
    let v = cel.v;
    let l = lay(&v);
    let walking = (h.walk() * std::f32::consts::PI).sin().clamp(0.0, 1.0);
    let dx = match h.leaving() {
        Some(u) => {
            let (out, inn) = leave_offsets(&v, u);
            let pulling = if u < 0.97 { 1.0 } else { 0.0 };
            rig(cel, &l, rolled + inn / v.s, inn, pulling);
            rig(cel, &l, rolled + out / v.s, out, pulling);
            out
        }
        None => {
            rig(cel, &l, rolled, 0.0, walking);
            0.0
        }
    };
    let by = l.top;
    let last = h.marks.len().saturating_sub(1);
    let mut tops = [[0.0f32; 2]; MARKS];
    for (i, m) in h.marks.iter().enumerate().take(MARKS) {
        let x = slot(&l, i as f32) + dx;
        let tally = match h.phase {
            Phase::Tally { .. } if i == last => h.chalked,
            _ => m.tally(),
        };
        crate_at(cel, [x, by], l.mark, m.held, Some(m.colour), tally);
        tops[i] = heap_top(cel, [x, by], l.mark, fullness(m.held));
    }
    match h.sprig() {
        Some(Sprig::On(i)) if i < MARKS => sprig(cel, tops[i], l.mark, 0.0),
        Some(Sprig::Flying { from, to, k }) if to < MARKS => {
            // lifted off the crate it lay on (or dropped in from above), over, and down onto the new
            // fullest with a little bounce
            let a = from
                .filter(|&f| f < MARKS)
                .map_or([tops[to][0], -v.s], |f| tops[f]);
            let b = tops[to];
            let u = k * k * (3.0 - 2.0 * k);
            let hop = if from.is_some() {
                (k * std::f32::consts::PI).sin() * v.s * 1.6
            } else {
                0.0
            };
            let bounce = if k > 0.8 {
                ((k - 0.8) / 0.2 * std::f32::consts::PI).sin() * v.s * 0.1
            } else {
                0.0
            };
            let c = [
                a[0] + (b[0] - a[0]) * u,
                a[1] + (b[1] - a[1]) * u - hop - bounce,
            ];
            sprig(cel, c, l.mark, (1.0 - k) * (k * 14.0).sin() * 0.6);
        }
        _ => {}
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
        let l = lay(&v);
        // onto the empty cart's first place if the full one has gone
        let i = if h.leaving().is_some() {
            0
        } else {
            h.marks.len().min(MARKS - 1)
        };
        [slot(&l, i as f32), l.top]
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
        1.0 + (lay(&v).mark - 1.0) * e
    } else {
        1.0
    };
    // its colour painted on as it goes to the cart
    let colour = colour.filter(|_| k > 0.0);
    crate_at(cel, c, size, h.crate_held, colour, 0);
}
