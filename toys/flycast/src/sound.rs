//! The stretch's sound (SOURCES.md, "The sound"), made live from the river and the line. The line's swish
//! through the air, louder and higher the faster it goes, and the stroke's whoosh the moment a flick is
//! made; the tick of a loop turning over (a back cast straightened: go), the crack of a forward stroke
//! begun too soon; the fly's touch on the water; the rises, each a bubble's plop (a small fish's high, a
//! big one's deep); the reel's check, a pawl clicking on a gear, chattering as a hooked trout runs; the
//! river's own murmur, and a cuckoo across the meadows. Over them, the musical glasses as Gluck played
//! them in London in 1746, tuned with spring water and rubbed with a wet finger: a glass swells when a
//! trout takes the fly (wait for it to bloom, then strike), three sing together when one is netted.

use std::sync::Arc;
use toy_kit::voice::{
    fall, put, rest, settled, soft, Ear, Glide, Noise, OnePole, Pink, Strike, Svf,
};
use toy_kit::Synth;

/// What the sound hears from the river.
#[derive(Default)]
pub struct Ears {
    /// The line's speed (m/s), the fly's drag (m/s), the reel's clicks a second, the hatch (0..1).
    pub speed: Ear,
    pub drag: Ear,
    pub reel: Ear,
    pub hatch: Ear,
    /// The last stroke's power (0..1), the last rise's size (m) and where across (−1 left .. 1 right).
    pub power: Ear,
    pub size: Ear,
    pub pan: Ear,
    /// Counters: strokes, loops turned over, cracks, the fly landing, rises, takes, netted, blanks.
    pub strokes: Ear,
    pub turned: Ear,
    pub cracked: Ear,
    pub landed: Ear,
    pub rises: Ear,
    pub takes: Ear,
    pub netted: Ear,
    pub blank: Ear,
}

/// The glasses (Hz): six, tuned with water to a pentatonic set (drawn; Gluck's tuning is not recorded).
/// The mix's lift (about 4 dB).
const LOUD: f32 = 1.55;
const GLASSES: [f32; 6] = [587.3, 659.3, 740.0, 880.0, 987.8, 1174.7];
const COUNTERS: usize = 8;

#[derive(Clone, Copy, Default)]
struct Glass {
    hz: f32,
    age: f32,
    hold: f32,
    amp: f32,
    ph: [f32; 2],
    rub: Svf,
}

impl Glass {
    fn sing(&mut self, hz: f32, amp: f32, hold: f32) {
        self.hz = hz;
        self.age = 0.0;
        self.hold = hold;
        self.amp = amp;
    }
    fn tick(&mut self, sr: f32, noise: f32) -> f32 {
        if self.amp <= 0.0 {
            return 0.0;
        }
        self.age += 1.0 / sr;
        // the wet finger's swell, a while held, then the ring dying away
        let up = (self.age / 0.55).min(1.0);
        let env = up
            * up
            * if self.age > self.hold {
                fall(self.age - self.hold, 0.9)
            } else {
                1.0
            };
        if self.age > self.hold + 6.0 {
            self.amp = 0.0;
            return 0.0;
        }
        self.ph[0] = (self.ph[0] + self.hz / sr).fract();
        self.ph[1] = (self.ph[1] + self.hz * 2.32 / sr).fract();
        let trem = 1.0 + 0.12 * (self.age * 5.3 * std::f32::consts::TAU).sin();
        let tone = (self.ph[0] * std::f32::consts::TAU).sin()
            + 0.07 * (self.ph[1] * std::f32::consts::TAU).sin();
        let rub = self.rub.tick(noise, self.hz, 6.0, sr).band * 0.25;
        (tone * trem + rub) * env * self.amp
    }
}

