//! The paint, as Carmen D'Avino painted Pianissimo (New York, 1963): a real piano, white keys, shot a frame
//! at a time, "with meticulous painting done between shots"; "As each key hits a note it acquires a color as
//! well, until the whole keyboard looks like a Mediterranean awning", and "The colors grow and move" (Time,
//! 1964). Here the pan's dents are the keys. Every note struck gets a dab of its colour where the stick
//! landed and, round the dent, another stripe of the awning; between shots the painter goes on: the dabs
//! spread, specks creep out over the steel and off the rim, the stripes turn a little, and each is laid
//! again by hand for every drawing, so its edge is never twice the same.
//!
//! Every mark is laid with a brush, not a compass: a stripe is a stroke the brush pulls round its dent, heavy
//! where it starts and dry at its tail, never a closed ring; a hard blow's dab runs, the wet enamel creeping
//! downhill into the pan's bowl. Paint is kept as a list of marks (`Mark`), drawn afresh at each drawing; it
//! dries duller within half a minute and is painted over soon after, so the face keeps changing and the newest
//! notes are always the brightest. Paint soaks into the steel as it dries (thinner, the hammered grain showing
//! through), and a dent keeps only its newest two coats: a third laid over them sends the oldest going, so the
//! face is always more steel than paint.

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
    /// a stripe of the awning, brushed round its dent's centre: radius and width (face units), where the
    /// stroke starts (radians) and how far round it goes
    Stripe {
        r: f64,
        w: f64,
        from: f64,
        sweep: f64,
    },
    /// a run of wet paint from a hard blow's dab, creeping downhill toward the bowl's centre
    Run { len: f64 },
    /// a speck, creeping (its velocity, face units a second)
    Speck { v: [f64; 2] },
    /// a stray grey drip: a drop that landed on no stick
    Drip,
    /// the stick's rubber skidding on bare steel: a short streak along `dir`
    Smear { dir: [f64; 2] },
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
/// How long paint lasts before it is painted over (s), how long it takes to go, and how long it takes to dry.
const LIFE: f64 = 7.5;
const GOING: f64 = 4.0;
const DRYING: f64 = 7.0;
/// The coats a dent keeps (dabs and stripes each): a newer one sends the oldest going.
const KEPT: usize = 2;

pub struct Coat {
    pub marks: Vec<Mark>,
    /// coats on each dent so far (its next stripe)
    coats: [u32; crate::pan::COUNT],
    rng: Rng,
    /// when the paint was last wiped off for a round: paint older than that goes within `WIPE` seconds
    wiped: f64,
}

/// How long the wipe at a round's start takes (s).
const WIPE: f64 = 0.8;

