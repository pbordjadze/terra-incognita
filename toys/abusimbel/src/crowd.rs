//! The crowd in the passage: the backs of the people ahead of us, come in the dark before dawn to see the
//! sun reach the gods, some holding up their phones. Each is a cel: a flat dark tone inked round, shifting
//! from foot to foot. Their heads and phones stand in the light's way, and throw their shadows on the gods.

use crate::brush::{Brush, Rng};
use crate::sun::Ball;
use crate::view::View;

/// One person: where they stand (x, z), how tall, their head's kind, and whether a phone is up.
#[derive(Clone, Copy, Debug)]
pub struct Person {
    pub x: f64,
    pub z: f64,
    pub tall: f64,
    pub kind: u8,
    pub phone: bool,
    /// their own rhythm of shifting
    pub phase: f64,
}

const fn person(x: f64, z: f64, tall: f64, kind: u8, phone: bool, phase: f64) -> Person {
    Person {
        x,
        z,
        tall,
        kind,
        phone,
        phase,
    }
}

/// The people ahead of us, the farthest first (so the nearer are painted over them).
pub const PEOPLE: [Person; 6] = [
    person(-0.75, 51.8, 1.58, 1, false, 0.3),
    person(0.8, 51.6, 1.64, 0, true, 1.7),
    person(-1.15, 50.9, 1.6, 2, true, 4.1),
    person(0.15, 51.1, 1.62, 0, false, 2.6),
    person(1.15, 50.3, 1.56, 1, true, 5.3),
    person(-0.45, 49.9, 1.66, 2, false, 0.9),
];

const BODY: f32 = 0.3;
const INK: f32 = 0.02;

/// Where a person's head is at time `t` (they shift a little from foot to foot).
fn head(p: &Person, t: f64) -> [f64; 3] {
    let sway = (t * 1.3 + p.phase).sin() * 0.04 + (t * 0.37 + p.phase * 2.0).sin() * 0.02;
    // and they bob to the darbuka outside, on the beat or off it, as everything in a Fleischer cartoon
    // moves to its music (sound.rs plays maqsum at the same tempo)
    let beat = t * crate::sound::TEMPO / 60.0 + if p.phase > 3.0 { 0.5 } else { 0.0 };
    let bob = (beat * std::f64::consts::PI).sin().abs() * 0.025;
    [p.x + sway, p.tall - 0.12 + bob, p.z]
}

/// Where a raised phone is.
fn phone(p: &Person, t: f64) -> [f64; 3] {
    let h = head(p, t);
    let wave = (t * 0.5 + p.phase).sin() * 0.03;
    [h[0] + 0.12 + wave, h[1] + 0.32, h[2] + 0.35]
}

/// The raised phones as balls in the light's way. (The heads' shadows fell as round blots on the gods'
/// chests that read as marks painted on the statues, so only the phones cast theirs: our choice.)
pub fn balls(t: f64, out: &mut Vec<Ball>) {
    out.clear();
    for p in &PEOPLE {
        if p.phone {
            out.push(Ball {
                c: phone(p, t),
                r: 0.07,
            });
        }
    }
}

