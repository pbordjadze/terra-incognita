//! Magnet Marsh's sound, computed as its style's lab computed sound: Sinden's Force, Mass and Motion
//! (Bell Labs, 1965) has no known soundtrack, but Bell Labs was where Max Mathews' MUSIC programs made
//! the first computer music from 1957, so the drop is heard through MUSIC's unit generators
//! (`toy_kit::voice::music`, `docs/voices.md`): physics made audible as the film made it visible.
//!
//! The swarm's mean heading is a held tone's pitch, lowest swimming up the screen and an octave up
//! swimming down it (turn the phone and it glides), how well they agree
//! is how pure it is (agreeing, a sine; scattered, a harmonic-rich table, under the random generator's
//! jiggle); cells piling against the drop's edge tick, each a short note; a finger magnet is a second
//! tone whose pitch is its field. One channel, as the lab's converter had.

use std::f32::consts::PI;
use std::sync::Arc;
use toy_kit::voice::music::{Once, Osc, Rand, Table};
use toy_kit::voice::{put, semis, soft, Ear, Glide, Noise};
use toy_kit::Synth;

use crate::drop::{field_at, Drop};

/// What the sound hears.
#[derive(Default)]
pub struct Ears {
    /// The cells' mean heading (radians) and how well they agree (0 every way .. 1 all one way).
    pub heading: Ear,
    pub order: Ear,
    /// The share of cells pressed against the drop's edge.
    pub crowd: Ear,
    /// The strongest finger magnet's field where it touches, against the Earth's (0 none).
    pub magnet: Ear,
}

impl Ears {
    pub fn hear(&self, drop: &Drop, b: [f32; 2], poles: &[[f32; 2]]) {
        let (mut x, mut y, mut edge) = (0.0f32, 0.0f32, 0usize);
        for c in &drop.cells {
            x += c.a.cos();
            y += c.a.sin();
            let dx = (c.p[0] - drop.c[0]) / drop.r;
            let dy = (c.p[1] - drop.c[1]) / drop.ry;
            if dx * dx + dy * dy > 0.85 {
                edge += 1;
            }
        }
        let n = drop.cells.len().max(1) as f32;
        self.heading.set(y.atan2(x));
        self.order.set((x * x + y * y).sqrt() / n);
        self.crowd.set(edge as f32 / n);
        let earth = (b[0] * b[0] + b[1] * b[1]).sqrt().max(1.0);
        let magnet = poles
            .iter()
            .map(|p| {
                let f = field_at([p[0] + 8.0, p[1]], b, poles);
                (f[0] * f[0] + f[1] * f[1]).sqrt() / earth
            })
            .fold(0.0f32, f32::max);
        self.magnet.set(magnet);
    }
}

pub struct Sound {
    ears: Arc<Ears>,
    pure: Table,
    rich: Table,
    tick: Table,
    click: Table,
    tones: [Osc; 3],
    rand: Rand,
    notes: [(Once, Osc, f32); 6],
    next: usize,
    noise: Noise,
    lv: [Glide; 4],
    /// The heading followed round the circle (no jump from π to -π).
    heading: f32,
}

/// The held tone's pitch: an octave of D over the circle's turn.
const D3: f32 = 146.83;

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        Sound {
            ears,
            pure: Table::harmonics(&[1.0]),
            rich: Table::harmonics(&[1.0, 0.5, 0.33, 0.25, 0.2, 0.17, 0.14, 0.12]),
            tick: Table::segments(&[(0.0, 0.0), (0.02, 1.0), (0.3, 0.25), (1.0, 0.0)]),
            click: Table::harmonics(&[1.0, 0.0, 0.6, 0.0, 0.4]),
            tones: [Osc::default(); 3],
            rand: Rand::new(0x5eed_1965),
            notes: [(Once::default(), Osc::default(), 0.0); 6],
            next: 0,
            noise: Noise::new(0x0b_e11),
            lv: [Glide::default(); 4],
            heading: 0.0,
        }
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        // the heading, unwrapped toward the last one
        let seen = self.ears.heading.get();
        let d = (seen - self.heading + PI).rem_euclid(2.0 * PI) - PI;
        self.heading += d;
        let target = [
            self.heading,
            self.ears.order.get(),
            self.ears.crowd.get(),
            self.ears.magnet.get().min(8.0),
        ];
        let g = Glide::rate(0.08, sr);
        for frame in out.chunks_mut(channels) {
            for (k, t) in target.iter().enumerate() {
                self.lv[k].to(*t, g);
            }
            let [heading, order, crowd, magnet] = self.lv.map(|l| l.v);
            // the swarm's tone: pitch from its heading (lowest heading up the screen, an octave higher
            // heading down it, gliding either way round), purity from its agreement
            let turn = 0.5 + 0.5 * (heading + PI / 2.0).sin();
            let hz = semis(D3, 12.0 * turn);
            let jiggle = self.rand.tick(30.0, sr) * (1.0 - order) * 0.01;
            let hz = hz * (1.0 + jiggle);
            let pure = self.tones[0].tick(&self.pure, hz, order, sr);
            let rich = self.tones[1].tick(&self.rich, hz, 1.0 - order, sr);
            let mut s = (pure + rich) * 0.17;
            // cells at the edge: ticks, as many as are pressed there
            if self.noise.uniform() < crowd * 40.0 / sr {
                let deg = [0.0, 3.0, 5.0, 7.0, 10.0][(self.noise.uniform() * 5.0) as usize % 5];
                let n = &mut self.notes[self.next];
                n.0.start(0.06);
                n.2 = semis(D3 * 4.0, deg);
                self.next = (self.next + 1) % self.notes.len();
            }
            for (once, osc, hz) in self.notes.iter_mut() {
                if once.sounding() {
                    let env = once.tick(&self.tick, sr);
                    s += osc.tick(&self.click, *hz, env * 0.14, sr);
                }
            }
            // a finger magnet: its own tone, higher the stronger it pulls
            if magnet > 0.01 {
                let hz = semis(D3 * 2.0, 12.0 * (magnet.ln_1p() / 8f32.ln_1p()));
                s += self.tones[2].tick(&self.pure, hz, (magnet * 0.3).min(0.15), sr);
            }
            let y = soft(s * 1.1);
            put(frame, y, y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_sounds_and_stays_in_bounds() {
        let ears = Arc::new(Ears::default());
        ears.order.set(0.8);
        ears.crowd.set(0.3);
        ears.magnet.set(3.0);
        let mut s = Sound::new(ears.clone());
        let mut out = vec![0.0f32; 2 * 48_000];
        s.render(&mut out, 2, 48_000.0);
        assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        assert!(out.iter().any(|v| v.abs() > 0.1));
        // the heading followed across π to -π, without a jump
        ears.heading.set(3.1);
        s.render(&mut out, 2, 48_000.0);
        ears.heading.set(-3.1);
        s.render(&mut out[..2 * 480], 2, 48_000.0);
        assert!((s.heading - (2.0 * PI - 3.1)).abs() < 0.1, "{}", s.heading);
    }
}
