//! The sound, as the Hubleys' films sounded (SOURCES.md, "The sound"): a small jazz group taped live and
//! improvising, a bass walking, brushes on a snare and a vibraphone, on the warm, slightly hissing tape of
//! the late 1950s; and over it the toy's own instrument, the burner's roar, which answers a touch at once.
//!
//! The bass walks with the balloon: up the scale while it climbs, down while it sinks, round about while it
//! holds level. The vibraphone answers the pole: a note as the basket passes it, higher the nearer to the
//! key, and a run up when the key is taken; two notes as a morning begins.

use std::sync::Arc;
use toy_kit::voice::{pan, put, rest, semis, soft, Ear, Glide, Noise, OnePole, Op, Strike, Svf};
use toy_kit::Synth;

/// What the sound hears from the flight.
#[derive(Default)]
pub struct Ears {
    pub burn: Ear,
    pub vent: Ear,
    /// The balloon's climb (m/s) and its place across the screen (-1..1).
    pub climb: Ear,
    pub side: Ear,
    /// How many of the others' burners are alight (a share).
    pub others: Ear,
    /// 1 while a flight is under way.
    pub flying: Ear,
    /// Events: the key taken, a pass (its miss in `miss`), the basket brushing the pole, a morning begun.
    pub grab: Ear,
    pub pass: Ear,
    pub miss: Ear,
    pub brush: Ear,
    pub start: Ear,
    /// The basket crossing the inversion into the other wind (`layer` 1 up, -1 down), and the crowd's
    /// cheer for a key taken.
    pub turn: Ear,
    pub layer: Ear,
    pub cheer: Ear,
}

/// F, as the bass's root (F1), and the walk's scale (F mixolydian, the blues' flat seventh).
const ROOT: f32 = 43.65;
const SCALE: [f32; 7] = [0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 10.0];
const TEMPO: f32 = 116.0;

#[derive(Default, Clone, Copy)]
struct Bell {
    car: Op,
    modu: Op,
    env: Strike,
    hz: f32,
}

