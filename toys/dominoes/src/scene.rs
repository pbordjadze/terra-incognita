//! What is drawn: the table painted once as the background, and on the cels the tiles, the four players
//! seen from above leaning in at the table's edges, their chalk marks. All in points, through a `Brush`.
//! The palette is a sunny Havana afternoon in flat colours: ochre wood, the ivory tiles, the players'
//! shirts and hats.

use crate::cel::Brush;
use crate::layout::Place;
use toy_kit::seats::Seat;

pub type Rgba = [f32; 4];

pub const fn rgb(r: u8, g: u8, b: u8) -> Rgba {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0]
}

pub fn alpha(c: Rgba, a: f32) -> Rgba {
    [c[0], c[1], c[2], c[3] * a]
}

pub fn mix(a: Rgba, b: Rgba, k: f32) -> Rgba {
    let k = k.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
        a[3] + (b[3] - a[3]) * k,
    ]
}

pub const INK: Rgba = rgb(30, 19, 16);
pub const IVORY: Rgba = rgb(246, 236, 211);
pub const BACK: Rgba = rgb(226, 206, 166);
pub const PIP: Rgba = rgb(28, 22, 20);
pub const CHALK: Rgba = rgb(247, 242, 226);
pub const WOOD: Rgba = rgb(196, 132, 70);
pub const WOOD_DARK: Rgba = rgb(160, 98, 48);
pub const GRAIN: Rgba = rgb(128, 76, 38);
pub const RIM: Rgba = rgb(104, 58, 30);
pub const SHADE: Rgba = [0.16, 0.08, 0.10, 0.30];
pub const WARM: Rgba = rgb(255, 214, 120);

fn add(a: [f64; 2], b: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + b[0] * k, a[1] + b[1] * k]
}

/// Where the pips of `n` sit in a half (units of the half's size, along and across its axis).
fn pips(n: u8) -> &'static [(f64, f64)] {
    const C: (f64, f64) = (0.0, 0.0);
    match n {
        0 => &[],
        1 => &[C],
        2 => &[(-1.0, -1.0), (1.0, 1.0)],
        3 => &[(-1.0, -1.0), C, (1.0, 1.0)],
        4 => &[(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)],
        5 => &[(-1.0, -1.0), (-1.0, 1.0), C, (1.0, -1.0), (1.0, 1.0)],
        6 => &[
            (-1.0, -1.0),
            (0.0, -1.0),
            (1.0, -1.0),
            (-1.0, 1.0),
            (0.0, 1.0),
            (1.0, 1.0),
        ],
        7 => &[
            (-1.0, -1.0),
            (0.0, -1.0),
            (1.0, -1.0),
            C,
            (-1.0, 1.0),
            (0.0, 1.0),
            (1.0, 1.0),
        ],
        8 => &[
            (-1.0, -1.0),
            (0.0, -1.0),
            (1.0, -1.0),
            (-1.0, 0.0),
            (1.0, 0.0),
            (-1.0, 1.0),
            (0.0, 1.0),
            (1.0, 1.0),
        ],
        _ => &[
            (-1.0, -1.0),
            (0.0, -1.0),
            (1.0, -1.0),
            (-1.0, 0.0),
            C,
            (1.0, 0.0),
            (-1.0, 1.0),
            (0.0, 1.0),
            (1.0, 1.0),
        ],
    }
}

/// A tile's painted shadow on the table under it, `lift` points up.
pub fn shadow(b: &mut Brush, p: &Place, lift: f64) {
    let off = [0.12 * p.w + lift * 0.5, 0.16 * p.w + lift * 0.7];
    b.soft(
        add(p.c, off, 1.0),
        [p.w, p.w * 0.5],
        p.axis,
        p.w * 0.14,
        p.w * 0.12 + lift * 0.6,
        SHADE,
    );
}

