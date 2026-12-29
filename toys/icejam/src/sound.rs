//! The sound, as a Leningrad sound film of 1930 carried it (Pochta's sound version had a score by Vladimir
//! Deshevov, whose piano toccata Rails, 1926, is a machine made of repeated notes): one channel on an
//! optical track, its highs gone above a few kilohertz, the grain's hiss under everything, loud things
//! flattened as the track overloads. On it, a piano and the river's own noises:
//!
//! - the ice grinding as floes slide on floes (noise in a narrow band, as loud as the sliding), and the
//!   deep creak of a floe as the load on it climbs (a low buzz that sticks and slips);
//! - the water rising behind a jam, a rumble that grows with the head of water;
//! - the piano: while the ice drifts, a slow walking bass; while a jam holds, Deshevov's repeated notes,
//!   faster and higher as the water climbs the bank; a run down the keyboard when the jam gives way; a
//!   low cluster when the water tops the crest;
//! - a charge: the fuse's hiss as it flies, then the crack and the boom and the clatter of the shards,
//!   everything else ducking under it for a moment; an empty hand is a dry knock;
//! - the town's alarm bell, rung once the water is well up the bank, faster as it nears the crest, and
//!   silent when the river is free or the water is over; a low cluster and the rush when it tops the bank;
//! - the steamer's whistle and a rising chord on the piano when the river is clear.
//!
//! Drawn from sines and noise here, not recorded.

use crate::go::{Event, Ground};
use std::sync::Arc;
use toy_kit::voice::{fall, optical, rest, semis, settled, sine, Ear, Glide, Noise, OnePole, Svf};
use toy_kit::Synth;

/// What the river tells the ear (`lib.rs` sets it each frame).
#[derive(Default)]
pub struct Ears {
    pub level: Ear,
    pub held: Ear,
    pub grind: Ear,
    pub groan: Ear,
    pub surge: Ear,
    pub motion: Ear,
    pub throws: Ear,
    pub blasts: Ear,
    pub blast_r: Ear,
    pub blast_x: Ear,
    pub empty: Ear,
    pub freed: Ear,
    pub topped: Ear,
    pub whistle: Ear,
    pub post: Ear,
    pub post_k: Ear,
    pub plip: Ear,
    pub thud: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Ears>);

impl Sound {
    /// Passes on this frame's state and its events.
    pub fn tell(
        &self,
        level: f32,
        held: f32,
        grind: f32,
        groan: f32,
        surge: f32,
        events: &[Event],
    ) {
        let e = &self.0;
        e.level.set(level);
        e.held.set(held);
        e.grind.set(grind);
        e.groan.set(groan);
        e.surge.set(surge);
        for ev in events {
            match *ev {
                Event::Throw => e.throws.add(1.0),
                Event::Blast { r, x } => {
                    e.blasts.add(1.0);
                    e.blast_r.set(r);
                    e.blast_x.set(x);
                }
                Event::Empty => e.empty.add(1.0),
                Event::Freed { .. } => e.freed.add(1.0),
                Event::Topped => e.topped.add(1.0),
                Event::Whistle => e.whistle.add(1.0),
                Event::Post { k } => {
                    e.post.add(1.0);
                    e.post_k.set(k as f32);
                }
                Event::Touch { on: Ground::Land } => e.thud.add(1.0),
                Event::Touch { .. } => e.plip.add(1.0),
            }
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Track::new(self.0.clone()))
    }
}

/// One piano string struck: three partials a little sharp of harmonic, as a real string's stiffness
/// makes them, each dying at its own rate, and the hammer's thump at the start.
#[derive(Clone, Copy, Default)]
struct Key {
    hz: f32,
    t: f32,
    amp: f32,
    phase: [f32; 3],
}

const KEYS: usize = 16;
/// E1, the walking bass's root.
const ROOT: f32 = 41.2;

impl Key {
    fn tick(&mut self, sr: f32, n: &mut Noise) -> f32 {
        if self.amp <= 0.0 {
            return 0.0;
        }
        let mut y = 0.0;
        for (k, ph) in self.phase.iter_mut().enumerate() {
            let m = (k + 1) as f32;
            let f = self.hz * m * (1.0 + 0.0004 * m * m);
            *ph = settled((*ph + f / sr).fract());
            let decay = (1.6 - 0.35 * m) * (220.0 / self.hz.max(40.0)).sqrt().min(2.5);
            y += sine(*ph) * fall(self.t, decay.max(0.12)) / m;
        }
        let thump = n.white() * fall(self.t, 0.004) * 0.3;
        self.t += 1.0 / sr;
        if self.t > 4.0 {
            self.amp = 0.0;
        }
        (y + thump) * self.amp
    }
}