impl Default for Coat {
    fn default() -> Coat {
        Coat {
            marks: Vec::with_capacity(MOST + 16),
            coats: [0; crate::pan::COUNT],
            rng: Rng(0x5EED_D0A7),
            wiped: -1e9,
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

    /// A new coat on dent `dent` at `t`: past its newest `KEPT` dabs and stripes, the older paint there starts
    /// going now (soaked into the steel), so coats never stack.
    fn soak(&mut self, dent: usize, t: f64) {
        let (mut dabs, mut stripes) = (0, 0);
        for m in self.marks.iter_mut().rev() {
            if m.dent != Some(dent) || t - m.born >= m.life {
                continue;
            }
            let n = match m.shape {
                Shape::Dab => &mut dabs,
                Shape::Stripe { .. } => &mut stripes,
                _ => continue,
            };
            *n += 1;
            if *n > KEPT {
                m.life = (t - m.born).max(0.0);
            }
        }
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
        self.soak(dent, t);
        let seed = (self.rng.unit() * 1e12) as u64;
        let size = n.wide * (0.28 + 0.22 * vel);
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
            // the awning: stripes from the groove inward, the note's colour and its neighbour round the
            // fifths' in turn (a chord's colours), each a brush stroke pulled part way round
            let band = (k % 4) as f64;
            let r = n.wide * (0.86 - 0.17 * band);
            let col = if k.is_multiple_of(2) {
                colour
            } else {
                neighbour(colour)
            };
            let from = self.rng.unit() * TAU;
            let sweep = TAU * (0.45 + 0.4 * self.rng.unit()) * (0.8 + 0.3 * vel);
            self.push(Mark {
                at: n.at,
                r,
                colour: col,
                born: t,
                shape: Shape::Stripe {
                    r,
                    w: n.wide * (0.09 + 0.06 * vel),
                    from,
                    sweep,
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
        self.throw(n, dent, at, size, colour, vel, t);
    }

    /// What a blow throws: a hard one's dab runs downhill, and specks fly off to creep over the steel.
    #[allow(clippy::too_many_arguments)] // the blow's dent, where, its dab's size, colour, how hard and when
    fn throw(
        &mut self,
        n: &Note,
        dent: usize,
        at: [f64; 2],
        size: f64,
        colour: [f32; 3],
        vel: f64,
        t: f64,
    ) {
        // a hard blow's dab runs: downhill, toward the bowl's centre
        if vel > 0.6 {
            let s = (self.rng.unit() * 1e12) as u64;
            let len = n.wide * (0.5 + 0.6 * self.rng.unit());
            self.push(Mark {
                at,
                r: size * 0.32,
                colour,
                born: t,
                shape: Shape::Run { len },
                seed: s,
                dent: Some(dent),
                life: LIFE,
            });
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

    /// A dead stroke on the steel between notes: the stick's rubber skids on the bare steel and leaves a short
    /// grey smear along its skid, which wipes off within a second.
    pub fn scuff(&mut self, at: [f64; 2], t: f64) {
        let s = (self.rng.unit() * 1e12) as u64;
        let a = self.rng.unit() * TAU;
        self.push(Mark {
            at,
            r: 0.01,
            colour: [0.46, 0.44, 0.42],
            born: t,
            shape: Shape::Smear {
                dir: [a.cos(), a.sin()],
            },
            seed: s,
            dent: None,
            life: 0.5,
        });
    }

    /// A Panorama round begins: the free play's paint is wiped off within a second, so the round's drops fall
    /// on bare steel.
    pub fn wipe(&mut self, t: f64) {
        self.wiped = t;
        for m in self.marks.iter_mut() {
            m.life = m.life.min((t - m.born).max(0.0));
        }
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
            // a smear of rubber wipes off in half a second; paint takes its seconds to go
            let least = if matches!(m.shape, Shape::Smear { .. }) {
                0.5
            } else {
                1.5
            };
            let mut fade =
                (1.0 - (age - m.life) / GOING.min(m.life).max(least)).clamp(0.0, 1.0) as f32;
            if m.born < self.wiped {
                fade *= (1.0 - (t - self.wiped) / WIPE).clamp(0.0, 1.0) as f32;
            }
            if fade <= 0.0 {
                continue;
            }
            let mut r = Rng(m.seed ^ d.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xABCD);
            r.unit();
            // soaking in as it dries: the enamel thins and the steel's grain shows through
            let soak = 1.0 - 0.45 * (age / DRYING).clamp(0.0, 1.0) as f32;
            let c = dried(m.colour, age, 0.94 * fade * soak);
            match m.shape {
                Shape::Dab | Shape::Drip => dab(p, m, &mut r, age, fade, c, px, scale),
                Shape::Stripe {
                    r: sr,
                    w,
                    from,
                    sweep,
                } => {
                    let centre = m.dent.map(|i| notes[i].at).unwrap_or(m.at);
                    stripe(
                        p,
                        &mut r,
                        px(centre),
                        sr * scale,
                        w * scale,
                        from,
                        sweep,
                        age,
                        c,
                    );
                }
                Shape::Run { len } => {
                    // the run lengthens over its first seconds, slowing as the enamel skins
                    let go = len * (1.0 - (-age / 2.5).exp());
                    let l = (m.at[0] * m.at[0] + m.at[1] * m.at[1]).sqrt().max(1e-3);
                    let dir = [-m.at[0] / l, -m.at[1] / l];
                    let steps = 6;
                    let mut last = px(m.at);
                    for k in 1..=steps {
                        let u = k as f64 / steps as f64;
                        let wob = 0.12 * go * r.signed();
                        let q = px([
                            m.at[0] + dir[0] * go * u - dir[1] * wob,
                            m.at[1] + dir[1] * go * u + dir[0] * wob,
                        ]);
                        let w = (m.r * scale * (1.0 - 0.55 * u)) as f32;
                        p.line(last, q, w.max(0.6), 1.2, c);
                        last = q;
                    }
                    // the drop at its foot, where the paint gathers
                    p.disc(last, (m.r * scale * 0.62) as f32, 1.2, c);
                }
                Shape::Smear { dir } => {
                    let a = px(m.at);
                    let l = 0.06 * scale;
                    let b = [a[0] + (dir[0] * l) as f32, a[1] + (dir[1] * l) as f32];
                    p.line(a, b, (m.r * scale) as f32, 1.6, c);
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

/// A paint's colour as it dries: fresh enamel full and bright, dry paint duller and a little darker, so the
/// newest notes always lead.
fn dried(c: [f32; 3], age: f64, alpha: f32) -> [f32; 4] {
    let k = (age / DRYING).clamp(0.0, 1.0) as f32 * 0.55;
    let l = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
    let f = |x: f32| (x + (l - x) * k * 0.7) * (1.0 - 0.3 * k);
    [f(c[0]), f(c[1]), f(c[2]), alpha]
}

/// The colour next round the fifths from `c` (a paint of `PAINTS`): the awning's other stripe.
fn neighbour(c: [f32; 3]) -> [f32; 3] {
    let k = crate::pan::PAINTS.iter().position(|p| *p == c).unwrap_or(0);
    crate::pan::PAINTS[(k + 1) % 12]
}

/// A dab: worked outward over its first second, its edge lobed by hand, wet enamel holding the bulb.
#[allow(clippy::too_many_arguments)] // a dab is laid from its mark, the hand's stream, its age and fade, colour and place
fn dab(
    p: &mut Painter,
    m: &Mark,
    r: &mut Rng,
    age: f64,
    fade: f32,
    c: [f32; 4],
    px: &dyn Fn([f64; 2]) -> [f32; 2],
    scale: f64,
) {
    let grow = if m.dent.is_some() {
        1.0 - (-age / 0.35).exp() * 0.25
    } else {
        1.0
    };
    let creep = 1.0 + 0.2 * (age / 20.0).min(1.0);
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
    let wet = (-age / 6.0).exp() as f32;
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

/// A stripe: one brush stroke pulled round a dent (`at`, radius `sr` and width `w` in pixels), the brush
/// travelling over its first third of a second, loaded where it starts and dry at its tail, where the bristles
/// part into streaks; the hand lays it a little differently each drawing.
#[allow(clippy::too_many_arguments)] // a stroke is its hand, its centre, radius, width, where it starts, how far, its age and colour
fn stripe(
    p: &mut Painter,
    r: &mut Rng,
    at: [f32; 2],
    sr: f64,
    w: f64,
    from: f64,
    sweep: f64,
    age: f64,
    c: [f32; 4],
) {
    let reach = sweep * (1.0 - (-age / 0.12).exp());
    let steps = ((reach / 0.22).ceil() as usize).clamp(2, 28);
    let pt = |a: f64, rad: f64| {
        [
            at[0] + (rad * a.cos()) as f32,
            at[1] + (rad * a.sin()) as f32,
        ]
    };
    let mut last = pt(from, sr);
    for k in 1..=steps {
        let u = k as f64 / steps as f64;
        let a = from + reach * u;
        // the brush's pressure: full from the start, lifting over the tail
        let press = (1.0 - (u - 0.55).max(0.0) / 0.45 * 0.8) * (0.85 + 0.15 * r.signed());
        let rad = sr * (1.0 + 0.04 * r.signed());
        let q = pt(a, rad);
        let dry = u > 0.7 && r.unit() < 0.35;
        if !dry {
            p.line(last, q, (0.5 * w * press).max(0.5) as f32, 1.1, c);
        }
        // the bristles' streaks: two hairlines either side, where the load thins
        if u > 0.45 {
            for side in [-1.0, 1.0] {
                let off = side * w * 0.38 * press;
                let a0 = pt(a - reach / steps as f64, sr + off);
                let a1 = pt(a, sr + off);
                p.line(
                    a0,
                    a1,
                    (0.09 * w).max(0.4) as f32,
                    0.8,
                    [c[0], c[1], c[2], c[3] * 0.8],
                );
            }
        }
        last = q;
    }
}
