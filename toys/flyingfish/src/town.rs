//! Speightstown's waterfront on the background card, far off behind the chase: the parish church of St
//! Peter with its square tower, the town's jetty running out on its piles, and the day boats moored off it.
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
