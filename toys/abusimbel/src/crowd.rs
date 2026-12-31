//! The crowd in the passage: the backs of the people ahead of us, come in the dark before dawn to see the
//! sun reach the gods, some holding up their phones. Each is a cel: a flat dark tone inked round, shifting
//! from foot to foot. They keep to the sides, leaving the middle to the light; where the beam reaches one of
//! them it lights their back and rims their edge (a lighter tone painted on the cel, and the burn-in over it).
//! Their phones stand in the light's way, and throw their shadows on the gods.

use crate::brush::{Brush, Rng};
use crate::ink;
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
    person(-0.6, 50.6, 1.66, 0, true, 4.1),
    person(-0.36, 49.4, 1.66, 2, false, 2.6),
    person(0.36, 49.0, 1.7, 0, true, 5.3),
];

const BODY: f32 = 0.3;
use crate::ink::INK;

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
    // held up, and bobbing on the beat
    let beat = (t * crate::sound::TEMPO / 60.0 * std::f64::consts::TAU + p.phase).sin() * 0.03;
    [h[0] + 0.12 + wave, h[1] + 0.3 + beat, h[2] + 0.35]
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
        let r = 0.085 * k;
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
        let side = if p.x > 0.0 { -1.0 } else { 1.0 };
        let swing = (t * crate::sound::TEMPO / 60.0 * std::f64::consts::PI + p.phase).sin() as f32;
        head_of(b, c, r, w, p.kind, side, swing);
        rim(b, v, h, &body, sun);
        if p.phone {
            let q = phone(p, t);
            let pc = v.at(q);
            let pk = v.scale(q[2]) as f32;
            // the arm up to it
            // a hose arm, bowed at the elbow
            let el = v.at([h[0] + 0.24, h[1] - 0.06, h[2] + 0.15]);
            let sh = [c[0] + r * 0.9, c[1] + r * 1.9];
            let aw = 0.06 * k;
            for (a, e) in [(sh, el), (el, pc)] {
                b.p.line(a, e, aw * 0.5 + w, 0.8, [INK, 0.0, 0.0, 1.0]);
            }
            for (a, e) in [(sh, el), (el, pc)] {
                b.p.line(a, e, aw * 0.5, 0.8, [BODY + 0.04, 0.0, 0.0, 1.0]);
            }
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

/// A head at `c`, `r` px round, inked `w` px, turned in profile toward `side` (-1 left, 1 right), seen
/// from a little behind: an egg of a skull, a bulb of a nose and a chin toward `side`, an eye, the ear,
/// and over the back of it black hair, a scarf, or a fez whose tassel swings (`swing`, -1..1) on the beat.
fn head_of(b: &mut Brush, c: [f32; 2], r: f32, w: f32, kind: u8, side: f32, swing: f32) {
    let skin = BODY + 0.07;
    // a point in the head's own frame: x toward the face, y down, in head radii
    let at = |x: f32, y: f32| [c[0] + side * x * r, c[1] + y * r];
    let neck = [at(0.08, 0.6), at(0.0, 1.4)];
    b.p.line(neck[0], neck[1], r * 0.4 + w, 0.8, [INK, 0.0, 0.0, 1.0]);
    b.p.line(neck[0], neck[1], r * 0.4, 0.8, [skin - 0.03, 0.0, 0.0, 1.0]);
    let skull = ink::oval(at(-0.06, 0.0), r * 1.04, r * 0.95, side * 0.3, 24);
    let parts = [(at(1.0, 0.16), 0.3), (at(0.62, 0.64), 0.34)];
    for (q, rr) in parts {
        b.dot(q, rr * r + w, INK);
    }
    ink::outline(b, &skull, 2.4);
    b.fill(&skull, skin, skin - 0.03, 2.0);
    for (q, rr) in parts {
        b.dot(q, rr * r, skin);
    }
    // the eye, and the brow over it
    b.dot(at(0.66, -0.06), r * 0.08, INK);
    b.line(at(0.5, -0.26), at(0.8, -0.24), 1.4, INK);
    let local =
        |pts: &[[f32; 2]]| -> Vec<[f32; 2]> { pts.iter().map(|q| at(q[0], q[1])).collect() };
    match kind {
        // a scarf: a hood over the back and the top of the head, the face looking out of it
        1 => {
            let hood = local(&[
                [0.5, -1.0],
                [-0.2, -1.12],
                [-0.95, -0.7],
                [-1.15, 0.1],
                [-1.0, 1.0],
                [-0.3, 1.6],
                [0.2, 1.5],
                [0.1, 0.9],
                [-0.15, 0.4],
                [-0.05, -0.3],
                [0.35, -0.62],
            ]);
            ink::shape(b, &hood, BODY + 0.16, 0.06, 2.4);
            // its folds
            b.line(at(-0.6, -0.6), at(-0.75, 0.6), 1.2, INK);
            b.line(at(-0.25, -0.75), at(-0.4, 0.2), 1.2, INK);
            return;
        }
        // the back of a fez, as the cartoon's own hero wore: a red-dark cone, lit down one side, its
        // tassel hanging behind and swinging
        2 => {
            let hair = local(&[
                [-0.3, -0.7],
                [-0.95, -0.4],
                [-1.02, 0.2],
                [-0.8, 0.55],
                [-0.5, 0.45],
                [-0.3, 0.0],
            ]);
            ink::solid(b, &hair);
            let fez = local(&[[-0.72, -0.5], [0.62, -0.62], [0.44, -1.6], [-0.5, -1.52]]);
            ink::shape(b, &fez, 0.17, 0.04, 2.6);
            b.fill(
                &local(&[[0.3, -0.6], [0.55, -0.62], [0.4, -1.55], [0.2, -1.55]]),
                0.32,
                0.28,
                1.5,
            );
            let top = at(-0.05, -1.56);
            let end = at(-0.95 - 0.3 * swing, -0.75 + 0.15 * swing.abs());
            let mid = at(-0.6, -1.5);
            ink::taper(b, &ink::curve(top, mid, end, 6), w * 0.7, w * 0.9, 0.0, INK);
            b.p.line(
                end,
                at(-1.0 - 0.35 * swing, -0.45),
                r * 0.12,
                0.8,
                [INK, 0.0, 0.0, 1.0],
            );
        }
        // black hair over the back and the top of the head
        _ => {
            let hair = local(&[
                [0.5, -0.82],
                [0.0, -1.02],
                [-0.62, -0.88],
                [-1.02, -0.38],
                [-1.06, 0.22],
                [-0.86, 0.6],
                [-0.52, 0.52],
                [-0.36, 0.08],
                [0.02, -0.38],
                [0.48, -0.56],
            ]);
            ink::solid(b, &hair);
        }
    }
    // the ear: a pale C, taller than wide, set on the hair's edge
    let ear = at(-0.2, 0.16);
    let shape = ink::oval(ear, r * 0.2, r * 0.3, 0.0, 14);
    b.fill(&shape, skin + 0.06, skin, 1.0);
    ink::outline(b, &shape, 2.0);
    let arc = ink::curve(at(-0.12, 0.0), at(-0.34, 0.14), at(-0.14, 0.32), 5);
    ink::taper(b, &arc, w * 0.25, w * 0.4, 0.0, INK);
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
    let rh = 0.085 * k;
    for j in 0..3 {
        let a0 = (-95.0 + j as f32 * 18.0).to_radians();
        let a1 = (-95.0 + (j + 1) as f32 * 18.0).to_radians();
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

/// Where person `who`'s phone is on the screen (px).
pub fn phone_at(v: &View, t: f64, who: usize) -> [f32; 2] {
    v.at(phone(&PEOPLE[who.min(PEOPLE.len() - 1)], t))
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
