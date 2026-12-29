//! The paint, as Carmen D'Avino painted Pianissimo (New York, 1963): a real piano, white keys, shot a frame
//! at a time, "with meticulous painting done between shots"; "As each key hits a note it acquires a color as
//! well, until the whole keyboard looks like a Mediterranean awning", and "The colors grow and move" (Time,
//! 1964). Here the pan's dents are the keys. Every note struck gets a dab of its colour where the stick
//! landed and, round the dent, another stripe of the awning; between shots the painter goes on: the dabs
//! spread, specks creep out over the steel and off the rim, the stripes turn a little, and each is laid
//! again by hand for every drawing, so its edge is never twice the same.
//!
//! Paint is kept as a list of marks (`Mark`), drawn afresh at each drawing; old paint dries and is painted
//! over (it fades after a minute), so the pan never chokes.

use crate::pan::Note;
use std::f64::consts::TAU;
use toy_kit::paint::Painter;

/// A small deterministic random stream (no allocation, no global state).
#[derive(Clone, Copy)]
pub struct Rng(pub u64);

impl Rng {
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// a dab where the stick landed, spreading as it's worked
    Dab,
    /// a stripe of the awning round its dent's centre: radius and width (face units)
    Stripe { r: f64, w: f64 },
    /// a speck, creeping (its velocity, face units a second)
    Speck { v: [f64; 2] },
    /// a stray grey drip: a drop that landed on no stick
    Drip,
}

#[derive(Clone, Copy, Debug)]
pub struct Mark {
    /// where (face units), its size, its colour
    pub at: [f64; 2],
    pub r: f64,
    pub colour: [f32; 3],
    pub born: f64,
    pub shape: Shape,
    pub seed: u64,
    /// the dent it's in (for the stripes' turning), or none
    pub dent: Option<usize>,
    /// how long it lasts before it is painted over (s)
    pub life: f64,
}

/// The most marks kept: past this the oldest is painted over.
pub const MOST: usize = 900;
/// How long paint lasts before it is painted over (s), and how long it takes to go.
const LIFE: f64 = 70.0;
const GOING: f64 = 15.0;

pub struct Coat {
    pub marks: Vec<Mark>,
    /// coats on each dent so far (its next stripe)
    coats: [u32; crate::pan::COUNT],
    rng: Rng,
}

impl Default for Coat {
    fn default() -> Coat {
        Coat {
            marks: Vec::with_capacity(MOST + 16),
            coats: [0; crate::pan::COUNT],
            rng: Rng(0x5EED_D0A7),
        }
    }
}

impl Coat {
    fn push(&mut self, m: Mark) {
        if self.marks.len() >= MOST {
            self.marks.remove(0);
        }
        self.marks.push(m);
    }

