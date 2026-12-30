//! A stone on the tea, cut open: it bounces, is lifted to the middle of the picture and enlarged, cut
//! across, and its face shows ring by ring from the embryo out; beside it, cut from paper at the same
//! scale, the thing storm spotters size hail by (TORRO's scale: a pea, a grape, a walnut, a golf ball, a
//! hen's egg, a tennis ball, an orange, a grapefruit; `things.rs`). Then it goes to its
//! player's place in the row on the tea, or, if no one played the round, melts away.

use crate::cuts::{self, Piece, View, PT_PER_CM};
use crate::paper;
use crate::storm::Storm;
use crate::things;
use toy_kit::paint::Painter;

/// The show's times, seconds after landing: bounced; lifted and enlarged; cut; every ring shown; held;
/// gone to its place.
pub const BOUNCED: f64 = 0.5;
pub const LIFTED: f64 = 1.3;
pub const CUT: f64 = 1.6;
pub const SHOWN: f64 = 3.0;
pub const HELD: f64 = 4.3;
pub const PLACED: f64 = 5.0;

/// The chart's step a stone of diameter `d` (cm) has reached.
pub fn step(d: f64) -> usize {
    things::step(d)
}

fn smooth(k: f64) -> f64 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The stone's scale in the middle of the picture: its radius a third of the width, at most.
/// The scale in the middle of the picture is one for every stone, so a bigger stone shows bigger: an
/// 8 cm stone (an orange's) would fill most of the width.
fn stage_scale(v: &View) -> f64 {
    (v.size[0] * 0.42 / (4.0 * PT_PER_CM)).clamp(1.0, 3.0)
}

pub fn stage_at(v: &View) -> [f64; 2] {
    [v.size[0] * 0.5, v.size[1] * 0.40]
}

/// How many of the stone's rings show on its cut face, `k` seconds after landing.
pub fn shown_rings(k: f64, n: usize) -> usize {
    if k < CUT {
        return 0;
    }
    let f = ((k - CUT) / (SHOWN - CUT)).clamp(0.0, 1.0);
    ((f * n as f64).ceil() as usize).clamp(1, n)
}

/// The landed stone, `k` s after it landed at `from` (points), its card, and where it goes (`to`, the
/// row's scale; None: it melts).
pub fn landed(
    p: &mut Painter,
    v: &View,
    s: &Storm,
    k: f64,
    from: [f64; 2],
    card: [f32; 3],
    to: Option<([f64; 2], f64)>,
) {
    let outer = s.rings.outer() as f64;
    let fly = cuts::fly_scale(outer);
    // no one's stone is cut open where it fell, at its size there, and melts: only a player's is lifted
    let (big, mid) = match to {
        Some(_) => (stage_scale(v), stage_at(v)),
        None => (fly, from),
    };
    let (at, scale, alpha) = if k < BOUNCED {
        let b = (k * 19.0).sin().abs() * (1.0 - k / BOUNCED) * 16.0;
        ([from[0], from[1] - b], fly, 1.0)
    } else if k < LIFTED {
        let g = smooth((k - BOUNCED) / (LIFTED - BOUNCED));
        (lerp2(from, mid, g), fly + (big - fly) * g, 1.0)
    } else if k < HELD {
        (mid, big, 1.0)
    } else {
        let g = smooth((k - HELD) / (PLACED - HELD));
        match to {
            Some((slot, fit)) => (lerp2(mid, slot, g), big + (fit - big) * g, 1.0),
            None => (mid, big * (1.0 - 0.3 * g), (1.0 - g) as f32),
        }
    };
    let cut = (k - LIFTED) / (CUT - LIFTED);
    let whole = !(LIFTED..PLACED + 1.0).contains(&k) || cut < 1.0;
    let rings = &s.rings;
    if whole && k < CUT {
        uncut(
            p,
            v,
            at,
            outer * PT_PER_CM * scale,
            card,
            alpha,
            (s.round, cuts::lumpy(outer as f32)),
        );
        if cut > 0.0 {
            knife(p, v, at, outer * PT_PER_CM * scale, cut);
        }
    } else {
        let n = shown_rings(k, rings.n);
        cuts::stone(
            p,
            v,
            &Piece {
                at,
                rings,
                card,
                scale,
                alpha,
                paste: 0.0,
                upto: n,
                seed: s.round,
            },
        );
    }
    if to.is_some() && (CUT + 0.4..HELD + 0.3).contains(&k) {
        let a = (((k - CUT - 0.4) / 0.4).min(1.0) * ((HELD + 0.3 - k) / 0.3).min(1.0)) as f32;
        let (thing, d) = things::of(things::step(outer * 2.0));
        let r = d * 0.5 * PT_PER_CM * big;
        let stone_r = outer * PT_PER_CM * big;
        let at = [mid[0], mid[1] + stone_r + r + 26.0];
        let c = px(v, at);
        things::draw(p, thing, c, (r * v.ppp) as f32, (1.5 * v.ppp) as f32, a);
    }
}

fn lerp2(a: [f64; 2], b: [f64; 2], g: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * g, a[1] + (b[1] - a[1]) * g]
}

fn px(v: &View, p: [f64; 2]) -> [f32; 2] {
    [(p[0] * v.ppp) as f32, (p[1] * v.ppp) as f32]
}

/// The stone before it is cut: its outside, frosted white, lumpy as its outer layer, on its card.
fn uncut(
    p: &mut Painter,
    v: &View,
    at: [f64; 2],
    r: f64,
    card: [f32; 3],
    a: f32,
    look: (u32, f32),
) {
    let c = px(v, at);
    let r = (r * v.ppp) as f32;
    let sh = (1.6 * v.ppp) as f32;
    let lumps = paper::Lumps::of(look.0);
    let back = paper::Piece::round(c, r + (2.6 * v.ppp) as f32, look.1 * 0.8, 99);
    paper::lay(p, &lumps, &back, [card[0], card[1], card[2], a], sh);
    let face = paper::Piece::round(c, r, look.1, 98);
    paper::lay(p, &lumps, &face, [0.93, 0.94, 0.95, a], sh * 0.7);
    for i in 0..7 {
        let t = i as f32 * 0.9 + 0.4;
        let o = [c[0] + t.cos() * r * 0.55, c[1] + t.sin() * r * 0.5];
        p.disc(o, r * 0.18, r * 0.12, [1.0, 1.0, 1.0, 0.5 * a]);
    }
}

/// The knife drawn across the stone, `k` of the way.
fn knife(p: &mut Painter, v: &View, at: [f64; 2], r: f64, k: f64) {
    let c = px(v, at);
    let r = (r * v.ppp) as f32;
    let a = [c[0] - r * 1.15, c[1] + r * 0.1];
    let b = [c[0] + r * 1.15, c[1] - r * 0.1];
    let k = k.clamp(0.0, 1.0) as f32;
    let e = [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k];
    p.line(a, e, (1.2 * v.ppp) as f32, 0.8, [0.10, 0.12, 0.20, 0.9]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cut_face_shows_its_rings_from_the_inside_out() {
        assert_eq!(shown_rings(0.0, 5), 0);
        assert_eq!(shown_rings(SHOWN, 5), 5);
    }
}