/// A tile face up: ivory, its line across the middle and its pips; `tint` warms it (a tile that goes).
pub fn face(b: &mut Brush, p: &Place, first: u8, second: u8, tint: f32) {
    let fill = mix(IVORY, rgb(255, 226, 150), tint);
    b.rbox(p.c, [p.w, p.w * 0.5], p.axis, p.w * 0.14, fill, true);
    let n = [-p.axis[1], p.axis[0]];
    // the bar across the middle
    let half_bar = p.w * 0.36;
    b.stroke(
        add(p.c, n, -half_bar),
        add(p.c, n, half_bar),
        p.w * 0.022,
        INK,
        false,
    );
    let r = p.w * 0.072;
    let sp = p.w * 0.27;
    for (k, v) in [(-1.0, first), (1.0, second)] {
        let mid = add(p.c, p.axis, k * p.w * 0.5);
        for &(a, c) in pips(v) {
            let q = add(add(mid, p.axis, a * sp), n, c * sp);
            b.disc(q, r, PIP, false);
        }
    }
}

/// A tile face down, flat on the table.
pub fn back(b: &mut Brush, p: &Place) {
    b.rbox(p.c, [p.w, p.w * 0.5], p.axis, p.w * 0.14, BACK, true);
    b.rbox(
        p.c,
        [p.w * 0.72, p.w * 0.26],
        p.axis,
        p.w * 0.1,
        mix(BACK, WOOD_DARK, 0.18),
        false,
    );
}

/// A tile standing on its end facing its player: from above, only its top edge shows.
pub fn standing(b: &mut Brush, c: [f64; 2], across: [f64; 2], w: f64) {
    b.soft(
        add(c, [0.25 * w, 0.35 * w], 1.0),
        [w * 0.5, w * 0.24],
        across,
        w * 0.1,
        w * 0.15,
        SHADE,
    );
    b.rbox(c, [w * 0.5, w * 0.2], across, w * 0.08, IVORY, true);
}

/// The look of one of the toy's players.
#[derive(Clone, Copy)]
pub struct Look {
    pub skin: Rgba,
    pub shirt: Rgba,
    pub hat: Option<(Rgba, Rgba)>,
    pub hair: Rgba,
    pub flower: bool,
}

pub const LOOKS: [Look; 4] = [
    // a young man in a striped shirt, bare-headed
    Look {
        skin: rgb(124, 78, 52),
        shirt: rgb(214, 86, 60),
        hat: None,
        hair: rgb(34, 24, 20),
        flower: false,
    },
    // an old man in a white guayabera and a straw hat
    Look {
        skin: rgb(198, 142, 102),
        shirt: rgb(240, 236, 222),
        hat: Some((rgb(228, 198, 128), rgb(56, 40, 32))),
        hair: rgb(220, 220, 214),
        flower: false,
    },
    // a woman in yellow, a red flower in her hair
    Look {
        skin: rgb(92, 58, 40),
        shirt: rgb(236, 190, 52),
        hat: None,
        hair: rgb(26, 20, 18),
        flower: true,
    },
    // a man in a grey felt hat and a blue shirt
    Look {
        skin: rgb(170, 116, 80),
        shirt: rgb(70, 112, 170),
        hat: Some((rgb(120, 118, 114), rgb(40, 34, 30))),
        hair: rgb(40, 30, 24),
        flower: false,
    },
];

/// How a player is moving now.
#[derive(Clone, Copy, Default)]
pub struct Pose {
    /// leaning in (0 to 1): its turn
    pub lean: f64,
    /// a hand reaching to a point on the screen (0: at rest, 1: there), which hand (-1 left, 1 right)
    pub reach: Option<([f64; 2], f64, f64)>,
    /// both hands mixing the tiles in the middle (the hands' positions)
    pub mix: Option<[[f64; 2]; 2]>,
    /// a knuckle's knock (0 to 1 through it)
    pub knock: Option<f64>,
    /// arms up: won (0 to 1)
    pub cheer: f64,
    /// how far along its edge the row of tiles reaches either side of the middle (points)
    pub row: f64,
    /// how far in from the screen's edge the player sits (points)
    pub base: f64,
}