    /// A note struck: a dab where it landed and the dent's next stripe; `tuned` says how it rings, and the
    /// paint answers: tuned, an even stripe; untuned, a splatter.
    #[allow(clippy::too_many_arguments)] // a stroke is what it is: the dent, where, its colour, how hard, when and how tuned
    pub fn strike(
        &mut self,
        n: &Note,
        dent: usize,
        at: [f64; 2],
        colour: [f32; 3],
        vel: f64,
        t: f64,
        tuned: bool,
    ) {
        let seed = (self.rng.unit() * 1e12) as u64;
        let size = n.wide * (0.38 + 0.3 * vel);
        self.push(Mark {
            at,
            r: size,
            colour,
            born: t,
            shape: Shape::Dab,
            seed,
            dent: Some(dent),
            life: LIFE,
        });
        let k = self.coats[dent];
        self.coats[dent] += 1;
        if tuned {
            // the awning: stripes from the groove inward, the note's colour and white in turn
            let band = (k % 5) as f64;
            let r = n.wide * (0.92 - 0.17 * band);
            let col = if k.is_multiple_of(2) {
                colour
            } else {
                [0.97, 0.95, 0.9]
            };
            self.push(Mark {
                at: n.at,
                r,
                colour: col,
                born: t,
                shape: Shape::Stripe {
                    r,
                    w: n.wide * 0.11,
                },
                seed,
                dent: Some(dent),
                life: LIFE,
            });
        } else {
            // untuned, the paint goes on any old how
            for _ in 0..5 {
                let a = self.rng.unit() * TAU;
                let d = n.wide * (0.3 + 0.9 * self.rng.unit());
                let r = n.wide * (0.14 + 0.2 * self.rng.unit());
                let s = (self.rng.unit() * 1e12) as u64;
                self.push(Mark {
                    at: [at[0] + d * a.cos(), at[1] + d * a.sin()],
                    r,
                    colour,
                    born: t,
                    shape: Shape::Dab,
                    seed: s,
                    dent: Some(dent),
                    life: LIFE,
                });
            }
        }
        // and specks thrown off, to creep away over the steel
        let throws = if vel > 0.55 { 2 } else { 1 };
        for _ in 0..throws {
            let a = self.rng.unit() * TAU;
            let sp = 0.006 + 0.012 * self.rng.unit();
            let s = (self.rng.unit() * 1e12) as u64;
            let r = n.wide * (0.05 + 0.05 * self.rng.unit());
            self.push(Mark {
                at,
                r,
                colour,
                born: t,
                shape: Shape::Speck {
                    v: [sp * a.cos(), sp * a.sin()],
                },
                seed: s,
                dent: None,
                life: LIFE,
            });
        }
    }

    /// A note ringing along with another: a speck of its own colour, small.
    pub fn along(&mut self, n: &Note, dent: usize, colour: [f32; 3], t: f64) {
        let a = self.rng.unit() * TAU;
        let d = n.wide * 0.4 * self.rng.unit();
        let s = (self.rng.unit() * 1e12) as u64;
        self.push(Mark {
            at: [n.at[0] + d * a.cos(), n.at[1] + d * a.sin()],
            r: n.wide * 0.07,
            colour,
            born: t,
            shape: Shape::Speck { v: [0.0, 0.0] },
            seed: s,
            dent: Some(dent),
            life: 5.0,
        });
    }

    /// A drop of the round's paint that no stick met: a grey drip where it fell.
    pub fn drip(&mut self, n: &Note, t: f64) {
        let s = (self.rng.unit() * 1e12) as u64;
        let a = self.rng.unit() * TAU;
        let d = n.wide * 0.3 * self.rng.unit();
        self.push(Mark {
            at: [n.at[0] + d * a.cos(), n.at[1] + d * a.sin()],
            r: n.wide * 0.2,
            colour: [0.42, 0.42, 0.44],
            born: t,
            shape: Shape::Drip,
            seed: s,
            dent: None,
            life: LIFE,
        });
    }

    /// A dead stroke on the steel between notes: the rubber's dark scuff.
    pub fn scuff(&mut self, at: [f64; 2], t: f64) {
        let s = (self.rng.unit() * 1e12) as u64;
        self.push(Mark {
            at,
            r: 0.03,
            colour: [0.16, 0.15, 0.15],
            born: t,
            shape: Shape::Drip,
            seed: s,
            dent: None,
            life: 20.0,
        });
    }

    /// Paint on the floor (a finger off the pan): a splash where it fell.
    pub fn floor(&mut self, at: [f64; 2], colour: [f32; 3], t: f64) {
        for k in 0..3 {
            let s = (self.rng.unit() * 1e12) as u64;
            let a = self.rng.unit() * TAU;
            let d = if k == 0 {
                0.0
            } else {
                0.04 + 0.05 * self.rng.unit()
            };
            self.push(Mark {
                at: [at[0] + d * a.cos(), at[1] + d * a.sin()],
                r: if k == 0 { 0.075 } else { 0.022 },
                colour,
                born: t,
                shape: Shape::Dab,
                seed: s,
                dent: None,
                life: LIFE,
            });
        }
    }

