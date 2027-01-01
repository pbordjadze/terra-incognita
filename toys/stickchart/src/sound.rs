//! The sound, as a PSSC film of 1959–61 carried it on its 16 mm optical track: the laboratory's own
//! instruments and the water itself, heard in the room. The water runs under everything: a low wash that
//! rises and falls with how high the sea runs, and at each shell the swell lapping against it, a breath of
//! spray as each crest meets its weather side, so two shells lap out of step and a sea of them never ticks
//! like a clock. The wave generator's motor hums faintly, and its bar dips softly once a swell. Each shell has a probe in the water just behind it, wired to an audio
//! oscillator set to a tuning fork's frequency (256 Hz, the physics lab's C, and the notes above it in
//! simple ratios): its tone sounds as the water rises at the probe, so a shell in clean swell pulses once a
//! crest and one in another's crossing lee stutters. A shell set down clicks on the glass and plops; one
//! lifted drips; turning the generator strains its motor. All through the optical track's narrow band and
//! hiss.

use std::sync::Arc;
use toy_kit::voice::{optical::Track, put, sine, soft, Glide, Noise, OnePole, Pink, Strike, Svf};
use toy_kit::Synth;

/// The oscillators' settings: 256 Hz and the just ratios above it (5/4, 3/2, 2, 5/2, 3).
const DIALS: [f32; 6] = [256.0, 320.0, 384.0, 512.0, 640.0, 768.0];

/// What the tank tells the sound.
#[derive(Default)]
pub struct Ears {
    /// the water at each shell's probe (crest positive), and how many shells there are
    pub probe: [toy_kit::voice::Ear; 6],
    pub shells: toy_kit::voice::Ear,
    /// a stroke of the generator's bar, as hard as the sea it meets (its strength, added)
    pub stroke: toy_kit::voice::Ear,
    /// the water against each shell's weather side (crest positive), and how high the sea runs (rms)
    pub rim: [toy_kit::voice::Ear; 6],
    pub sea: toy_kit::voice::Ear,
    /// a shell being dragged through the water: how fast (0..1)
    pub wash: toy_kit::voice::Ear,
    /// a shell set down, a shell lifted (counts); the generator being turned (0..1)
    pub set: toy_kit::voice::Ear,
    pub lift: toy_kit::voice::Ear,
    pub turning: toy_kit::voice::Ear,
}

#[derive(Clone, Default)]
pub struct Sound(pub Arc<Ears>);

impl Sound {
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            ears: self.0.clone(),
            noise: Noise::new(0x57_1c4),
            track: Track::new(5200.0, 0.006),
            hum: [0.0; 2],
            hum_lp: OnePole::default(),
            level: [Glide::default(); 6],
            phase: [0.0; 6],
            slap: Strike::default(),
            slap_f: Svf::default(),
            thump: 0.0,
            stroke: 1.0,
            wash: Glide::default(),
            wash_f: Svf::default(),
            click: Strike::default(),
            click_f: Svf::default(),
            plop: Strike::default(),
            plop_ph: 0.0,
            drip: Strike::default(),
            drip_ph: 0.0,
            strain: Glide::default(),
            sea: Glide::default(),
            sea_f: Svf::default(),
            pink: Pink::default(),
            lap: [Glide::default(); 6],
            lap_f: [Svf::default(); 6],
            drift: 0.0,
            drift2: 0.3,
        })
    }
}

struct Voice {
    ears: Arc<Ears>,
    noise: Noise,
    track: Track,
    hum: [f32; 2],
    hum_lp: OnePole,
    level: [Glide; 6],
    phase: [f32; 6],
    slap: Strike,
    slap_f: Svf,
    thump: f32,
    stroke: f32,
    wash: Glide,
    wash_f: Svf,
    click: Strike,
    click_f: Svf,
    plop: Strike,
    plop_ph: f32,
    drip: Strike,
    drip_ph: f32,
    strain: Glide,
    sea: Glide,
    sea_f: Svf,
    pink: Pink,
    lap: [Glide; 6],
    lap_f: [Svf; 6],
    drift: f32,
    drift2: f32,
}

/// Each shell's lap, a little apart in colour (Hz), so two shells are two places on the water.
const LAPS: [f32; 6] = [900.0, 1250.0, 760.0, 1500.0, 1050.0, 680.0];

impl Voice {
    /// What the tank asked for since the last buffer.
    fn take_events(&mut self) {
        let e = &self.ears;
        let k = e.stroke.take();
        if k > 0.0 {
            // the bar meets a different sea each stroke: harder and longer where the water runs high
            self.stroke = k.clamp(0.15, 1.4);
            // (a soft dip, not a knock: the bar's stroke is the tank's pulse, under the water's own sound)
            self.slap.start(0.02, 0.22 + 0.2 * self.stroke);
        }
        if e.set.take() > 0.0 {
            self.click.start(0.0005, 0.06);
            self.plop.start(0.002, 0.16);
            self.plop_ph = 0.0;
        }
        if e.lift.take() > 0.0 {
            self.drip.start(0.002, 0.2);
            self.drip_ph = 0.0;
        }
    }

