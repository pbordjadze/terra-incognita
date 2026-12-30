//! The women's sheet, the second exposure: each woman seen from above as she stands waist deep, her
//! head with its crown of flowers, the leaves at her shoulders, her arms reaching to the water in front of
//! her, the hands rising and coming down on her strokes. Drawn on paper that is then painted black all
//! round the figures, as the Hubleys blacked out their characters' sheets, so that photographed over the
//! water they print as light over it, half there.

use crate::crayon::{Crayon, Rgb};
use crate::pool::{Pool, REACH};
use crate::song::Kind;
use crate::surface::HER;

/// How large the women are drawn against their own measures.
const S: f64 = 1.5;

const SKIN: Rgb = [0.5, 0.31, 0.2];
const SKIN_LIT: Rgb = [0.66, 0.43, 0.28];
const LINE: Rgb = [0.18, 0.09, 0.05];
const HAIR: Rgb = [0.16, 0.1, 0.07];
const LEAF: Rgb = [0.3, 0.62, 0.22];
const WHITE_FLOWER: Rgb = [0.98, 0.96, 0.9];
const HEART: Rgb = [1.0, 0.86, 0.25];

/// Each woman her own way of standing (her head turned this far across, points; one shoulder forward this
/// far) and her own crown, so the four are four people, not one drawn four times.
const HEAD: [f64; 4] = [0.0, 4.5, -4.0, 2.5];
const TILT: [f64; 4] = [0.0, 3.4, -3.6, 2.4];
/// Her size against the others (a tall woman, a girl), how far one hand leads the other (points, her own
/// right forward), and how wide her elbows go.
const SIZE: [f64; 4] = [1.0, 1.12, 0.86, 1.04];
const LEAD: [f64; 4] = [1.5, -4.0, 3.5, -2.5];
const ELBOW: [f64; 4] = [6.5, 8.8, 4.6, 7.4];

/// A woman's own frame: across her shoulders, and toward the middle.
struct Frame {
    k: f64,
    at: [f64; 2],
    up: [f64; 2],
    side: [f64; 2],
}

impl Frame {
    /// A point of her drawing, `x` across and `y` forward in her own points (drawn half again as large).
    fn p(&self, x: f64, y: f64) -> [f64; 2] {
        let (x, y) = (x * S * self.k, y * S * self.k);
        [
            self.at[0] + self.side[0] * x + self.up[0] * y,
            self.at[1] + self.side[1] * x + self.up[1] * y,
        ]
    }
}

fn frame(pool: &Pool, s: usize) -> (Frame, f64) {
    let (at, up) = pool.woman(s);
    let deep = pool.seat(s).size()[1];
    let reach = REACH.min(deep * 0.35);
    (
        Frame {
            k: SIZE[s % 4],
            at,
            up,
            side: [-up[1], up[0]],
        },
        reach,
    )
}

/// Where her two hands are (screen points) at lift `z` and throw `throw`, and how big they look.
pub fn hands(pool: &Pool, s: usize, z: f64, throw: f64) -> ([[f64; 2]; 2], f64) {
    let (f, reach) = frame(pool, s);
    let zz = z.max(0.0);
    let y = (reach - 20.0 * zz + 14.0 * throw) / (S * f.k);
    let x = 6.0 + 4.0 * zz + 6.0 * throw;
    let lead = LEAD[s % 4] * (1.0 - 0.5 * zz);
    ([f.p(-x, y - lead), f.p(x, y + lead)], 1.0 + 0.4 * zz)
}

/// A flower of the crown: five petals round a heart.
fn flower(c: &mut Crayon, f: &Frame, at: (f64, f64), r: f64, col: Rgb, turn: f64) {
    let mid = f.p(at.0, at.1);
    for k in 0..5 {
        let a = turn + k as f64 / 5.0 * std::f64::consts::TAU;
        let tip = f.p(at.0 + r * a.cos(), at.1 + r * a.sin());
        c.line(mid, tip, 1.5 * S, col, 1.0);
    }
    c.line(mid, mid, 1.2 * S, HEART, 1.0);
}

/// Her hand on the water or above it: the palm, and the fingers forward (curled short for a cup).
fn hand(c: &mut Crayon, f: &Frame, at: [f64; 2], wrist: [f64; 2], r: f64, kind: Kind) {
    c.paper(at, r, SKIN_LIT);
    let d = [at[0] - wrist[0], at[1] - wrist[1]];
    let len = d[0].hypot(d[1]).max(1e-6);
    let d = [d[0] / len, d[1] / len];
    let n = [-d[1], d[0]];
    let reach = if kind == Kind::Cup { 0.9 } else { 1.6 };
    for k in 0..4 {
        let o = (k as f64 - 1.5) * r * 0.42;
        let base = [
            at[0] + n[0] * o + d[0] * r * 0.5,
            at[1] + n[1] * o + d[1] * r * 0.5,
        ];
        let tip = [base[0] + d[0] * r * reach, base[1] + d[1] * r * reach];
        c.paper_line(base, tip, r * 0.2, SKIN_LIT);
        c.line(base, tip, 0.7, LINE, 0.5);
    }
    c.ring(at, r, 1.0, LINE, 0.7, 0.25);
    let _ = f;
}