    /// Paint past its life goes.
    pub fn dry(&mut self, t: f64) {
        self.marks
            .retain(|m| t - m.born < LIFE + GOING && t >= m.born - 1.0);
    }

    /// Lays every mark for the drawing `d` at time `t` (the painter's hand: each mark laid again, a little
    /// different), into face→pixel `px`.
    pub fn draw(
        &self,
        p: &mut Painter,
        t: f64,
        d: u64,
        px: &dyn Fn([f64; 2]) -> [f32; 2],
        scale: f64,
        notes: &[Note],
    ) {
        for m in &self.marks {
            let age = (t - m.born).max(0.0);
            let fade = (1.0 - (age - m.life) / GOING.min(m.life)).clamp(0.0, 1.0) as f32;
            if fade <= 0.0 {
                continue;
            }
            let mut r = Rng(m.seed ^ d.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xABCD);
            r.unit();
            let c = [m.colour[0], m.colour[1], m.colour[2], 0.94 * fade];
            match m.shape {
                Shape::Dab | Shape::Drip => {
                    // a dab is worked outward over its first second, then creeps a little
                    let grow = if m.dent.is_some() {
                        1.0 - (-age / 0.35).exp() * 0.25
                    } else {
                        1.0
                    };
                    let creep = 1.0 + 0.25 * (age / 30.0).min(1.0);
                    let rr = m.r * grow * creep * scale;
                    let at = px(m.at);
                    // enamel pools at its edge, darker
                    let edge = [c[0] * 0.62, c[1] * 0.62, c[2] * 0.62, c[3]];
                    p.disc(at, (rr * 1.06) as f32, 1.2, edge);
                    p.disc(at, rr as f32, 1.4, c);
                    // its edge, laid by hand: lobes that differ each drawing
                    for _ in 0..3 {
                        let a = r.unit() * TAU;
                        let off = rr * (0.45 + 0.25 * r.unit());
                        let q = [
                            at[0] + (off * a.cos()) as f32,
                            at[1] + (off * a.sin()) as f32,
                        ];
                        p.disc(q, (rr * (0.45 + 0.2 * r.unit())) as f32, 1.4, c);
                    }
                    // wet paint holds the bulb's light, dulling as it dries
                    let wet = (-age / 25.0).exp() as f32;
                    if wet > 0.05 && rr > 3.0 {
                        let g = [at[0] - (rr * 0.38) as f32, at[1] - (rr * 0.42) as f32];
                        p.disc(
                            g,
                            (rr * 0.16) as f32,
                            (rr * 0.08) as f32,
                            [1.0, 0.97, 0.9, 0.55 * wet * fade],
                        );
                    }
                }
                Shape::Stripe { r: sr, w } => {
                    // the stripe turns slowly round its dent: drawn as a ring with a few lumps on it
                    let centre = m.dent.map(|i| notes[i].at).unwrap_or(m.at);
                    let at = px(centre);
                    let grow = 1.0 - (-age / 0.25).exp();
                    let width = (w * grow * scale).max(0.5);
                    p.ring(at, (sr * scale) as f32, width as f32, 1.3, c);
                    let spin = age * 0.15 + (m.seed % 628) as f64 * 0.01;
                    for k in 0..3 {
                        let a = spin + k as f64 * TAU / 3.0 + r.signed() * 0.05;
                        let q = [
                            at[0] + (sr * scale * a.cos()) as f32,
                            at[1] + (sr * scale * a.sin()) as f32,
                        ];
                        p.disc(q, (width * (0.75 + 0.2 * r.unit())) as f32, 1.3, c);
                    }
                }
                Shape::Speck { v } => {
                    // creeping away, slower as it dries
                    let go = 8.0 * (1.0 - (-age / 8.0).exp());
                    let at = [m.at[0] + v[0] * go * 8.0, m.at[1] + v[1] * go * 8.0];
                    let q = px(at);
                    let rr = m.r * scale * (1.0 + 0.1 * r.signed());
                    p.disc(q, rr as f32, 1.3, c);
                }
            }
        }
    }
}
