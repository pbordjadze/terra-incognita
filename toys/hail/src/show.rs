//! A stone on the tea, cut open: it bounces, is lifted to the middle of the picture and enlarged, cut
//! across, and its face shows ring by ring from the embryo out; beside it, cut from paper at the same
//! scale, the thing weather services size hail by (the National Weather Service's chart: a pea, a penny,
//! a quarter, a ping pong ball, a golf ball, a hen's egg, a tennis ball, a baseball). Then it goes to its
//! player's place in the row on the tea, or, if no one played the round, melts away.

use crate::cuts::{self, Piece, View, PT_PER_CM};
use crate::storm::Storm;
use toy_kit::paint::Painter;

/// The show's times, seconds after landing: bounced; lifted and enlarged; cut; every ring shown; held;
/// gone to its place.
pub const BOUNCED: f64 = 0.5;
pub const LIFTED: f64 = 1.3;
pub const CUT: f64 = 1.6;
pub const SHOWN: f64 = 3.0;
pub const HELD: f64 = 4.3;
pub const PLACED: f64 = 5.0;

/// The chart's things: diameter (cm) and what each is cut from.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Thing {
    Pea,
    Penny,
    Quarter,
    PingPong,
    Golf,
    Egg,
    Tennis,
    Baseball,
}

pub const THINGS: [(Thing, f64); 8] = [
    (Thing::Pea, 0.635),
    (Thing::Penny, 1.905),
    (Thing::Quarter, 2.54),
    (Thing::PingPong, 3.81),
    (Thing::Golf, 4.445),
    (Thing::Egg, 5.08),
    (Thing::Tennis, 6.35),
    (Thing::Baseball, 6.985),
];

/// The biggest thing on the chart the stone (diameter, cm) is at least as big as (a pea for less).
pub fn sized(d: f64) -> (Thing, f64) {
    THINGS
        .iter()
        .rev()
        .find(|t| t.1 <= d + 1e-6)
        .copied()
        .unwrap_or(THINGS[0])
}

fn smooth(k: f64) -> f64 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The stone's scale in the middle of the picture: its radius a third of the width, at most.
fn stage_scale(v: &View, outer_cm: f64) -> f64 {
    (v.size[0] * 0.30 / (outer_cm.max(0.05) * PT_PER_CM)).clamp(1.0, 14.0)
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
    let big = stage_scale(v, outer);
    let mid = stage_at(v);
    let (at, scale, alpha) = if k < BOUNCED {
        let b = (k * 19.0).sin().abs() * (1.0 - k / BOUNCED) * 16.0;
        ([from[0], from[1] - b], 1.0, 1.0)
    } else if k < LIFTED {
        let g = smooth((k - BOUNCED) / (LIFTED - BOUNCED));
        (lerp2(from, mid, g), 1.0 + (big - 1.0) * g, 1.0)
    } else if k < HELD {
        (mid, big, 1.0)
    } else {
        let g = smooth((k - HELD) / (PLACED - HELD));
        match to {
            Some((slot, fit)) => (lerp2(mid, slot, g), big + (fit - big) * g, 1.0),
            None => (mid, big * (1.0 - 0.4 * g), (1.0 - g) as f32),
        }
    };
    let cut = (k - LIFTED) / (CUT - LIFTED);
    let whole = !(LIFTED..PLACED + 1.0).contains(&k) || cut < 1.0;
    let rings = &s.rings;
    if whole && k < CUT {
        uncut(p, v, at, outer * PT_PER_CM * scale, card, alpha);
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
            },
        );
    }
    if (CUT + 0.4..HELD + 0.3).contains(&k) {
        let a = (((k - CUT - 0.4) / 0.4).min(1.0) * ((HELD + 0.3 - k) / 0.3).min(1.0)) as f32;
        let (thing, d) = sized(outer * 2.0);
        let r = d * 0.5 * PT_PER_CM * big;
        let stone_r = outer * PT_PER_CM * big;
        let at = [mid[0], mid[1] + stone_r + r + 26.0];
        paper_thing(p, v, thing, at, r, a);
    }
}

fn lerp2(a: [f64; 2], b: [f64; 2], g: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * g, a[1] + (b[1] - a[1]) * g]
}

fn px(v: &View, p: [f64; 2]) -> [f32; 2] {
    [(p[0] * v.ppp) as f32, (p[1] * v.ppp) as f32]
}