pub struct Sound {
    ears: Arc<Ears>,
    noise: Noise,
    pink: Pink,
    seen: [f32; COUNTERS],
    river: OnePole,
    gurgle: Svf,
    swish: Svf,
    whoosh: Strike,
    whoosh_f: Svf,
    whoosh_hz: f32,
    tick: Strike,
    tick_f: Svf,
    crack: Strike,
    touch: Strike,
    touch_ph: f32,
    plop: Strike,
    plop_hz: f32,
    plop_ph: f32,
    splash: Strike,
    splash_f: Svf,
    pan: f32,
    reel_ph: f32,
    pawl: Strike,
    pawl_hi: Svf,
    pawl_lo: Svf,
    glasses: [Glass; 3],
    cuckoo: f32,
    cuckoo_ph: f32,
    lv: [Glide; 3],
    out: OnePole,
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        let seen = Self::counters(&ears);
        Sound {
            ears,
            noise: Noise::new(0xF1CA),
            pink: Pink::default(),
            seen,
            river: OnePole::default(),
            gurgle: Svf::default(),
            swish: Svf::default(),
            whoosh: Strike::default(),
            whoosh_f: Svf::default(),
            whoosh_hz: 600.0,
            tick: Strike::default(),
            tick_f: Svf::default(),
            crack: Strike::default(),
            touch: Strike::default(),
            touch_ph: 0.0,
            plop: Strike::default(),
            plop_hz: 500.0,
            plop_ph: 0.0,
            splash: Strike::default(),
            splash_f: Svf::default(),
            pan: 0.0,
            reel_ph: 0.0,
            pawl: Strike::default(),
            pawl_hi: Svf::default(),
            pawl_lo: Svf::default(),
            glasses: [Glass::default(); 3],
            cuckoo: 9.0,
            cuckoo_ph: 0.0,
            lv: [Glide::default(); 3],
            out: OnePole::default(),
        }
    }

    fn counters(e: &Ears) -> [f32; COUNTERS] {
        [
            e.strokes.get(),
            e.turned.get(),
            e.cracked.get(),
            e.landed.get(),
            e.rises.get(),
            e.takes.get(),
            e.netted.get(),
            e.blank.get(),
        ]
    }

    /// What the counters say happened since the last block.
    fn events(&mut self) {
        let now = Self::counters(&self.ears);
        let fresh: [bool; COUNTERS] = std::array::from_fn(|i| now[i] != self.seen[i]);
        self.seen = now;
        let size = self.ears.size.get().clamp(0.2, 0.7);
        if fresh[0] {
            let p = self.ears.power.get().clamp(0.0, 1.0);
            self.whoosh_hz = 500.0 + 900.0 * p;
            self.whoosh.start(0.012, 0.16 + 0.12 * p);
        }
        if fresh[1] {
            self.tick.start(0.0008, 0.035);
        }
        if fresh[2] {
            self.crack.start(0.0004, 0.025);
        }
        if fresh[3] {
            self.touch.start(0.001, 0.03);
        }
        if fresh[4] {
            // a bubble's note, lower for a bigger mouth
            self.plop_hz = 900.0 - 900.0 * (size - 0.2);
            self.pan = self.ears.pan.get().clamp(-1.0, 1.0);
            self.plop.start(0.002, 0.07);
            self.splash.start(0.002, 0.05 + 0.1 * size);
        }
        let note = |s: f32| -> usize {
            if s < 0.35 {
                4
            } else if s < 0.47 {
                3
            } else {
                1
            }
        };
        if fresh[5] {
            self.glasses[0].sing(GLASSES[note(size)], 0.16, 1.2);
        }
        if fresh[6] {
            let n = note(size);
            self.glasses[0].sing(GLASSES[n], 0.13, 3.0);
            self.glasses[1].sing(GLASSES[(n + 2) % 6], 0.10, 3.0);
            self.glasses[2].sing(GLASSES[(n + 4) % 6] * 0.5, 0.09, 3.0);
            self.splash.start(0.004, 0.4);
        }
        if fresh[7] {
            self.glasses[2].sing(GLASSES[0] * 0.5, 0.11, 1.5);
        }
    }

    /// A cuckoo across the water meadows now and then: two falling notes.
    fn cuckoo(&mut self, sr: f32) -> f32 {
        self.cuckoo -= 1.0 / sr;
        if self.cuckoo < -0.7 {
            self.cuckoo = 16.0 + 18.0 * self.noise.uniform();
        }
        if self.cuckoo > 0.0 {
            return 0.0;
        }
        let k = -self.cuckoo;
        let (hz, env) = if k < 0.2 {
            (690.0, (k / 0.03).min(1.0) * ((0.2 - k) / 0.05).min(1.0))
        } else if k > 0.28 {
            (
                560.0,
                ((k - 0.28) / 0.04).min(1.0) * ((0.7 - k) / 0.15).clamp(0.0, 1.0),
            )
        } else {
            (560.0, 0.0)
        };
        self.cuckoo_ph = (self.cuckoo_ph + hz / sr).fract();
        let s = (self.cuckoo_ph * std::f32::consts::TAU).sin();
        (s + 0.2 * s * s) * env * 0.045
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if !(sr.is_finite() && sr > 1000.0) || channels == 0 {
            return;
        }
        self.events();
        let g = Glide::rate(0.05, sr);
        let targets = [
            (self.ears.speed.get() / 22.0).clamp(0.0, 1.5),
            (self.ears.drag.get() * 3.0).clamp(0.0, 1.0),
            self.ears.reel.get().clamp(0.0, 80.0),
        ];
        let hatch = self.ears.hatch.get().clamp(0.0, 1.0);
        let tau = std::f32::consts::TAU;
        for frame in out.chunks_mut(channels) {
            for (k, t) in targets.iter().enumerate() {
                self.lv[k].to(*t, g);
            }
            let [speed, drag, reel] = self.lv.map(|l| l.v);
            let w = self.noise.white();
            // the river: a low murmur, and gurgles round the weed
            let murmur = self.river.low(self.pink.tick(w), 520.0, sr) * 0.5;
            let gurgle = self
                .gurgle
                .tick(w, 260.0 + 140.0 * (self.cuckoo * 0.7).sin(), 4.0, sr)
                .band
                * 0.08;
            // the line through the air, and the stroke's whoosh
            let sw = self
                .swish
                .tick(w, 220.0 + 45.0 * speed * 22.0, 1.8, sr)
                .band;
            let swish = sw * speed.powf(1.5) * 0.55;
            let we = self.whoosh.tick(sr);
            let whoosh = self.whoosh_f.tick(w, self.whoosh_hz, 1.2, sr).band * we * 0.5;
            // the loop turning over, a crack
            let te = self.tick.tick(sr);
            let tick = self.tick_f.tick(w, 2600.0, 3.0, sr).band * te * 0.9;
            let crack = w * self.crack.tick(sr) * 0.7;
            // the fly touching down
            let to = self.touch.tick(sr);
            self.touch_ph = (self.touch_ph + 2300.0 / sr).fract();
            let touch = (self.touch_ph * tau).sin() * to * 0.08;
            // a rise: a bubble's rising note and a little splash
            let pe = self.plop.tick(sr);
            let rise = 1.0 + 0.7 * (1.0 - pe);
            self.plop_ph = (self.plop_ph + self.plop_hz * rise / sr).fract();
            let plop = (self.plop_ph * tau).sin() * pe * 0.3;
            let splash = self.splash_f.tick(w, 3000.0, 0.8, sr).band * self.splash.tick(sr) * 0.35;
            // drag: a thin hiss of the fly ploughing the surface
            let hiss = sw * drag * 0.05;
            // the reel's check
            self.reel_ph += reel / sr;
            if self.reel_ph >= 1.0 {
                self.reel_ph -= 1.0;
                self.pawl.start(0.0003, 0.012);
            }
            let pk = self.pawl.tick(sr) * w;
            let pawl = self.pawl_hi.tick(pk, 3300.0, 10.0, sr).band * 1.6
                + self.pawl_lo.tick(pk, 1250.0, 5.0, sr).band * 0.8;
            let mut glass = 0.0;
            for gl in self.glasses.iter_mut() {
                glass += gl.tick(sr, w);
            }
            let bird = self.cuckoo(sr) * (0.4 + 0.6 * hatch);
            let centre = murmur * 0.07
                + gurgle
                + swish
                + whoosh
                + tick
                + crack
                + touch
                + hiss
                + pawl * 0.35
                + glass
                + bird;
            // (the whole lifted to sit near the other toys' loudness, about -16 LUFS)
            let side = (plop + splash) * 0.8 * LOUD;
            let (l, r) = toy_kit::voice::pan(self.pan * 0.7);
            let y = settled(rest(self.out.low(centre * LOUD, 9000.0, sr)));
            put(frame, soft(y + side * l), soft(y + side * r));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_stays_in_bounds_at_any_rate() {
        let ears = Arc::new(Ears::default());
        let mut s = Sound::new(ears.clone());
        let mut out = vec![0.0f32; 2 * 4800];
        for (k, rate) in [48_000.0, 44_100.0, 192_000.0, 8_000.0, 0.0, f64::NAN]
            .into_iter()
            .enumerate()
        {
            ears.speed.set(30.0);
            ears.reel.set(60.0);
            ears.drag.set(0.4);
            for c in [
                &ears.strokes,
                &ears.turned,
                &ears.cracked,
                &ears.landed,
                &ears.rises,
                &ears.takes,
                &ears.netted,
                &ears.blank,
            ] {
                c.set(k as f32 + 1.0);
            }
            s.render(&mut out, 2, rate);
            assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        }
        assert!(out.iter().any(|v| v.abs() > 0.01));
    }
}