    /// The generator: its motor (a mains-driven hum, straining when turned) and its bars' strokes.
    fn generator(&mut self, sr: f32) -> f32 {
        let strain = self.strain.to(
            self.ears.turning.get().clamp(0.0, 1.0),
            Glide::rate(0.15, sr),
        );
        let hz = 58.0 + 22.0 * strain;
        self.hum[0] = (self.hum[0] + hz / sr).fract();
        self.hum[1] = (self.hum[1] + 2.0 * hz / sr).fract();
        let buzz = (2.0 * self.hum[0] - 1.0) * 0.5 + sine(self.hum[1]) * 0.5;
        let motor = self.hum_lp.low(buzz, 260.0 + 600.0 * strain, sr) * (0.05 + 0.16 * strain);
        // a stroke: the bar's slap on the water (a burst of noise, band-limited) and its dull thump
        let s = self.slap.tick(sr);
        let n = self.noise.white();
        let k = self.stroke;
        let slap = self.slap_f.tick(n * s, 380.0 + 300.0 * k, 0.9, sr).band;
        self.thump = (self.thump + (48.0 + 22.0 * k) / sr).fract();
        let thump = sine(self.thump) * s * s * 0.5;
        // a shell dragged through the water: its wash, rising with its speed
        let w = self
            .wash
            .to(self.ears.wash.get().clamp(0.0, 1.0), Glide::rate(0.06, sr));
        let wash = self
            .wash_f
            .tick(self.noise.white() * w, 700.0 + 900.0 * w, 0.6, sr)
            .band;
        motor * 0.6 + (slap * 0.35 + thump * 0.25) * k + wash * 1.6
    }

    /// The water: the sea's low wash, and the swell lapping at each shell as each crest meets it.
    fn water(&mut self, sr: f32) -> f32 {
        let sea = self
            .sea
            .to(self.ears.sea.get().clamp(0.0, 2.0), Glide::rate(0.6, sr));
        // the sea's wash, surging slowly (two slow drifts out of step, never quite repeating)
        self.drift = (self.drift + 1.0 / (7.3 * sr)).fract();
        self.drift2 = (self.drift2 + 1.0 / (11.9 * sr)).fract();
        let surge = 0.75 + 0.15 * sine(self.drift) + 0.1 * sine(self.drift2);
        let pink = self.pink.tick(self.noise.white());
        let wash = self
            .sea_f
            .tick(pink, 380.0 + 260.0 * sea * surge, 0.5, sr)
            .low
            * (0.12 + 0.22 * sea)
            * surge;
        let count = self.ears.shells.get().clamp(0.0, 6.0) as usize;
        let mut laps = 0.0;
        for i in 0..6 {
            // loud only near a crest's top, rising quickly and falling away more slowly: a lap, then the
            // water drawing back
            let h = if i < count {
                self.ears.rim[i].get()
            } else {
                0.0
            };
            let want = (h - 0.4).clamp(0.0, 1.6);
            let rate = if want > self.lap[i].v { 0.05 } else { 0.25 };
            let a = self.lap[i].to(want * want, Glide::rate(rate, sr));
            if a < 1e-5 {
                continue;
            }
            let n = self.noise.white();
            laps += self.lap_f[i]
                .tick(n, LAPS[i] * (0.8 + 0.3 * a), 0.7, sr)
                .band
                * a
                * 0.8;
        }
        wash + laps
    }

    /// The probes' oscillators, each sounding while the water at its probe stands high.
    fn probes(&mut self, sr: f32) -> f32 {
        let count = self.ears.shells.get().clamp(0.0, 6.0) as usize;
        let rate = Glide::rate(0.035, sr);
        let mut out = 0.0;
        for i in 0..6 {
            let h = if i < count {
                self.ears.probe[i].get()
            } else {
                0.0
            };
            // the oscillator's level follows the water at the probe, loudest on a crest, low in a trough;
            // and its pitch wavers with it, as a valve oscillator's does when its probe's signal swings
            let up = ((h + 0.5) * 0.5).max(0.0);
            let want = if i < count { (up * up).min(1.0) } else { 0.0 };
            let a = self.level[i].to(want, rate);
            if a < 1e-5 {
                continue;
            }
            let hz = DIALS[i] * (1.0 + 0.02 * h.clamp(-2.0, 2.0));
            self.phase[i] = (self.phase[i] + hz / sr).fract();
            // a valve oscillator's sine, a whisker of second harmonic
            let x = sine(self.phase[i]) + 0.04 * sine(2.0 * self.phase[i]);
            // (quiet, under the water: a lab's tone heard across the room, not a beep)
            out += x * a * 0.1;
        }
        out
    }

    /// A shell set down (a click on the glass, a plop) or lifted (a drip).
    fn hands(&mut self, sr: f32) -> f32 {
        let c = self.click.tick(sr);
        let n = self.noise.white();
        let click = self.click_f.tick(n * c, 2600.0, 0.3, sr).band * 0.9;
        let p = self.plop.tick(sr);
        let mut out = click;
        if p > 0.0 {
            // a bubble's ring rises as it closes
            let age = self.plop.age();
            self.plop_ph = (self.plop_ph + (420.0 + 2600.0 * age) / sr).fract();
            out += sine(self.plop_ph) * p * 0.45;
        }
        let d = self.drip.tick(sr);
        if d > 0.0 {
            let age = self.drip.age();
            self.drip_ph = (self.drip_ph + (1300.0 - 2400.0 * age).max(380.0) / sr).fract();
            out += sine(self.drip_ph) * d * 0.35;
        }
        out
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let channels = channels.max(1);
        self.take_events();
        for frame in out.chunks_mut(channels) {
            let x = self.generator(sr) + self.water(sr) + self.probes(sr) + self.hands(sr);
            // the optical track: one track, mono, its highs gone above the slit's reach, its grain's hiss
            let y = soft(self.track.tick(x, sr) * 1.4) * 0.9;
            put(frame, y, y);
        }
    }
}