/// One of the toy's players, leaning in at its seat's edge, `u` points a unit (its tile's short side).
pub fn player(b: &mut Brush, seat: &Seat, look: &Look, pose: &Pose, u: f64, t: f64) {
    let across = seat.size()[0];
    let up = seat.edge.up();
    let along = [-up[1], up[0]];
    let base = pose.base;
    let side = |x: f64, y: f64| seat.to_screen([across * 0.5 + x, y + base]);
    let lean = pose.lean * 0.35 * u;
    let breath = (t * 1.3 + across).sin() * 0.04 * u;
    let shoulders = side(0.0, -0.1 * u + lean * 0.6);
    // the arms first, under the body: from each shoulder to its hand, resting by the tiles
    let rest_y = 2.0 * u;
    for k in [-1.0, 1.0] {
        let sh = side(k * 2.1 * u, 0.2 * u + lean * 0.5);
        let mut hand = side(k * (pose.row + 0.45 * u).max(2.4 * u), rest_y + lean * 0.4);
        if let Some(m) = pose.mix {
            hand = m[if k < 0.0 { 0 } else { 1 }];
        }
        if let Some((to, amount, which)) = pose.reach {
            if (which < 0.0) == (k < 0.0) {
                hand = [
                    hand[0] + (to[0] - hand[0]) * amount,
                    hand[1] + (to[1] - hand[1]) * amount,
                ];
            }
        }
        if let Some(kn) = pose.knock {
            if k > 0.0 {
                let lift = (kn * std::f64::consts::TAU * 2.0).sin().abs() * 0.5 * u;
                hand = side(pose.row * 0.3, rest_y + 0.9 * u - lift);
            }
        }
        if pose.cheer > 0.0 {
            let c = pose.cheer;
            let air = side(k * 2.6 * u, -0.6 * u);
            hand = [
                hand[0] + (air[0] - hand[0]) * c,
                hand[1] + (air[1] - hand[1]) * c,
            ];
        }
        // an arm is only so long: past it, the tile is pushed on and slides alone
        let (dx, dy) = (hand[0] - sh[0], hand[1] - sh[1]);
        let long = dx.hypot(dy);
        if long > 5.0 * u {
            let k = 5.0 * u / long;
            hand = [sh[0] + dx * k, sh[1] + dy * k];
        }
        // elbow: a little out from the straight line, so the arm reads as an arm
        let mid = [(sh[0] + hand[0]) * 0.5, (sh[1] + hand[1]) * 0.5];
        let elbow = add(mid, up, 0.55 * u);
        b.stroke(sh, elbow, 0.42 * u, look.shirt, true);
        b.stroke(elbow, hand, 0.34 * u, look.skin, true);
        b.disc(hand, 0.42 * u, look.skin, true);
    }
    b.rbox(
        shoulders,
        [2.5 * u, 1.05 * u + breath],
        along,
        0.9 * u,
        look.shirt,
        true,
    );
    if look.shirt[0] > 0.8 && look.shirt[1] < 0.4 {
        // the stripes
        for k in [-1.2, -0.4, 0.4, 1.2] {
            let a = side(k * u, -1.15 * u + lean * 0.6);
            let c = side(k * u, 0.95 * u + lean * 0.6);
            b.stroke(a, c, 0.1 * u, rgb(246, 226, 200), false);
        }
    }
    let head = side(0.0, 0.45 * u + lean);
    head_of(b, look, head, up, along, u);
}

/// A chalk mark: a short stroke at `c`, turned by `angle`, `len` points long, `k` of it drawn (0 to 1).
pub fn chalk(b: &mut Brush, c: [f64; 2], angle: f64, len: f64, k: f64, slant: f64) {
    if k <= 0.0 {
        return;
    }
    // upright for its player: along the player's "up"
    let up = [angle.sin(), -angle.cos()];
    let across = [-up[1], up[0]];
    let a = add(add(c, up, -len * 0.5), across, -slant * len * 0.5);
    let full = add(add(c, up, len * 0.5), across, slant * len * 0.5);
    let e = [a[0] + (full[0] - a[0]) * k, a[1] + (full[1] - a[1]) * k];
    b.stroke(a, e, len * 0.07, alpha(CHALK, 0.92), false);
}