pub struct Sound {
    ears: Arc<Ears>,
    noise: Noise,
    roar: Svf,
    rumble: OnePole,
    flicker: OnePole,
    far: OnePole,
    hiss: Svf,
    burn: f32,
    lv: [Glide; 5],
    // the bass
    beat: f32,
    step: u32,
    degree: i32,
    bass: [Op; 2],
    bass_env: Strike,
    bass_hz: f32,
    bass_lp: OnePole,
    // the brushes
    brush: Svf,
    brush_env: Strike,
    // the vibraphone, and the notes waiting to be struck (seconds to wait, semitones)
    bells: [Bell; 6],
    next_bell: usize,
    queue: [(f32, f32); 8],
    trem: f32,
    // the crowd: voices as noise in two bands, their syllables a flutter on each
    crowd: [Svf; 2],
    syllables: [OnePole; 2],
    cheer: Strike,
    tape: [OnePole; 2],
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        Sound {
            ears,
            noise: Noise::new(0x0ba1_100f),
            roar: Svf::default(),
            rumble: OnePole::default(),
            flicker: OnePole::default(),
            far: OnePole::default(),
            hiss: Svf::default(),
            burn: 0.0,
            lv: [Glide::default(); 5],
            beat: 0.0,
            step: 0,
            degree: 7,
            bass: [Op::default(); 2],
            bass_env: Strike::default(),
            bass_hz: ROOT * 2.0,
            bass_lp: OnePole::default(),
            brush: Svf::default(),
            brush_env: Strike::default(),
            bells: [Bell::default(); 6],
            next_bell: 0,
            queue: [(f32::INFINITY, 0.0); 8],
            trem: 0.0,
            crowd: [Svf::default(); 2],
            syllables: [OnePole::default(); 2],
            cheer: Strike::default(),
            tape: [OnePole::default(); 2],
        }
    }

    fn strike(&mut self, semi: f32, decay: f32) {
        let b = &mut self.bells[self.next_bell];
        b.hz = semis(ROOT * 16.0, semi);
        b.env.start(0.002, decay);
        self.next_bell = (self.next_bell + 1) % self.bells.len();
    }

    fn later(&mut self, wait: f32, semi: f32) {
        if let Some(q) = self.queue.iter_mut().find(|q| !q.0.is_finite()) {
            *q = (wait, semi);
        }
    }

    /// The events since the last block, as notes.
    fn hear_events(&mut self) {
        let e = self.ears.clone();
        if e.grab.take() > 0.0 {
            for (i, s) in [0.0, 4.0, 7.0, 12.0, 16.0].iter().enumerate() {
                self.later(0.11 * i as f32, *s);
            }
        }
        if e.pass.take() > 0.0 {
            // the nearer the key, the higher the note: within a metre an octave above, far off a low one
            let near = (1.0 - e.miss.get() / 25.0).clamp(0.0, 1.0);
            let deg = (near * 9.0) as usize;
            let s = SCALE[deg % 7] + 12.0 * (deg / 7) as f32 - 5.0;
            self.strike(s, 1.6);
        }
        if e.brush.take() > 0.0 {
            self.strike(-12.0, 0.6);
        }
        if e.turn.take() > 0.0 {
            // into the other wind: a fifth, then up or down to the octave
            let up = e.layer.get() > 0.0;
            self.later(0.0, 7.0);
            self.later(0.14, if up { 12.0 } else { 0.0 });
        }
        if e.cheer.take() > 0.0 {
            self.cheer.start(0.25, 2.6);
        }
        if e.start.take() > 0.0 {
            self.later(0.0, 7.0);
            self.later(0.22, 0.0);
        }
    }

    /// The next quarter note of the walk.
    fn walk(&mut self, climb: f32) {
        self.step = self.step.wrapping_add(1);
        let dir = if climb > 0.4 {
            1
        } else if climb < -0.4 {
            -1
        } else if self.step % 4 < 2 {
            1
        } else {
            -1
        };
        self.degree = (self.degree + dir).clamp(0, 13);
        let d = self.degree as usize;
        self.bass_hz = semis(ROOT * 2.0, SCALE[d % 7] + 12.0 * (d / 7) as f32);
        self.bass_env.start(0.006, 0.55);
        // brushes on two and four
        if self.step.is_multiple_of(2) {
            self.brush_env.start(0.01, 0.16);
        }
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        self.hear_events();
        let e = self.ears.clone();
        let target = [
            e.vent.get(),
            e.others.get(),
            e.flying.get(),
            e.side.get(),
            e.climb.get(),
        ];
        let want_burn = e.burn.get();
        let g = Glide::rate(0.12, sr);
        let (up, down) = (Glide::rate(0.02, sr), Glide::rate(0.22, sr));
        let beat_s = 60.0 / TEMPO;
        let dt = 1.0 / sr;
        for frame in out.chunks_mut(channels) {
            for (k, t) in target.iter().enumerate() {
                self.lv[k].to(*t, g);
            }
            let [vent, others, flying, side, climb] = self.lv.map(|l| l.v);
            // the burner: a roar that comes at once and dies in a fifth of a second
            let r = if want_burn > self.burn { up } else { down };
            self.burn = rest(self.burn + (want_burn - self.burn) * r);
            let n = self.noise.white();
            let fl = 0.7 + 0.6 * self.flicker.low(self.noise.white(), 9.0, sr) * 6.0;
            let roar = self.roar.tick(n, 520.0 + 260.0 * self.burn, 0.9, sr).band;
            let rum = self.rumble.low(n, 140.0, sr) * 3.0;
            let burner = (roar * 0.9 + rum) * self.burn * fl.clamp(0.3, 1.5) * 0.55;
            let far = self.far.low(n, 320.0, sr) * 2.2 * others * 0.18;
            let vent_s = self.hiss.tick(n, 2600.0, 0.9, sr).band * vent * 0.22;
            // the walk
            self.beat += dt;
            // (a swing: the off-beats come late)
            let len = if self.step.is_multiple_of(2) {
                beat_s * 1.1
            } else {
                beat_s * 0.9
            };
            if self.beat >= len {
                self.beat -= len;
                self.walk(climb);
            }
            let be = self.bass_env.tick(sr);
            let b = self.bass[0].tick(self.bass_hz, 0.0, 0.0, sr)
                + 0.4 * self.bass[1].tick(self.bass_hz * 2.0, 0.0, 0.0, sr);
            let bass = self.bass_lp.low(b * be, 600.0, sr) * 0.32 * flying;
            let brushes = self.brush.tick(n, 5200.0, 1.2, sr).band
                * (self.brush_env.tick(sr) + 0.06)
                * 0.12
                * flying;
            // the vibraphone, its motor's tremolo
            for q in self.queue.iter_mut() {
                if q.0.is_finite() {
                    q.0 -= dt;
                }
            }
            while let Some(i) = self.queue.iter().position(|q| q.0 <= 0.0) {
                let s = self.queue[i].1;
                self.queue[i].0 = f32::INFINITY;
                self.strike(s, 2.2);
            }
            self.trem = (self.trem + 5.5 * dt).fract();
            let trem = 0.8 + 0.2 * toy_kit::voice::sine(self.trem);
            let mut vib = 0.0;
            for bl in self.bells.iter_mut() {
                if !bl.env.sounding() {
                    continue;
                }
                let env = bl.env.tick(sr);
                let m = bl.modu.tick(bl.hz * 4.0, 0.0, 0.0, sr) * 1.2 * env;
                vib += bl.car.tick(bl.hz, m, 0.0, sr) * env;
            }
            let vib = vib * trem * 0.22;
            // the crowd's cheer for the key, far off across the field
            let crowd = if self.cheer.sounding() {
                let env = self.cheer.tick(sr);
                let mut v = 0.0;
                for (k, (f, hz)) in self.crowd.iter_mut().zip([700.0, 1500.0]).enumerate() {
                    let syl =
                        self.syllables[k].low(self.noise.white().abs(), 7.0 + 5.0 * k as f32, sr);
                    v += f.tick(self.noise.white(), hz, 1.3, sr).band * (syl * 6.0).min(1.5);
                }
                rest(v) * env * 0.5
            } else {
                0.0
            };
            // the tape: a little hiss, the top rolled off
            let hiss = self.noise.white() * 0.003;
            let (pl, pr) = pan(side * 0.7);
            let l =
                burner * pl + far + vent_s * pl + bass + brushes * 0.8 + vib * 0.9 + hiss + crowd;
            let rr =
                burner * pr + far + vent_s * pr + bass + brushes * 1.1 + vib * 1.1 + hiss + crowd;
            let l = self.tape[0].low(soft(l * 2.6), 7500.0, sr);
            let rr = self.tape[1].low(soft(rr * 2.6), 7500.0, sr);
            put(frame, l, rr);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_burn_and_a_grab_sound_in_bounds() {
        let ears = Arc::new(Ears::default());
        ears.burn.set(1.0);
        ears.flying.set(1.0);
        ears.climb.set(2.0);
        ears.grab.add(1.0);
        let mut s = Sound::new(ears);
        let mut out = vec![0.0f32; 2 * 48_000];
        s.render(&mut out, 2, 48_000.0);
        assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        assert!(out.iter().any(|v| v.abs() > 0.05));
    }
}
