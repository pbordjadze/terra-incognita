//! The women's sheet, the second exposure: each woman seen from above as she stands waist deep, her
//! head with its crown of flowers, the leaves at her shoulders, her arms reaching to the water in front of
//! her, the hands rising and coming down on her strokes. Drawn on paper that is then painted black all
//! round the figures, as the Hubleys blacked out their characters' sheets, so that photographed over the
//! water they print as light over it, half there.

use crate::crayon::{Crayon, Rgb};
use crate::pool::{Pool, REACH};
use crate::song::Kind;

/// How large the women are drawn against their own measures.
const S: f64 = 1.5;

const SKIN: Rgb = [0.5, 0.31, 0.2];
const SKIN_LIT: Rgb = [0.66, 0.43, 0.28];
const LINE: Rgb = [0.18, 0.09, 0.05];
const HAIR: Rgb = [0.16, 0.1, 0.07];
const LEAF: Rgb = [0.3, 0.62, 0.22];
const FLOWERS: [Rgb; 3] = [[0.95, 0.2, 0.22], [1.0, 0.86, 0.25], [0.98, 0.96, 0.9]];

/// A woman's own frame: across her shoulders, and toward the middle.
struct Frame {
    at: [f64; 2],
    up: [f64; 2],
    side: [f64; 2],
}

impl Frame {
    /// A point of her drawing, `x` across and `y` forward in her own points (drawn half again as large).
    fn p(&self, x: f64, y: f64) -> [f64; 2] {
        let (x, y) = (x * S, y * S);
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
    let y = (reach - 20.0 * zz + 14.0 * throw) / S;
    let x = 6.0 + 4.0 * zz + 6.0 * throw;
    ([f.p(-x, y), f.p(x, y)], 1.0 + 0.4 * zz)
}

/// One woman, her hands at lift `z` (throw for a scoop).
pub fn woman(c: &mut Crayon, pool: &Pool, s: usize, z: f64, throw: f64, kind: Kind) {
    let (f, _) = frame(pool, s);
    let (h, scale) = hands(pool, s, z, throw);
    // the paper of her: shoulders, arms, head
    c.paper_line(f.p(-15.0, -1.0), f.p(15.0, -1.0), 9.5 * S, SKIN);
    c.paper(f.p(0.0, 3.0), 10.0 * S, SKIN);
    for (i, side) in [-1.0f64, 1.0].iter().enumerate() {
        let sh = f.p(15.0 * side, 1.0);
        let hand = h[i];
        let mid = [(sh[0] + hand[0]) * 0.5, (sh[1] + hand[1]) * 0.5];
        // the elbow out to the side
        let out = 6.5 * S * (1.0 - 0.3 * z.max(0.0));
        let el = [
            mid[0] + f.side[0] * out * side,
            mid[1] + f.side[1] * out * side,
        ];
        c.paper_line(sh, el, 3.8 * S, SKIN);
        if z > -0.2 {
            c.paper_line(el, hand, 3.3 * S * scale.min(1.2), SKIN);
            let r = match kind {
                Kind::Cup => 3.8,
                Kind::Plunge => 4.2,
                _ => 4.6,
            } * scale
                * S;
            c.paper(hand, r, SKIN_LIT);
            c.ring(hand, r, 1.1, LINE, 0.85, 0.15);
        } else {
            // driven under: the forearm goes into the water
            let into = [(el[0] + hand[0]) * 0.5, (el[1] + hand[1]) * 0.5];
            c.paper_line(el, into, 3.3 * S, SKIN);
        }
        c.line(sh, el, 1.1, LINE, 0.8);
    }
    c.paper(f.p(0.0, -4.0), 9.5 * S, HAIR);
    // crayon over the paper: the light on her shoulders, the leaves, the crown
    c.line(f.p(-13.0, -3.5), f.p(13.0, -3.5), 2.2 * S, SKIN_LIT, 0.8);
    for k in 0..9 {
        let a = std::f64::consts::PI * (k as f64 / 8.0);
        let r = 13.0;
        let p = f.p(-r * a.cos(), 4.0 + r * 0.55 * a.sin());
        let q = f.p(-(r + 5.0) * a.cos(), 4.0 + (r + 5.0) * 0.55 * a.sin());
        c.line(p, q, 3.0 * S, LEAF, 0.9);
    }
    for k in 0..8 {
        let a = k as f64 / 8.0 * std::f64::consts::TAU + s as f64;
        let p = f.p(8.5 * a.cos(), -4.0 + 8.5 * a.sin());
        c.line(p, p, 3.6 * S, FLOWERS[(k + s) % 3], 1.0);
    }
    c.ring(f.p(0.0, -4.0), 9.5 * S, 1.2, LINE, 0.6, 0.2);
}