/// Paints the crowd's cels for the drawing at time `t`; `light` is how bright the sanctuary is now (the
/// phones' screens show it), `flash` which phone is flashing (index into PEOPLE) and how much.
pub fn paint(b: &mut Brush, v: &View, t: f64, light: f32, flash: Option<(usize, f32)>) {
    for (i, p) in PEOPLE.iter().enumerate() {
        let h = head(p, t);
        let k = v.scale(h[2]) as f32;
        let c = v.at(h);
        let r = 0.12 * k;
        // the shoulders and back: a cel, flat tone inside an inked line, falling off the bottom of the screen
        let w = (1.6 * b.ppp).max(1.0);
        let at = |dx: f64, dy: f64| v.at([h[0] + dx, h[1] + dy, h[2]]);
        let body = [
            at(-0.06, -0.15),
            at(-0.19, -0.2),
            at(-0.26, -0.27),
            at(-0.29, -0.4),
            at(-0.31, -0.8),
            at(-0.34, -3.0),
            at(0.34, -3.0),
            at(0.31, -0.8),
            at(0.29, -0.4),
            at(0.26, -0.27),
            at(0.19, -0.2),
            at(0.06, -0.15),
        ];
        b.fill(&body, BODY + 0.03, BODY - 0.02, 3.0);
        b.polyline(&body, 1.6, INK);
        // the neck and the head
        b.dot([c[0], c[1] + r * 0.9], r * 0.55, BODY);
        b.dot(c, r + w, INK);
        b.dot(c, r, BODY);
        match p.kind {
            // a scarf over the head, falling to the shoulders
            1 => {
                b.p.line(
                    [c[0], c[1] - r * 0.1],
                    [c[0], c[1] + r * 1.4],
                    r * 1.12,
                    0.9,
                    [INK, 0.0, 0.0, 1.0],
                );
                b.p.line(
                    [c[0], c[1] - r * 0.1],
                    [c[0], c[1] + r * 1.4],
                    r * 1.12 - w,
                    0.9,
                    [BODY + 0.08, 0.0, 0.0, 1.0],
                );
            }
            // a cap: its crown and brim
            2 => {
                b.dot([c[0], c[1] - r * 0.25], r * 0.92, BODY + 0.1);
                b.line(
                    [c[0] - r * 1.05, c[1] - r * 0.05],
                    [c[0] + r * 1.05, c[1] - r * 0.05],
                    1.8,
                    INK,
                );
            }
            // hair, and the ears either side
            _ => {
                b.dot([c[0], c[1] - r * 0.2], r * 0.9, BODY - 0.06);
                for s in [-1.0, 1.0] {
                    b.dot([c[0] + s * r * 0.98, c[1] + r * 0.15], r * 0.22, BODY);
                }
            }
        }
        if p.phone {
            let q = phone(p, t);
            let pc = v.at(q);
            let pk = v.scale(q[2]) as f32;
            // the arm up to it
            let el = v.at([h[0] + 0.2, h[1] - 0.1, h[2] + 0.15]);
            b.line([c[0] + r * 0.8, c[1] + r * 1.4], el, 0.07 * k / b.ppp, BODY);
            b.line(el, pc, 0.06 * k / b.ppp, BODY);
            // the phone, its screen showing the lit sanctuary
            let (pw, ph) = (0.04 * pk, 0.075 * pk);
            b.p.line(
                [pc[0], pc[1] - ph],
                [pc[0], pc[1] + ph],
                pw + w,
                0.8,
                [INK, 0.0, 0.0, 1.0],
            );
            b.p.line(
                [pc[0], pc[1] - ph * 0.8],
                [pc[0], pc[1] + ph * 0.8],
                pw * 0.82,
                0.8,
                [0.75, 0.0, 0.0, 1.0],
            );
            b.light(
                [pc[0], pc[1] - ph * 0.8],
                [pc[0], pc[1] + ph * 0.8],
                pw * 0.82,
                1.0,
                0.0,
                0.18 + 0.5 * light,
            );
            b.light(pc, pc, pw * 3.0, pw * 3.0, 0.0, 0.04 + 0.06 * light);
            if let Some((who, f)) = flash.filter(|(w, _)| *w == i) {
                let _ = who;
                b.light(pc, pc, pw * 1.4, pw, 0.0, f);
                b.light(pc, pc, pw * 9.0, pw * 9.0, 0.0, 0.35 * f);
            }
        }
    }
}

/// Which phone is nearest a point on the screen (for a tap's flash).
pub fn nearest_phone(v: &View, t: f64, at: [f64; 2]) -> usize {
    let mut best = (f64::MAX, 1);
    for (i, p) in PEOPLE.iter().enumerate().filter(|(_, p)| p.phone) {
        let q = v.at(phone(p, t));
        let d = (q[0] as f64 - at[0]).hypot(q[1] as f64 - at[1]);
        if d < best.0 {
            best = (d, i);
        }
    }
    best.1
}

/// A little random sway of the whole cel against the background: the cels were laid on by hand under a
/// camera stand the brothers built themselves, so a cel sits a pixel or two differently each drawing.
pub fn slip(drawing: i64, ppp: f64) -> [f32; 2] {
    let mut r = Rng::new(drawing as u64 ^ 0xCE1);
    [r.signed() * 0.6 * ppp as f32, r.signed() * 0.5 * ppp as f32]
}
