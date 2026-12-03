//! The crowd in the passage: the backs of the people ahead of us, come in the dark before dawn to see the
//! sun reach the gods, some holding up their phones. Each is a cel: a flat dark tone inked round, shifting
//! from foot to foot. They keep to the sides, leaving the middle to the light; where the beam reaches one of
//! them it lights their back and rims their edge (a lighter tone painted on the cel, and the burn-in over it).
//! Their phones stand in the light's way, and throw their shadows on the gods.

use crate::brush::{Brush, Rng};
use crate::sun::{self, Ball, Beam};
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

/// The people ahead of us, the farthest first (so the nearer are painted over them): two either side of the
/// passage, the middle left clear for the light.
pub const PEOPLE: [Person; 4] = [
    person(0.66, 51.2, 1.6, 1, true, 1.7),
    person(-0.7, 50.6, 1.66, 0, true, 4.1),
    person(-0.42, 49.4, 1.52, 2, false, 2.6),
    person(0.42, 49.0, 1.64, 0, true, 5.3),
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
/// `sun` is the beam and whether the inner doorways frame it, for the light on their backs. One person at a
/// time (`who`), each in a render of its own: a render lays its light after all its paint, so a farther
/// person's rim would otherwise shine through the nearer one painted over them.
pub fn paint(
    b: &mut Brush,
    v: &View,
    t: f64,
    light: f32,
    who: usize,
    flash: Option<f32>,
    sun: (&Beam, bool),
) {
    if let Some(p) = PEOPLE.get(who) {
        let h = head(p, t);
        let k = v.scale(h[2]) as f32;
        let c = v.at(h);
        let r = 0.11 * k;
        // the shoulders and back: a cel, flat tone inside an inked line, falling off the bottom of the screen
        let w = (1.6 * b.ppp).max(1.0);
        let at = |dx: f64, dy: f64| v.at([h[0] + dx, h[1] + dy, h[2]]);
        let body = [
            at(-0.05, -0.14),
            at(-0.14, -0.18),
            at(-0.2, -0.24),
            at(-0.23, -0.36),
            at(-0.24, -0.8),
            at(-0.26, -3.0),
            at(0.26, -3.0),
            at(0.24, -0.8),
            at(0.23, -0.36),
            at(0.2, -0.24),
            at(0.14, -0.18),
            at(0.05, -0.14),
        ];
        b.fill(&body, BODY + 0.03, BODY - 0.02, 3.0);
        b.polyline(&body, 1.6, INK);
        head_of(b, c, r, w, p.kind);
        rim(b, v, h, &body, sun);
        if p.phone {
            let q = phone(p, t);
            let pc = v.at(q);
            let pk = v.scale(q[2]) as f32;
            // the arm up to it
            let el = v.at([h[0] + 0.2, h[1] - 0.1, h[2] + 0.15]);
            b.line([c[0] + r * 0.8, c[1] + r * 1.4], el, 0.07 * k / b.ppp, BODY);
            b.line(el, pc, 0.06 * k / b.ppp, BODY);
            // the phone, its screen showing the lit sanctuary
            let (pw, ph) = (0.03 * pk, 0.058 * pk);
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
            if let Some(f) = flash {
                b.light(pc, pc, pw * 1.4, pw, 0.0, f);
                b.light(pc, pc, pw * 9.0, pw * 9.0, 0.0, 0.35 * f);
            }
        }
    }
}

/// The back of a head at `c`, `r` px round, inked `w` px: hair, a scarf or a cap.
fn head_of(b: &mut Brush, c: [f32; 2], r: f32, w: f32, kind: u8) {
    // the neck and the head
    b.dot([c[0], c[1] + r * 0.9], r * 0.55, BODY);
    b.dot(c, r + w, INK);
    b.dot(c, r, BODY);
    match kind {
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
        // a cap seen from behind: its crown, a darker dome over the top of the head
        2 => {
            b.dot([c[0], c[1] - r * 0.3], r * 0.9, BODY - 0.1);
            b.dot([c[0], c[1] - r * 0.3], r * 0.2, BODY + 0.05);
        }
        // hair, and the ears either side
        _ => {
            b.dot([c[0], c[1] - r * 0.2], r * 0.9, BODY - 0.06);
            for s in [-1.0, 1.0] {
                b.dot([c[0] + s * r * 0.98, c[1] + r * 0.15], r * 0.22, BODY);
            }
        }
    }
}

/// The sun on a person's back: how lit the left and right of their shoulders are, a lighter tone painted on
/// the cel along the lit edge, and the burn-in over their back.
fn rim(b: &mut Brush, v: &View, h: [f64; 3], body: &[[f32; 2]; 12], sun: (&Beam, bool)) {
    let (beam, doors) = sun;
    if beam.power <= 0.0 {
        return;
    }
    let at = |dx: f64, dy: f64| [h[0] + dx, h[1] + dy, h[2] - 0.15];
    let lit =
        |dx: f64, dy: f64| (sun::light_through(at(dx, dy), beam, &[], doors) * beam.power) as f32;
    let (l, r) = (lit(-0.18, -0.3), lit(0.18, -0.3));
    let (mid, top) = (lit(0.0, -0.5), lit(0.0, 0.0));
    if l.max(r).max(mid).max(top) < 0.02 {
        return;
    }
    let k = v.scale(h[2]) as f32;
    let c = v.at(h);
    // the back, washed with the second exposure where it stands in the sun
    b.light(c, c, 0.1 * k, 0.06 * k, 0.6 * top, 0.0);
    b.light(
        v.at(at(-0.1, -0.5)),
        v.at(at(0.1, -0.5)),
        0.16 * k,
        0.12 * k,
        0.5 * mid,
        0.0,
    );
    // the rim: the edge on the brighter side, inside the ink
    let (side, amt) = if r >= l { (1.0, r) } else { (-1.0, l) };
    let inset = 2.5 * b.ppp * -side as f32;
    let edge: Vec<[f32; 2]> = if side > 0.0 {
        &body[6..12]
    } else {
        &body[0..6]
    }
    .iter()
    .map(|q| [q[0] + inset, q[1]])
    .collect();
    let tone = BODY + 0.4 * amt;
    for s in edge.windows(2) {
        b.line(s[0], s[1], 2.2, tone);
        b.light(s[0], s[1], 2.0 * b.ppp, 1.5 * b.ppp, amt, 0.0);
    }
    let rh = 0.11 * k;
    for j in 0..6 {
        let a0 = (-70.0 + j as f32 * 23.0).to_radians();
        let a1 = (-70.0 + (j + 1) as f32 * 23.0).to_radians();
        let p0 = [
            c[0] + side as f32 * (rh - 2.0 * b.ppp) * a0.cos(),
            c[1] + (rh - 2.0 * b.ppp) * a0.sin(),
        ];
        let p1 = [
            c[0] + side as f32 * (rh - 2.0 * b.ppp) * a1.cos(),
            c[1] + (rh - 2.0 * b.ppp) * a1.sin(),
        ];
        b.line(p0, p1, 2.2, BODY + 0.4 * top.max(amt * 0.7));
        b.light(p0, p1, 2.0 * b.ppp, 1.5 * b.ppp, top.max(amt * 0.7), 0.0);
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
