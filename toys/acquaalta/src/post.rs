//! A lamp-post's base in the near foreground, a measure a stranger can read the water by: three steps of
//! pale Istrian stone, a fifth of a metre each, and the iron post rising out of them. The water climbs the
//! steps one by one; what is under it is not drawn (the water painted behind shows instead), a ring is ruled
//! where the surface cuts the stone, and the stone's reflection hangs from that line. Invented for the toy:
//! the Piazza's lamps stand on bases, but these steps and their heights are ours.

use crate::band::{Hand, Ink, Square};
use crate::figure::aniline as a;
use crate::scene::Scene;
use crate::view;

/// How far ahead the base stands (metres), and its centre's distance in from the square's left edge (near
/// the right of the screen, out of the way of those stepping onto the boards from the left).
const Z: f32 = 4.3;
const IN: f32 = 2.68;
/// Each step's rise (m), the steps' half widths, and the post's.
const RISE: f32 = 0.2;
const HALF: [f32; 3] = [0.42, 0.31, 0.2];
const POST: f32 = 0.05;
const STONE: [f32; 3] = [0.84, 0.78, 0.66];

/// The base and post, its reflection, and the ring the water makes round it.
pub fn post(sq: &mut Square, s: &Scene) {
    let x = crate::crowd::edges(Z).0 + IN;
    let pav = s.ground.paving(x, Z);
    let hs = s.ground.surface(x, Z).map_or(0.0, |w| (w - pav) / 100.0);
    let mut hand = Hand::new(s.frame % crate::scene::RIPPLES * 7 + 2);
    if hs > 0.02 {
        // the reflection: every height h mirrored to 2·hs − h, drawn only below the surface's line
        sq.ghost = 0.6 * (hs / 0.08).min(1.0);
        sq.clip[0] = view::at(x, Z - half_at(hs), hs)[1];
        body(sq, x, hs, |h| 2.0 * hs - h, &mut hand);
        sq.ghost = 0.0;
        sq.clip[0] = f32::MIN;
    }
    if hs > 0.0 {
        sq.clip[1] = view::at(x, Z - half_at(hs), hs)[1];
    }
    body(sq, x, hs, |h| h, &mut hand);
    sq.clip[1] = f32::MAX;
    if hs > 0.01 {
        ring(sq, x, hs, s.frame, &mut hand);
    }
}

/// The half width of the stone (or iron) the water stands against at height `h`.
fn half_at(h: f32) -> f32 {
    HALF.get((h / RISE) as usize).copied().unwrap_or(POST)
}

/// The steps above `hs` (and the one it stands on), then the post; `m` maps a height (mirrored or not).
fn body(sq: &mut Square, x: f32, hs: f32, m: impl Fn(f32) -> f32, hand: &mut Hand) {
    let mirrored = m(1.0) != 1.0;
    for (i, &w) in HALF.iter().enumerate() {
        let (h0, h1) = (i as f32 * RISE, (i + 1) as f32 * RISE);
        if h1 <= hs {
            continue;
        }
        let (zn, zf) = (Z - w, Z + w);
        let face = [
            view::at(x - w, zn, m(h1)),
            view::at(x + w, zn, m(h1)),
            view::at(x + w, zn, m(h0)),
            view::at(x - w, zn, m(h0)),
        ];
        let mut stone = Ink::new(STONE, 1.0, 300 + i as u32);
        stone.angle = 1.4;
        sq.clear_poly(&face, 1.0);
        sq.wash(&face, &stone);
        sq.outline(&face, 1.0, hand);
        if !mirrored {
            // its tread, lit from above: paler
            let tread = [
                view::at(x - w, zf, h1),
                view::at(x + w, zf, h1),
                view::at(x + w, zn, h1),
                view::at(x - w, zn, h1),
            ];
            let mut lit = stone;
            lit.strength = 0.55;
            sq.clear_poly(&tread, 1.0);
            sq.wash(&tread, &lit);
            sq.outline(&tread, 0.8, hand);
        }
    }
    // the iron post, a collar at a metre and a half
    let (b, t) = (HALF.len() as f32 * RISE, 2.6);
    let shaft = [
        view::at(x - POST, Z, m(t)),
        view::at(x + POST, Z, m(t)),
        view::at(x + POST, Z, m(b.max(hs.min(t)))),
        view::at(x - POST, Z, m(b.max(hs.min(t)))),
    ];
    let mut iron = Ink::new(a::DARK, 1.3, 310);
    iron.angle = 1.57;
    sq.clear_poly(&shaft, 1.0);
    sq.wash(&shaft, &iron);
    sq.outline(&shaft, 0.9, hand);
    for h in [b + 0.06, 1.5] {
        let collar = [
            view::at(x - POST * 1.6, Z, m(h + 0.05)),
            view::at(x + POST * 1.6, Z, m(h + 0.05)),
            view::at(x + POST * 1.6, Z, m(h)),
            view::at(x - POST * 1.6, Z, m(h)),
        ];
        sq.wash(&collar, &iron);
        sq.outline(&collar, 0.8, hand);
    }
}

/// Where the surface cuts the stone: the line ruled in ink along the face, a swell scraped clear under it,
/// and a ring spreading from it, a new drawing each frame of the water's cycle.
fn ring(sq: &mut Square, x: f32, hs: f32, frame: u32, hand: &mut Hand) {
    let w = half_at(hs) + 0.03;
    let zn = Z - w;
    let k = (frame % crate::scene::RIPPLES) as f32;
    let line: Vec<[f32; 2]> = (0..=8)
        .map(|i| {
            let f = i as f32 / 8.0;
            let p = view::at(x - w + 2.0 * w * f, zn, hs);
            [p[0], p[1] + 0.8 * (f * 11.0 + k).sin()]
        })
        .collect();
    sq.ink(&line, 1.2, hand);
    let (l, r) = (line[0], line[8]);
    sq.clear_poly(
        &[
            [l[0], l[1] + 1.0],
            [r[0], r[1] + 1.0],
            [r[0], r[1] + 3.0],
            [l[0], l[1] + 3.0],
        ],
        0.45,
    );
    // the ring spreading out in front, wider through the cycle
    let spread = 0.12 + 0.05 * k;
    let arc: Vec<[f32; 2]> = (1..=7)
        .map(|i| {
            let f = i as f32 / 8.0;
            view::at(
                x - w - spread + 2.0 * (w + spread) * f,
                zn - spread * (std::f32::consts::PI * f).sin(),
                hs,
            )
        })
        .collect();
    sq.ink(&arc, 0.8, hand);
}