/// One woman, her hands at lift `z` (throw for a scoop).
pub fn woman(c: &mut Crayon, pool: &Pool, s: usize, z: f64, throw: f64, kind: Kind) {
    let (f, _) = frame(pool, s);
    let (h, scale) = hands(pool, s, z, throw);
    let s4 = s % 4;
    let (hx, tilt) = (HEAD[s4], TILT[s4]);
    let her = HER[s4];
    // the paper of her: her shoulders and the top of her chest, seen from above, one shoulder a little
    // forward
    c.paper_line(f.p(-13.0, -tilt), f.p(13.0, tilt), 7.0 * S, SKIN);
    c.paper(f.p(hx * 0.4, 4.5), 9.0 * S, SKIN);
    for (i, side) in [-1.0f64, 1.0].iter().enumerate() {
        c.paper(f.p(13.5 * side, 0.5 + tilt * side), 6.0 * S, SKIN);
        let sh = f.p(14.0 * side, 1.5 + tilt * side);
        let wrist = h[i];
        let mid = [(sh[0] + wrist[0]) * 0.5, (sh[1] + wrist[1]) * 0.5];
        // the elbow out to the side
        let out = ELBOW[s4]
            * S
            * (1.0 - 0.3 * z.max(0.0))
            * (1.0 + 0.15 * side * (s4 as f64 - 1.5).signum());
        let el = [
            mid[0] + f.side[0] * out * side,
            mid[1] + f.side[1] * out * side,
        ];
        c.paper_line(sh, el, 3.4 * S, SKIN);
        if z > -0.2 {
            c.paper_line(el, wrist, 2.9 * S * scale.min(1.2), SKIN);
            let r = match kind {
                Kind::Cup => 3.4,
                Kind::Plunge => 3.8,
                _ => 4.0,
            } * scale
                * S;
            hand(c, &f, wrist, el, r, kind);
        } else {
            // driven under: the forearm goes into the water
            let into = [(el[0] + wrist[0]) * 0.5, (el[1] + wrist[1]) * 0.5];
            c.paper_line(el, into, 2.9 * S, SKIN);
        }
        c.line(sh, el, 1.0, LINE, 0.7);
        c.line(el, wrist, 1.0, LINE, 0.5);
    }
    // the light across her shoulders, and the crayon's line round her
    c.line(
        f.p(-15.0, -1.5 - tilt),
        f.p(15.0, -1.5 + tilt),
        1.8 * S,
        SKIN_LIT,
        0.7,
    );
    c.line(
        f.p(-17.0, -2.0 - tilt),
        f.p(17.0, -2.0 + tilt),
        1.1,
        LINE,
        0.8,
    );
    // the leaves round her neck and shoulders, her own garland: long or short, full or sparse
    let (leaves, long) = [(11, 18.0), (9, 15.0), (13, 17.0), (8, 20.0)][s4];
    for k in 0..leaves {
        let a = std::f64::consts::PI * (k as f64 / (leaves - 1) as f64);
        let p = f.p(hx * 0.3 - 11.0 * a.cos(), 2.0 + 7.0 * a.sin());
        let q = f.p(hx * 0.3 - long * a.cos(), 3.0 + (long - 6.0) * a.sin());
        // her garland threaded with her own colour, every other leaf a petal
        c.paper_line(p, q, 1.8 * S, if k % 2 == 0 { LEAF } else { her });
        c.line(p, q, 0.8, LINE, 0.4);
    }
    // the top of her head, the hair lit along its crown, her outline in crayon, and her flowers
    let head = (hx, -1.0);
    c.paper(f.p(head.0, head.1), 8.0 * S, HAIR);
    c.ring(f.p(head.0, head.1), 8.3 * S, 1.2, LINE, 0.9, 0.1);
    for k in 0..5 {
        let a = -0.9 + k as f64 * 0.45;
        c.line(
            f.p(hx + 3.0 * a.sin(), -1.0 - 3.0 * a.cos()),
            f.p(hx + 6.0 * a.sin(), -1.0 - 6.0 * a.cos()),
            1.1 * S,
            [0.42, 0.29, 0.2],
            0.8,
        );
    }
    crown(c, &f, s4, head, her);
}

/// Her crown: a full ring of flowers, one big flower over the ear, a crown of leaves with three flowers at
/// the front, or a band with two flowers at the side.
fn crown(c: &mut Crayon, f: &Frame, s: usize, head: (f64, f64), her: Rgb) {
    let at = |a: f64, r: f64| (head.0 + r * a.cos(), head.1 + r * a.sin());
    match s {
        0 => {
            for k in 0..6 {
                let a = k as f64 / 6.0 * std::f64::consts::TAU;
                let col = if k % 2 == 0 { her } else { WHITE_FLOWER };
                flower(c, f, at(a, 7.6), 2.4, col, a);
            }
        }
        1 => {
            for k in 0..7 {
                let a = k as f64 / 7.0 * std::f64::consts::TAU;
                let p = at(a, 7.4);
                let q = at(a + 0.2, 10.0);
                c.paper_line(f.p(p.0, p.1), f.p(q.0, q.1), 1.6 * S, LEAF);
            }
            flower(c, f, at(0.4, 8.0), 4.2, her, 0.3);
            flower(c, f, at(0.4, 8.0), 1.8, WHITE_FLOWER, 0.9);
        }
        2 => {
            for k in 0..10 {
                let a = k as f64 / 10.0 * std::f64::consts::TAU;
                let p = at(a, 7.0);
                let q = at(a, 11.5);
                c.paper_line(f.p(p.0, p.1), f.p(q.0, q.1), 1.3 * S, LEAF);
            }
            for k in 0..3 {
                let a = std::f64::consts::FRAC_PI_2 + (k as f64 - 1.0) * 0.6;
                flower(
                    c,
                    f,
                    at(a, 7.8),
                    2.8,
                    if k == 1 { WHITE_FLOWER } else { her },
                    a,
                );
            }
        }
        _ => {
            c.ring(f.p(head.0, head.1), 7.4 * S, 2.2 * S, her, 0.9, 0.0);
            flower(c, f, at(-2.4, 8.2), 3.4, her, 0.0);
            flower(c, f, at(-1.7, 8.6), 2.6, WHITE_FLOWER, 1.0);
        }
    }
}
