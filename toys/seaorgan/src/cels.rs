//! The drawings. Zagreb's reduced animation: a new drawing only when something must move, held for three
//! frames of 24 at the least (eight drawings a second), the water's level against each flight drawn in a
//! few set heights, the swells slid across the background between drawings as cut cels are, the little
//! shapes of the sound held still between drawings. `Drawing` is what one drawing shows; `field` lays it
//! out for the scene's fragment (`scene.wgsl`), `paint` lays its small cels on with the painter.

use crate::organ::{chord_of, PER, PIPES, SECTIONS};
use crate::sea::{Sea, FERRY_SECS};
use toy_kit::paint::{pm, Painter};

pub const GRID: [u32; 2] = [64, 4];
/// The heights a flight's water is drawn at: a level is drawn in quarter steps.
const STEP: f64 = 0.25;

/// A shape of sound: rising from a pipe's opening, flat colour, shrinking as it goes.
#[derive(Clone, Copy, Debug)]
pub struct Note {
    pub x: f64,
    pub y: f64,
    pub age: f64,
    pub life: f64,
    /// which of its section's five pipes (0 the lowest)
    pub voice: u8,
    pub chord: u8,
    pub drift: f64,
    pub size: f64,
}

pub const MAX_NOTES: usize = 72;

/// A gull over the town.
#[derive(Clone, Copy, Debug)]
pub struct Gull {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub flap: f64,
}

/// One drawing's state.
#[derive(Clone)]
pub struct Drawing {
    pub n: i64,
    pub cells: Vec<[f32; 4]>,
    pub notes: Vec<Note>,
    pub gulls: Vec<Gull>,
    /// where the three listeners look: -1 left, 0 ahead, 1 right
    pub look: [f32; 3],
}

impl Drawing {
    pub fn new() -> Drawing {
        Drawing {
            n: 0,
            cells: vec![[0.0; 4]; (GRID[0] * GRID[1]) as usize],
            notes: Vec::with_capacity(MAX_NOTES),
            gulls: Vec::with_capacity(4),
            look: [0.0; 3],
        }
    }

    /// Lays the sea out as this drawing shows it.
    pub fn field(&mut self, sea: &Sea, untuned: bool) {
        let w = GRID[0] as usize;
        let c = &mut self.cells;
        c.iter_mut().for_each(|x| *x = [0.0; 4]);
        for s in 0..SECTIONS {
            let lv = sea.section_level(s).clamp(-1.0, 3.0);
            let drawn = (lv / STEP).round() * STEP;
            let sound: f64 = (0..PER)
                .map(|j| sea.wind[s * PER + j].max(0.0))
                .sum::<f64>()
                / 2.5;
            let rise = (0..PER).map(|j| sea.wind[s * PER + j]).fold(0.0, f64::max);
            c[s] = [
                drawn as f32,
                (rise * 1.3).min(1.0) as f32,
                (sound.min(1.0) * 4.0).round() as f32 / 4.0,
                chord_of(s) as f32,
            ];
        }
        c[7] = [self.n as f32 % 97.0, 0.0, f32::from(u8::from(untuned)), 0.0];
        let t = sea.t;
        for (i, s) in sea.swells.iter().take(24).enumerate() {
            let half = s.half(t);
            let spread = if s.kind == 2 {
                (s.w / half).sqrt()
            } else {
                1.0
            };
            c[w + i] = [
                // (its straight line's distance at its middle: the scene adds the bow and bend)
                (s.d0 - s.v * (t - s.born)) as f32,
                s.slope as f32,
                (s.amp * spread) as f32,
                s.bow(t) as f32,
            ];
            c[2 * w + i] = [s.xc as f32, half as f32, f32::from(s.kind), s.bend() as f32];
        }
        for (i, p) in sea.pushes.iter().take(10).enumerate() {
            c[3 * w + i] = [
                p.x as f32,
                p.d as f32,
                p.lift as f32,
                if p.down {
                    1.0 + p.held as f32
                } else {
                    -(p.gone as f32)
                },
            ];
        }
        c[3 * w + 12] = match sea.ferry {
            Some(f) => [((t - f.born) / FERRY_SECS) as f32, f.dir as f32, 0.0, 0.0],
            None => [-1.0, 0.0, 0.0, 0.0],
        };
    }

