//! Speightstown's waterfront on the background card, far off behind the chase: the parish church of St
//! Peter with its square tower, a row of chattel houses (the island's small wooden houses on blocks, gable
//! roofs, each painted its own colour), the town's jetty running out on its piles, the day boats
//! moored off it, and the fishermen's boats drawn up on the sand beyond the houses.
//! Flat paint and a few ink lines, as the coast's hills are; left behind as the chase goes out.

use crate::cel::Sheet;
use crate::paint::{hash, View};
use crate::palette::*;

/// `x0` and `len`: where the coast begins on the card and how long it runs (pixels).
pub fn waterfront(s: &mut Sheet, v: &View, x0: f32, len: f32, buf: &mut Vec<[f32; 2]>) {
    let hz = v.horizon;
    let ink = 0.6 * v.ppp;
    // the church: a long nave and its square tower, battlemented, at the town's middle
    let tx = x0 + 0.42 * len;
    let ty = hz - 0.006 * v.h;
    let (tw, th) = (0.022 * v.w, 0.05 * v.h);
    let nave = [
        [tx + tw, ty - 0.45 * th],
        [tx + tw + 0.07 * v.w, ty - 0.45 * th],
        [tx + tw + 0.07 * v.w, ty],
        [tx + tw, ty],
    ];
    s.fill(&nave, CARD, 1.0);
    s.fill(
        &[
            [tx + tw, ty - 0.45 * th],
            [tx + tw + 0.035 * v.w, ty - 0.62 * th],
            [tx + tw + 0.07 * v.w, ty - 0.45 * th],
        ],
        FLOAT_RED,
        0.85,
    );
    s.fill(
        &[[tx, ty - th], [tx + tw, ty - th], [tx + tw, ty], [tx, ty]],
        CARD,
        1.0,
    );
    let m = tw / 5.0;
    for k in 0..3 {
        let x = tx + 2.0 * m * k as f32;
        s.fill(
            &[
                [x, ty - th - m],
                [x + m, ty - th - m],
                [x + m, ty - th],
                [x, ty - th],
            ],
            CARD,
            1.0,
        );
    }
    buf.clear();
    buf.extend_from_slice(&[
        [tx, ty],
        [tx, ty - th - m],
        [tx + tw, ty - th - m],
        [tx + tw, ty],
    ]);
    s.ink(buf, false, INK, &|_| ink);
    s.ink(
        &[
            [tx + 0.5 * tw, ty - 0.7 * th],
            [tx + 0.5 * tw, ty - 0.55 * th],
        ],
        false,
        INK,
        &|_| ink * 1.6,
    );
    houses(s, v, tx, tw, ink);
    beach(s, v, tx, ink);
    // the jetty: a deck on piles, out from the shore onto the far water
    let jx = tx + 0.12 * v.w;
    let jl = 0.16 * v.w;
    let deck = hz - 0.004 * v.h;
    s.ink(&[[jx, deck], [jx + jl, deck]], false, POLE, &|_| {
        1.1 * v.ppp
    });
    for k in 0..7 {
        let x = jx + jl * k as f32 / 6.0;
        s.ink(&[[x, deck], [x, hz + 0.006 * v.h]], false, INK, &|_| ink);
    }
    // the day boats moored off it, bow to the wind
    for k in 0..3u64 {
        let bx = jx + jl * (0.2 + 0.45 * k as f32) + 0.02 * v.w * hash(k + 21);
        let by = hz + 0.012 * v.h + 0.008 * v.h * k as f32;
        let bw = 0.035 * v.w * (1.0 + 0.3 * k as f32);
        let hull = [
            [bx - bw * 0.5, by - bw * 0.16],
            [bx + bw * 0.55, by - bw * 0.24],
            [bx + bw * 0.35, by],
            [bx - bw * 0.42, by],
        ];
        let paint = [FLAG_WHITE, MAHI_GOLD, FLOAT_RED][k as usize];
        s.fill(&hull, paint, 1.0);
        s.ink(&hull, true, INK, &|_| ink * 0.8);
        s.ink(
            &[
                [bx - bw * 0.1, by - bw * 0.2],
                [bx - bw * 0.1, by - bw * 0.7],
            ],
            false,
            INK,
            &|_| ink * 0.7,
        );
    }
}