struct Track {
    ears: Arc<Ears>,
    keys: [Key; KEYS],
    next: usize,
    noise: Noise,
    /// The ostinato's clock and step, the run's notes still to play and its clock.
    beat: f32,
    step: u32,
    run: u32,
    run_t: f32,
    level: Glide,
    held: Glide,
    grind: Glide,
    groan: Glide,
    surge: Glide,
    grind_f: Svf,
    groan_ph: f32,
    groan_lp: OnePole,
    rumble: OnePole,
    rush: Svf,
    /// The charge: the fuse's hiss, the crack, the boom's phase and age, the clatter's age.
    fuse: f32,
    fuse_f: Svf,
    crack: f32,
    boom: (f32, f32, f32),
    clatter: f32,
    knock: f32,
    /// A touch on the water (a drop's plip), on the land (a soft thud), and the water reaching a gauge
    /// post (the post's knock and the gulp of the water closing over its foot): their ages.
    plip: f32,
    thud: f32,
    gulp: f32,
    /// Seconds since the last blast (the bed ducks under it).
    hit: f32,
    /// The alarm bell: its clock, the age of its last stroke, its partials' phases; whether it may ring.
    bell_clock: f32,
    bell_t: f32,
    bell_ph: [f32; 4],
    alarm: bool,
    /// The chord of a clear river: notes still to come, and their clock.
    rise: u32,
    rise_t: f32,
    whistle: (f32, [f32; 2]),
    track: optical::Track,
    dc: OnePole,
    sr: f32,
}

impl Track {
    fn new(ears: Arc<Ears>) -> Track {
        // (the sine table is made here, off the audio thread)
        let _ = sine(0.25);
        Track {
            ears,
            keys: [Key::default(); KEYS],
            next: 0,
            noise: Noise::new(0x1ce_1a3),
            beat: 0.0,
            step: 0,
            run: 0,
            run_t: 0.0,
            level: Glide::default(),
            held: Glide::default(),
            grind: Glide::default(),
            groan: Glide::default(),
            surge: Glide::default(),
            grind_f: Svf::default(),
            groan_ph: 0.0,
            groan_lp: OnePole::default(),
            rumble: OnePole::default(),
            rush: Svf::default(),
            fuse: 1e9,
            fuse_f: Svf::default(),
            crack: 1e9,
            boom: (0.0, 1e9, 0.0),
            clatter: 1e9,
            knock: 1e9,
            plip: 1e9,
            thud: 1e9,
            gulp: 1e9,
            hit: 1e9,
            bell_clock: 0.0,
            bell_t: 1e9,
            bell_ph: [0.0; 4],
            alarm: true,
            rise: 0,
            rise_t: 0.0,
            whistle: (1e9, [0.0; 2]),
            track: optical::Track::new(4200.0, 0.006),
            dc: OnePole::default(),
            sr: 48_000.0,
        }
    }

    fn strike(&mut self, hz: f32, amp: f32) {
        let k = &mut self.keys[self.next];
        *k = Key {
            hz,
            t: 0.0,
            amp,
            phase: [0.0; 3],
        };
        self.next = (self.next + 1) % KEYS;
    }

    /// The events since the last block.
    fn hear(&mut self) {
        let e = self.ears.clone();
        if e.throws.take() > 0.0 {
            self.fuse = 0.0;
        }
        if e.blasts.take() > 0.0 {
            let r = e.blast_r.get().clamp(0.01, 0.15);
            self.crack = 0.0;
            self.clatter = 0.0;
            // a bigger floe booms lower
            self.boom = (0.0, 0.0, 70.0 - 160.0 * r.min(0.12));
            self.fuse = 1e9;
            self.hit = 0.0;
        }
        if e.empty.take() > 0.0 {
            self.knock = 0.0;
        }
        // a touch off the ice: its own small sound and a soft note, so the ear hears "not there" too
        if e.plip.take() > 0.0 {
            self.plip = 0.0;
            self.strike(semis(ROOT, 43.0), 0.3);
        }
        if e.thud.take() > 0.0 {
            self.thud = 0.0;
            self.strike(semis(ROOT, 31.0), 0.35);
        }
        if e.post.take() > 0.0 {
            self.gulp = 0.0;
            // each post a note higher: the gauge read by ear
            let k = e.post_k.get().clamp(0.0, 7.0);
            self.strike(semis(ROOT, 24.0 + 3.0 * k), 0.5);
        }
        if e.freed.take() > 0.0 {
            self.run = 14;
            self.run_t = 0.0;
            self.alarm = true;
        }
        if e.topped.take() > 0.0 {
            // the bell's last stroke, then it stops: the water is over
            self.bell_t = 0.0;
            self.alarm = false;
            for s in [0.0, 1.0, 3.0, 6.0] {
                self.strike(semis(ROOT, s), 0.9);
            }
        }
        if e.whistle.take() > 0.0 {
            self.whistle = (0.0, [0.0; 2]);
            self.rise = 7;
            self.rise_t = 0.0;
            self.alarm = true;
        }
    }

