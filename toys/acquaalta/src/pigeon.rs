//! The Piazza's pigeons, drawn for the band as its people are: a grey wash in an ink outline, a violet head;
//! two drawings for pecking, four for a wingbeat.

use crate::band::{Hand, Ink, Square};
use crate::figure::aniline;

/// A pigeon at phase `k`: pecking on the ground (`flying` false; two drawings) or on the wing (four).
pub fn pigeon(
    sq: &mut Square,
    at: [f32; 2],
    scale: f32,
    facing: f32,
    k: u32,
    flying: bool,
    seed: u32,
) {
    let s = scale * 0.32;
    let p = |q: [f32; 2]| [at[0] + q[0] * s * facing, at[1] - q[1] * s];
    let mut hand = Hand::new(seed * 7 + k);
    let peck = if !flying && k % 2 == 1 { 0.12 } else { 0.0 };
    let body = [
        [-0.45, 0.25],
        [-0.1, 0.48],
        [0.3, 0.45],
        [0.42, 0.3],
        [0.2, 0.12],
        [-0.2, 0.15],
    ];
    let bp: Vec<[f32; 2]> = body.iter().map(|&q| p(q)).collect();
    sq.wash(&bp, &Ink::new(aniline::GREY, 1.1, seed));
    let head = p([0.42, 0.55 - peck * 3.0]);
    sq.dab(
        head,
        0.11 * s,
        &Ink::new(aniline::VIOLET, 1.0, seed + 1).flat(),
    );
    if flying {
        let up = [0.9, 0.35, -0.3, 0.35][(k % 4) as usize];
        let wing = [[-0.1, 0.45], [0.15, 0.45], [-0.25, 0.45 + up]];
        let wp: Vec<[f32; 2]> = wing.iter().map(|&q| p(q)).collect();
        sq.wash(&wp, &Ink::new(aniline::GREY, 1.4, seed + 2));
        sq.outline(&wp, 0.7, &mut hand);
    } else {
        sq.ink(&[p([0.0, 0.14]), p([0.0, 0.0])], 0.6, &mut hand);
        sq.ink(&[p([0.12, 0.14]), p([0.14, 0.0])], 0.6, &mut hand);
    }
    sq.outline(&bp, 0.7, &mut hand);
}