/// The chattel houses along the shore road, either side of the church at `tx` (its tower `tw` wide).
fn houses(s: &mut Sheet, v: &View, tx: f32, tw: f32, ink: f32) {
    let hz = v.horizon;
    for k in 0..7u64 {
        let side = if k < 4 { -1.0 } else { 1.0 };
        let j = if k < 4 { k as f32 } else { (k - 4) as f32 };
        let hx = if side < 0.0 {
            tx - (0.035 + 0.032 * j) * v.w
        } else {
            tx + tw + 0.08 * v.w + 0.032 * j * v.w
        };
        let (hw, hh) = (
            0.024 * v.w * (0.9 + 0.25 * hash(k + 40)),
            0.014 * v.h * (0.9 + 0.3 * hash(k + 50)),
        );
        let hy = hz - 0.002 * v.h;
        let wall = [[hx, hy - hh], [hx + hw, hy - hh], [hx + hw, hy], [hx, hy]];
        let paint = [
            FAR_SEA_DASH,
            SUN_PALE,
            FLAG_WHITE,
            CREST_LIT,
            SKY_LOW,
            FISH_FIN,
            CLOUD,
        ][k as usize];
        s.fill(&wall, paint, 1.0);
        let roof = [
            [hx - 0.08 * hw, hy - hh],
            [hx + 0.5 * hw, hy - hh - 0.45 * hw],
            [hx + 1.08 * hw, hy - hh],
        ];
        s.fill(&roof, if k % 2 == 0 { FLOAT_RED } else { POLE }, 1.0);
        s.ink(&roof, false, INK, &|_| ink * 0.8);
        // its door, dark, in the middle
        s.fill(
            &[
                [hx + 0.4 * hw, hy - 0.6 * hh],
                [hx + 0.6 * hw, hy - 0.6 * hh],
                [hx + 0.6 * hw, hy],
                [hx + 0.4 * hw, hy],
            ],
            INK,
            0.8,
        );
    }
}

/// The beach beyond the houses, left of the church at `tx`: a strip of sand and the fishermen's open
/// boats drawn up on it, keels to the sea, each tipped a little on its side, a mast laid along it.
fn beach(s: &mut Sheet, v: &View, tx: f32, ink: f32) {
    let hz = v.horizon;
    let (a, b) = (tx - 0.3 * v.w, tx - 0.16 * v.w);
    let top = hz - 0.006 * v.h;
    let sand = [
        [a, top],
        [b, top],
        [b + 0.02 * v.w, hz],
        [a - 0.02 * v.w, hz],
    ];
    s.fill(&sand, SUN_PALE, 1.0);
    s.ink(&[[a, top], [b, top]], false, INK, &|_| ink * 0.5);
    for k in 0..3u64 {
        let bx = a + (0.03 + 0.048 * k as f32 + 0.006 * hash(k + 60)) * v.w;
        let bw = 0.038 * v.w * (0.9 + 0.25 * hash(k + 70));
        let by = hz - 0.002 * v.h;
        let tilt = 0.12 * bw * (hash(k + 80) - 0.5);
        let hull = [
            [bx - bw * 0.5, by - bw * 0.22 + tilt],
            [bx + bw * 0.5, by - bw * 0.22 - tilt],
            [bx + bw * 0.38, by],
            [bx - bw * 0.4, by],
        ];
        let paint = [MAHI_BACK, FLOAT_RED, FAR_SEA_DASH][k as usize];
        s.fill(&hull, paint, 1.0);
        // the gunwale's stripe, white
        s.ink(
            &[
                [bx - bw * 0.47, by - bw * 0.17 + tilt],
                [bx + bw * 0.47, by - bw * 0.17 - tilt],
            ],
            false,
            FLAG_WHITE,
            &|_| ink,
        );
        s.ink(&hull, true, INK, &|_| ink * 0.8);
        // the mast unstepped, laid along the thwarts and out over the stern
        s.ink(
            &[
                [bx - bw * 0.7, by - bw * 0.3],
                [bx + bw * 0.3, by - bw * 0.26],
            ],
            false,
            POLE,
            &|_| ink * 0.9,
        );
    }
}