/// The stone before it is cut: its outside, frosted white, a little lumpy.
fn uncut(p: &mut Painter, v: &View, at: [f64; 2], r: f64, card: [f32; 3], a: f32) {
    let c = px(v, at);
    let r = (r * v.ppp) as f32;
    let sh = (1.6 * v.ppp) as f32;
    p.disc(
        [c[0] + sh, c[1] + sh * 1.4],
        r + 3.0 * v.ppp as f32,
        sh * 1.6,
        [0.0, 0.0, 0.05, 0.38 * a],
    );
    p.disc(
        c,
        r + (2.6 * v.ppp) as f32,
        0.8,
        [card[0], card[1], card[2], a],
    );
    p.disc(c, r, 0.8, [0.93, 0.94, 0.95, a]);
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

/// One of the chart's things, cut from paper, at `at` (points) with radius `r` (points).
fn paper_thing(p: &mut Painter, v: &View, thing: Thing, at: [f64; 2], r: f64, a: f32) {
    let c = px(v, at);
    let r = (r.max(3.0) * v.ppp) as f32;
    let sh = (1.4 * v.ppp) as f32;
    let shadow = [0.0, 0.0, 0.05, 0.38 * a];
    let col = |c: [f32; 3]| [c[0], c[1], c[2], a];
    if thing == Thing::Egg {
        // an egg stands taller than it is wide: a short upright capsule
        let top = [c[0], c[1] - r * 0.22];
        let bot = [c[0], c[1] + r * 0.22];
        p.line(
            [top[0] + sh, top[1] + sh * 1.4],
            [bot[0] + sh, bot[1] + sh * 1.4],
            r * 0.78,
            sh * 1.6,
            shadow,
        );
        p.line(top, bot, r * 0.78, 0.8, col([0.86, 0.70, 0.52]));
        p.disc(
            [c[0] - r * 0.25, c[1] - r * 0.3],
            r * 0.2,
            r * 0.2,
            [1.0, 1.0, 1.0, 0.35 * a],
        );
        return;
    }
    p.disc([c[0] + sh, c[1] + sh * 1.4], r, sh * 1.6, shadow);
    let (face, edge) = match thing {
        Thing::Pea => ([0.42, 0.62, 0.20], [0.24, 0.40, 0.12]),
        Thing::Penny => ([0.72, 0.42, 0.24], [0.52, 0.28, 0.14]),
        Thing::Quarter => ([0.74, 0.74, 0.72], [0.52, 0.52, 0.52]),
        Thing::PingPong => ([0.98, 0.96, 0.92], [0.80, 0.78, 0.74]),
        Thing::Golf => ([0.97, 0.97, 0.95], [0.78, 0.78, 0.76]),
        Thing::Tennis => ([0.80, 0.86, 0.24], [0.60, 0.66, 0.14]),
        _ => ([0.97, 0.95, 0.90], [0.78, 0.76, 0.72]),
    };
    p.disc(c, r, 0.8, col(face));
    p.ring(c, r * 0.92, r * 0.06, 0.8, col(edge));
    marks(p, thing, c, r, face, edge, a);
}

/// What tells one round paper thing from another: a golf ball's dimples, a ball's seam, a coin's rim.
fn marks(
    p: &mut Painter,
    thing: Thing,
    c: [f32; 2],
    r: f32,
    face: [f32; 3],
    edge: [f32; 3],
    a: f32,
) {
    let col = |c: [f32; 3]| [c[0], c[1], c[2], a];
    match thing {
        Thing::Golf => {
            for i in 0..19 {
                let t = i as f32 * 2.399;
                let d = r * 0.75 * ((i as f32 + 0.5) / 19.0).sqrt();
                p.disc(
                    [c[0] + t.cos() * d, c[1] + t.sin() * d],
                    r * 0.07,
                    0.8,
                    col(edge),
                );
            }
        }
        Thing::Tennis | Thing::Baseball => {
            // the seam, in stitches
            let stitch = if thing == Thing::Tennis {
                [0.97, 0.97, 0.92]
            } else {
                [0.76, 0.16, 0.14]
            };
            for side in [-1.0f32, 1.0] {
                for i in 0..11 {
                    let t = (i as f32 / 10.0 - 0.5) * 2.2;
                    let o = [
                        c[0] + side * r * (0.95 - 0.45 * t.cos()),
                        c[1] + r * 0.62 * t.sin(),
                    ];
                    p.disc(o, r * 0.05, 0.8, col(stitch));
                }
            }
        }
        Thing::Penny | Thing::Quarter => {
            // a coin: its reeded rim and a head in low relief
            for i in 0..48 {
                let t = i as f32 * std::f32::consts::TAU / 48.0;
                let (a0, a1) = (r * 0.86, r * 0.98);
                p.line(
                    [c[0] + t.cos() * a0, c[1] + t.sin() * a0],
                    [c[0] + t.cos() * a1, c[1] + t.sin() * a1],
                    r * 0.012 + 0.5,
                    0.6,
                    col(edge),
                );
            }
            // the lettering round the face, in low relief, and the face's own rim
            let relief = [edge[0], edge[1], edge[2], 0.7 * a];
            for i in 0..26 {
                let t = (i as f32 / 26.0 - 0.5) * 4.4 - std::f32::consts::FRAC_PI_2;
                let d = r * 0.68;
                p.line(
                    [c[0] + t.cos() * d, c[1] + t.sin() * d],
                    [
                        c[0] + t.cos() * (d - r * 0.08),
                        c[1] + t.sin() * (d - r * 0.08),
                    ],
                    r * 0.02 + 0.4,
                    0.6,
                    relief,
                );
            }
            p.disc(
                c,
                r * 0.36,
                r * 0.05,
                [face[0] * 0.92, face[1] * 0.92, face[2] * 0.92, a],
            );
            p.ring(c, r * 0.78, r * 0.02 + 0.5, 0.8, relief);
        }
        Thing::Pea => p.disc(
            [c[0] - r * 0.3, c[1] - r * 0.3],
            r * 0.25,
            r * 0.2,
            [1.0, 1.0, 0.9, 0.35 * a],
        ),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stone_is_sized_by_the_biggest_thing_it_reaches() {
        assert_eq!(sized(0.3).0, Thing::Pea);
        assert_eq!(sized(2.0).0, Thing::Penny);
        assert_eq!(sized(4.5).0, Thing::Golf);
        assert_eq!(sized(9.0).0, Thing::Baseball);
        assert_eq!(shown_rings(0.0, 5), 0);
        assert_eq!(shown_rings(SHOWN, 5), 5);
    }
}