/// The table, painted once: planks of ochre wood with their grain, the rim at the screen's edge, and the
/// shade of the tree over the table.
pub fn table(b: &mut Brush, size: [f64; 2], hw: f64) {
    let [w, h] = size;
    b.rbox([w * 0.5, h * 0.5], [w, h], [1.0, 0.0], 0.0, RIM, false);
    let rim = hw * 0.22;
    b.rbox(
        [w * 0.5, h * 0.5],
        [w * 0.5 - rim, h * 0.5 - rim],
        [1.0, 0.0],
        hw * 0.3,
        WOOD,
        false,
    );
    // planks along the long side
    let long_x = w >= h;
    let (across, along) = if long_x { (h, w) } else { (w, h) };
    let n = ((across / (hw * 2.6)).round() as usize).max(3);
    let pw = (across - 2.0 * rim) / n as f64;
    let mut r = crate::game::Rng(0x7AB1E);
    for i in 0..n {
        let x0 = rim + pw * i as f64;
        let tone = mix(WOOD, WOOD_DARK, (r.unit() * 0.45) as f32);
        let c = if long_x {
            [w * 0.5, x0 + pw * 0.5]
        } else {
            [x0 + pw * 0.5, h * 0.5]
        };
        let half = if long_x {
            [along * 0.5 - rim, pw * 0.5 - 0.6]
        } else {
            [pw * 0.5 - 0.6, along * 0.5 - rim]
        };
        b.rbox(c, half, [1.0, 0.0], 1.0, tone, false);
        // the grain: long faint strokes, and a knot or two
        for _ in 0..7 {
            let off = (r.unit() - 0.5) * pw * 0.8;
            let s = r.unit() * along * 0.7;
            let len = along * (0.15 + r.unit() * 0.4);
            let (a, e) = if long_x {
                (
                    [s, c[1] + off],
                    [s + len, c[1] + off + (r.unit() - 0.5) * 3.0],
                )
            } else {
                (
                    [c[0] + off, s],
                    [c[0] + off + (r.unit() - 0.5) * 3.0, s + len],
                )
            };
            b.stroke(a, e, 0.45 + r.unit() * 0.5, alpha(GRAIN, 0.35), false);
        }
        if r.unit() < 0.5 {
            let k = if long_x {
                [r.unit() * along, c[1] + (r.unit() - 0.5) * pw * 0.5]
            } else {
                [c[0] + (r.unit() - 0.5) * pw * 0.5, r.unit() * along]
            };
            b.rbox(
                k,
                [hw * 0.32, hw * 0.16],
                if long_x { [1.0, 0.0] } else { [0.0, 1.0] },
                hw * 0.16,
                alpha(GRAIN, 0.5),
                false,
            );
            b.rbox(
                k,
                [hw * 0.18, hw * 0.07],
                if long_x { [1.0, 0.0] } else { [0.0, 1.0] },
                hw * 0.07,
                alpha(RIM, 0.6),
                false,
            );
        }
    }
    // the tree's shade: big soft dapples
    for _ in 0..9 {
        let c = [r.unit() * w, r.unit() * h];
        let s = hw * (1.5 + r.unit() * 3.0);
        b.soft(
            c,
            [s, s * 0.7],
            [r.unit() - 0.5, r.unit() - 0.5],
            s * 0.7,
            s * 0.5,
            [0.20, 0.10, 0.12, 0.16],
        );
    }
}

/// A player's head from above: a hat's brim and crown, or hair (a bun and a flower, or a parting).
fn head_of(b: &mut Brush, look: &Look, head: [f64; 2], up: [f64; 2], along: [f64; 2], u: f64) {
    match look.hat {
        Some((straw, band)) => {
            b.disc(head, 1.45 * u, straw, true);
            b.disc(head, 0.95 * u, band, false);
            b.disc(head, 0.82 * u, mix(straw, rgb(255, 255, 255), 0.12), true);
            // the crown's crease
            b.stroke(
                add(head, along, -0.45 * u),
                add(head, along, 0.45 * u),
                0.06 * u,
                mix(straw, INK, 0.35),
                false,
            );
        }
        None => {
            b.disc(head, 0.98 * u, look.hair, true);
            if look.flower {
                let bun = add(head, up, -0.55 * u);
                b.disc(bun, 0.55 * u, look.hair, true);
                let f = add(add(head, along, 0.75 * u), up, 0.15 * u);
                for k in 0..5 {
                    let a = k as f64 * std::f64::consts::TAU / 5.0 + 0.3;
                    b.disc(
                        add(f, [a.cos(), a.sin()], 0.26 * u),
                        0.22 * u,
                        rgb(220, 40, 46),
                        true,
                    );
                }
                b.disc(f, 0.14 * u, rgb(250, 210, 70), false);
            } else {
                // a parting's highlight
                b.stroke(
                    add(head, along, -0.3 * u),
                    add(add(head, along, 0.2 * u), up, 0.4 * u),
                    0.08 * u,
                    mix(look.hair, rgb(255, 255, 255), 0.25),
                    false,
                );
            }
        }
    }
}