    /// The piano's part this sample: the bass, the repeated notes, the run.
    fn piano(&mut self, held: f32, level: f32) {
        let sr = self.sr;
        if self.rise > 0 {
            self.rise_t += 1.0 / sr;
            if self.rise_t > 0.16 {
                self.rise_t = 0.0;
                self.rise -= 1;
                // up an E major chord, from the bass to the top
                let up = [0.0, 7.0, 12.0, 16.0, 19.0, 24.0, 28.0][(6 - self.rise) as usize];
                self.strike(semis(ROOT, 12.0 + up), 0.42);
            }
            return;
        }
        if self.run > 0 {
            self.run_t += 1.0 / sr;
            if self.run_t > 0.055 {
                self.run_t = 0.0;
                self.run -= 1;
                // down the keyboard in whole tones, from high to the bass
                let s = 30.0 + 2.0 * self.run as f32;
                self.strike(semis(ROOT, s), 0.45);
            }
            return;
        }
        let rate = if held > 0.5 {
            2.0 + 9.0 * level.min(1.1)
        } else {
            1.6
        };
        self.beat += rate / sr;
        if self.beat < 1.0 {
            return;
        }
        self.beat -= 1.0;
        self.step = self.step.wrapping_add(1);
        if held > 0.5 {
            // the repeated note, its upper neighbour every fourth, rising with the water
            let up = (level * 9.0).round();
            let n = if self.step % 4 == 3 { 13.0 } else { 12.0 };
            self.strike(
                semis(ROOT, 12.0 + up + n - 12.0),
                0.32 + 0.25 * level.min(1.0),
            );
            if self.step.is_multiple_of(8) {
                self.strike(semis(ROOT, up), 0.4);
            }
        } else {
            // the walking bass: E, G, A, B, the river at its ease
            let walk = [0.0, 3.0, 5.0, 7.0, 5.0, 3.0];
            self.strike(semis(ROOT, 12.0 + walk[(self.step % 6) as usize]), 0.3);
        }
    }

    fn sample(&mut self) -> f32 {
        let sr = self.sr;
        let g = Glide::rate(0.15, sr);
        let level = self.level.to(self.ears.level.get().clamp(0.0, 1.3), g);
        let held = self.held.to(self.ears.held.get().clamp(0.0, 1.0), g);
        let grind = self
            .grind
            .to((self.ears.grind.get() * 0.08).clamp(0.0, 1.0), g);
        let groan = self.groan.to(
            (self.ears.groan.get() * 0.4).clamp(0.0, 1.0),
            Glide::rate(0.05, sr),
        );
        let surge = self
            .surge
            .to((self.ears.surge.get() - 1.0).clamp(0.0, 2.0), g);
        self.piano(held, level);
        let mut y = 0.0;
        for k in 0..KEYS {
            let mut key = self.keys[k];
            y += key.tick(sr, &mut self.noise) * 0.32;
            self.keys[k] = key;
        }
        let w = self.noise.white();
        let mut bed = 0.0;
        // the ice grinding: floe on floe, a dry band of noise, uneven
        let band = self.grind_f.tick(w, 520.0 + 300.0 * grind, 0.5, sr).band;
        bed += band * grind * 0.5;
        // the creak of a loaded floe: a low buzz that sticks and slips
        self.groan_ph = settled((self.groan_ph + (62.0 + 30.0 * groan) / sr).fract());
        let saw = self.groan_ph * 2.0 - 1.0;
        let slip = if self.noise.uniform() < 0.004 {
            0.0
        } else {
            1.0
        };
        bed += self.groan_lp.low(saw * slip, 380.0, sr) * groan * 0.35;
        // the water: a rumble as it rises behind the jam, a rush as it runs out
        let rum = self.rumble.low(w, 90.0, sr);
        bed += rum * (0.15 + 1.5 * level * held);
        let rush = self.rush.tick(w, 900.0, 1.2, sr).band;
        bed += rush * surge * 0.22;
        // under a blast everything else drops away for a moment, so the blast is heard as a hit
        let duck = 1.0 - 0.85 * fall(self.hit.min(10.0), 0.45);
        self.hit += 1.0 / sr;
        y = (y + bed) * duck;
        y += self.bell(held, level);
        y += self.charge(w);
        // the steamer's whistle: two pipes a minor third apart, then off
        let (wt, ph) = &mut self.whistle;
        if *wt < 2.2 {
            let env = (*wt / 0.08).min(1.0) * (1.0 - ((*wt - 1.6) / 0.6).max(0.0));
            ph[0] = settled((ph[0] + 311.0 / sr).fract());
            ph[1] = settled((ph[1] + 370.0 / sr).fract());
            y += (sine(ph[0]) + sine(ph[1]) + 0.3 * w) * env * 0.12;
            *wt += 1.0 / sr;
        }
        // the optical track: its band, its hiss, its overload flattening the loud
        let y = self.track.tick(y, sr);
        let y = y - self.dc.low(y, 30.0, sr);
        rest((y * 1.4).tanh() * 0.55)
    }