    /// The small cels: the shapes of the sound, the listeners on the top step, the gulls.
    pub fn paint(&self, p: &mut Painter, size: [f64; 2]) {
        let (w, h) = (size[0], size[1]);
        let unit = (w / 7.0).min(h * 0.08);
        for n in &self.notes {
            let k = (1.0 - n.age / n.life).max(0.0);
            if k <= 0.0 {
                continue;
            }
            let at = [(n.x / 7.0 * w) as f32, (n.y * h) as f32];
            // puffed out of the opening (growing in its first fifth of a second), then fading smaller
            let grow = (n.age / 0.2).min(1.0);
            let r = (n.size * unit * (0.35 + 0.65 * grow) * (0.55 + 0.45 * k)) as f32;
            let col = note_colour(n.chord, n.voice);
            // five pipes, five figures: a disc, a ring, a bar, a dot, a small ring (Klee's alphabet of signs)
            match n.voice {
                0 => p.disc(at, r, 1.0, col),
                1 => p.ring(at, r, r * 0.35, 1.0, col),
                2 => p.line([at[0] - r, at[1]], [at[0] + r, at[1]], r * 0.28, 1.0, col),
                3 => p.disc(at, r * 0.6, 1.0, col),
                _ => p.ring(at, r * 0.7, r * 0.22, 1.0, col),
            }
        }
        self.listeners(p, size, unit);
        for g in &self.gulls {
            let at = [(g.x * w) as f32, (g.y * h) as f32];
            let s = (unit * 0.22) as f32;
            let up = if g.flap.fract() < 0.5 { -0.7 } else { 0.35 };
            let white = pm([0.98, 0.97, 0.95, 1.0]);
            for side in [-1.0f32, 1.0] {
                let tip = [at[0] + side * s * 1.6, at[1] + up * s];
                p.line(at, tip, s * 0.16, 1.0, white);
                p.line(
                    tip,
                    [tip[0] + side * s * 0.4, tip[1] + 0.3 * s],
                    s * 0.14,
                    1.0,
                    pm([0.2, 0.2, 0.25, 1.0]),
                );
            }
        }
    }

    fn listeners(&self, p: &mut Painter, size: [f64; 2], unit: f64) {
        let (w, h) = (size[0], size[1]);
        // three people on the top step: a red, a blue and a yellow, flat as cut paper
        let who = [
            (1.35, [0.85, 0.28, 0.22]),
            (3.6, [0.2, 0.32, 0.62]),
            (5.45, [0.93, 0.74, 0.25]),
        ];
        let seat = crate::Y_TOWN * h + unit * 0.05;
        for (i, (x, col)) in who.iter().enumerate() {
            let cx = (x / 7.0 * w) as f32;
            let s = (unit * 0.34) as f32;
            let base = seat as f32;
            p.line(
                [cx, base - s * 0.2],
                [cx, base - s * 1.1],
                s * 0.42,
                1.0,
                pm([col[0], col[1], col[2], 1.0]),
            );
            // legs hanging over the step's edge
            p.line(
                [cx + s * 0.1, base - s * 0.1],
                [cx + s * 0.1, base + s * 0.75],
                s * 0.16,
                1.0,
                pm([0.25, 0.2, 0.28, 1.0]),
            );
            let look = self.look[i] * s * 0.18;
            p.disc(
                [cx + look, base - s * 1.75],
                s * 0.36,
                1.0,
                pm([0.96, 0.8, 0.68, 1.0]),
            );
        }
    }
}

/// G's flights warm, C's cool; the lower the pipe, the deeper its colour.
fn note_colour(chord: u8, voice: u8) -> [f32; 4] {
    let v = voice as f32 / 4.0;
    let c = if chord == 0 {
        [0.93 - 0.05 * v, 0.42 + 0.35 * v, 0.2 + 0.2 * v]
    } else {
        [0.2 + 0.4 * v, 0.6 + 0.25 * v, 0.72 + 0.15 * v]
    };
    pm([c[0], c[1], c[2], 1.0])
}

/// The middle of section `s`'s row of openings, as a fraction of the screen's height (`scene.wgsl`'s
/// `steps`: the top step's face, under its tread).
pub fn hole_y(s: usize) -> f64 {
    let n = 2.0 + s.min(SECTIONS - 1) as f64;
    let span = 0.64 - crate::Y_TOWN;
    let tread = (0.011 * n / span).max(0.2);
    crate::Y_TOWN + span / n * tread + 0.006 + 0.0065
}

/// Each pipe's rate of making shapes, carried over between frames.
pub struct Breath {
    acc: [f64; PIPES],
}

impl Breath {
    pub fn new() -> Breath {
        Breath { acc: [0.37; PIPES] }
    }

    /// New shapes from the pipes that sound, each puffed out of its own opening and held over it as it
    /// fades, so the seven flights read as seven voices; the old ones lifting a little and going.
    pub fn run(&mut self, notes: &mut Vec<Note>, sea: &Sea, dt: f64) {
        for n in notes.iter_mut() {
            n.age += dt;
            n.y -= dt * (0.012 + 0.004 * n.voice as f64);
            n.x += dt * n.drift;
        }
        notes.retain(|n| n.age < n.life);
        for p in 0..PIPES {
            let wind = sea.wind[p];
            if wind < 0.12 {
                self.acc[p] = self.acc[p].min(0.6);
                continue;
            }
            self.acc[p] += dt * wind * 2.4;
            if self.acc[p] >= 1.0 && notes.len() < MAX_NOTES {
                self.acc[p] -= 1.0;
                let voice = (p % PER) as u8;
                let x = crate::sea::pipe_x(p);
                notes.push(Note {
                    x,
                    y: hole_y(p / PER) - 0.012,
                    age: 0.0,
                    life: 1.0 + 0.6 * wind,
                    voice,
                    chord: chord_of(p / PER) as u8,
                    drift: 0.0,
                    size: (0.17 - 0.015 * voice as f64) * (0.6 + 0.5 * wind.min(1.2)),
                });
            }
        }
    }
}

impl Default for Breath {
    fn default() -> Self {
        Breath::new()
    }
}

impl Default for Drawing {
    fn default() -> Self {
        Drawing::new()
    }
}