    /// The town's alarm bell: once the water is a third of the way up the bank behind a held jam, a stroke
    /// every two seconds, every third of a second near the crest. A bell's partials are not harmonic (its
    /// hum, prime, minor third and fifth here), each ringing on at its own rate.
    fn bell(&mut self, held: f32, level: f32) -> f32 {
        let sr = self.sr;
        if self.alarm && held > 0.5 && level > 0.3 {
            let every = 2.2 - 1.9 * ((level - 0.3) / 0.65).clamp(0.0, 1.0);
            self.bell_clock += 1.0 / sr;
            if self.bell_clock > every {
                self.bell_clock = 0.0;
                self.bell_t = 0.0;
            }
        }
        if self.bell_t > 3.0 {
            return 0.0;
        }
        let mut y = 0.0;
        for (k, (ratio, decay)) in [(0.5, 1.4), (1.0, 0.9), (1.19, 0.6), (1.5, 0.4)]
            .iter()
            .enumerate()
        {
            let ph = &mut self.bell_ph[k];
            *ph = settled((*ph + 610.0 * ratio / sr).fract());
            y += sine(*ph) * fall(self.bell_t, *decay) / (1.0 + k as f32 * 0.5);
        }
        self.bell_t += 1.0 / sr;
        y * 0.16 * (self.bell_t / 0.002).min(1.0)
    }

    /// A charge: its fuse, crack, boom and clatter.
    fn charge(&mut self, w: f32) -> f32 {
        let sr = self.sr;
        let dt = 1.0 / sr;
        let mut y = 0.0;
        if self.fuse < 0.4 {
            y += self.fuse_f.tick(w, 3200.0, 0.8, sr).band * 0.25;
            self.fuse += dt;
        }
        if self.crack < 0.1 {
            y += w * fall(self.crack, 0.014) * 1.6;
            self.crack += dt;
        }
        let (ph, t, hz) = &mut self.boom;
        if *t < 1.6 {
            let f = *hz * (1.0 + 1.2 * fall(*t, 0.05));
            *ph = settled((*ph + f / sr).fract());
            y += sine(*ph) * fall(*t, 0.45) * 1.2;
            // the ground's thump under it
            y += sine(settled((*t * 34.0).fract())) * fall(*t, 0.25) * 0.8;
            *t += dt;
        }
        if self.clatter < 0.8 {
            if self.noise.uniform() < 0.012 * fall(self.clatter, 0.25) {
                let hz = 1400.0 + 1800.0 * self.noise.uniform();
                self.strike(hz, 0.05);
            }
            self.clatter += dt;
        }
        if self.plip < 0.12 {
            // a drop: a pitch falling fast, as a bubble's does when it closes
            let hz = 1300.0 - 5200.0 * self.plip;
            y += sine((self.plip * hz).fract()) * fall(self.plip, 0.03) * 0.5;
            self.plip += dt;
        }
        if self.thud < 0.12 {
            // a dry knock on the frozen ground, and the grit it throws
            y += sine((self.thud * 520.0).fract()) * fall(self.thud, 0.025) * 0.8;
            y += w * fall(self.thud, 0.01) * 0.4;
            self.thud += dt;
        }
        if self.gulp < 0.3 {
            // the post's knock, then the gulp of water closing over its foot
            y += sine((self.gulp * 420.0).fract()) * fall(self.gulp, 0.015) * 0.5;
            let hz = 220.0 + 900.0 * self.gulp;
            y += sine((self.gulp * hz).fract()) * fall(self.gulp, 0.08) * 0.35;
            self.gulp += dt;
        }
        if self.knock < 0.08 {
            y += sine(self.knock * 820.0) * fall(self.knock, 0.012) * 0.4;
            self.knock += dt;
        }
        y
    }
}

impl Synth for Track {
    fn prepare(&mut self, rate: f64) {
        self.sr = rate.clamp(8000.0, 192_000.0) as f32;
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.sr = rate.clamp(8000.0, 192_000.0) as f32;
        self.hear();
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let y = self.sample();
            toy_kit::voice::put(frame, y, y);
        }
    }
}
