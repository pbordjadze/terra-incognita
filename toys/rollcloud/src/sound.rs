//! The cockpit, as heard in a glider of the period: the audio variometer and the air.
//!
//! The variometer is an electric one of the kind glider pilots flew with from the 1970s: silent in
//! still air, a chopped tone in lift, its pitch and its chopping both rising with the climb, and in sink
//! an unchopped tone falling toward a groan (Wikipedia, Variometer). It is a square wave from a little
//! oscillator through a small speaker (a piezo disc's resonance, our reading). Beside it, the air over the
//! canopy, louder with speed and rough inside the cloud; the two-stroke when the engine runs; and a
//! finger's knock on the panel (the old habit of tapping an instrument), which the vario answers; the
//! control cables creaking in their pulleys as the stick moves; and, in cloud, the whine of the turn
//! and slip indicator's electric gyro spinning up (a cloud-flying glider's one instrument for blind
//! flight; it spins down again in clear air). Left alone, the pilot turns the vario's volume down, as
//! pilots do on a long glide; a touch turns it back up.

use std::sync::Arc;
use toy_kit::voice::analog::{Ladder, Vco, Wave};
use toy_kit::voice::{put, soft, Ear, Glide, Noise, Pink, Strike, Svf};
use toy_kit::Synth;

/// What the flight tells the cockpit.
#[derive(Default)]
pub struct Ears {
    /// The variometer's reading (m/s).
    pub climb: Ear,
    /// Airspeed (m/s).
    pub speed: Ear,
    /// How deep in cloud (0..1), and the engine (0 off .. 1 running).
    pub cloud: Ear,
    pub motor: Ear,
    /// Knocks on the panel not yet heard.
    pub knocks: Ear,
    /// The bank (-1 .. 1): the air's hiss leans with it, and its changes creak the cables.
    pub bank: Ear,
    /// Seconds since a finger last touched.
    pub idle: Ear,
}

pub struct Sound {
    pub ears: Arc<Ears>,
}

impl Default for Sound {
    fn default() -> Self {
        Sound {
            ears: Arc::new(Ears::default()),
        }
    }
}

impl Sound {
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Cockpit {
            ears: self.ears.clone(),
            tone: Vco::default(),
            chop: 0.0,
            pitch: Glide { v: 700.0 },
            gate: Glide::default(),
            speaker: Svf::default(),
            body: Svf::default(),
            noise: Noise::new(0x6107),
            pink: Pink::default(),
            air: Svf::default(),
            gust: Glide::default(),
            gust_to: 0.0,
            gust_t: 0.0,
            engine: Vco::default(),
            engine_f: Ladder::default(),
            motor: Glide::default(),
            knock: Strike::default(),
            knock_f: Svf::default(),
            chirp: Strike::default(),
            level: Glide::default(),
            speed: Glide { v: 25.0 },
            cloud: Glide::default(),
            volume: Glide { v: 1.0 },
            last_bank: 0.0,
            creak: Svf::default(),
            creak2: Svf::default(),
            gyro: Glide::default(),
            gyro_osc: Vco::default(),
            gyro_f: Svf::default(),
        })
    }
}

struct Cockpit {
    ears: Arc<Ears>,
    tone: Vco,
    chop: f32,
    pitch: Glide,
    gate: Glide,
    speaker: Svf,
    body: Svf,
    noise: Noise,
    pink: Pink,
    air: Svf,
    gust: Glide,
    gust_to: f32,
    gust_t: f32,
    engine: Vco,
    engine_f: Ladder,
    motor: Glide,
    knock: Strike,
    knock_f: Svf,
    chirp: Strike,
    level: Glide,
    speed: Glide,
    cloud: Glide,
    volume: Glide,
    last_bank: f32,
    creak: Svf,
    creak2: Svf,
    gyro: Glide,
    gyro_osc: Vco,
    gyro_f: Svf,
}

/// The vario's volume after `idle` seconds untouched: full, then turned down to a murmur.
fn volume(idle: f32) -> f32 {
    let t = ((idle - 20.0) / 6.0).clamp(0.0, 1.0);
    1.0 - 0.75 * t
}

/// The vario's tone for a climb (m/s): its pitch (Hz), whether it is chopped, the chops a second.
fn vario(climb: f32) -> (f32, f32, f32) {
    let c = if climb.is_finite() { climb } else { 0.0 };
    if c > 0.25 {
        ((640.0 + 240.0 * c).min(2600.0), 1.0, 1.6 + 2.1 * c.min(6.0))
    } else if c < -1.3 {
        ((420.0 + 70.0 * (c + 1.3)).max(160.0), 0.0, 0.0)
    } else {
        (600.0, -1.0, 0.0)
    }
}

impl Synth for Cockpit {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let ch = channels.max(1);
        let climb = self.ears.climb.get();
        let speed_to = self.ears.speed.get().clamp(0.0, 60.0);
        let cloud_to = self.ears.cloud.get().clamp(0.0, 1.0);
        let motor_to = self.ears.motor.get().clamp(0.0, 1.0);
        let bank = self.ears.bank.get().clamp(-1.0, 1.0);
        let knocks = self.ears.knocks.take();
        if knocks > 0.0 {
            self.knock.start(0.001, 0.09);
            self.chirp.start(0.004, 0.22);
        }
        let (hz, mode, chops) = vario(climb);
        // the cables: clicks as often as the stick moves fast
        let block = out.len() as f32 / ch as f32 / sr;
        let bank_rate = if block > 0.0 {
            ((bank - self.last_bank).abs() / block).min(6.0)
        } else {
            0.0
        };
        self.last_bank = bank;
        let clicks = 90.0 * bank_rate;
        let vol_to = volume(self.ears.idle.get());
        let gyro_to = (cloud_to > 0.05) as u8 as f32;
        let slow = Glide::rate(0.08, sr);
        let tick = Glide::rate(0.004, sr);
        for frame in out.chunks_mut(ch) {
            let speed = self.speed.to(speed_to, slow);
            let cloud = self.cloud.to(cloud_to, slow);
            let motor = self.motor.to(motor_to, Glide::rate(0.6, sr));
            // the vario: a square through the little speaker
            self.chop = (self.chop + chops / sr).fract();
            let on = match mode {
                m if m > 0.5 => (self.chop < 0.55) as u8 as f32,
                m if m > -0.5 => 0.75,
                _ => 0.0,
            };
            let chirp = self.chirp.tick(sr);
            let gate = self.gate.to(on.max(chirp), tick);
            let f = self
                .pitch
                .to(hz * (1.0 + 0.5 * chirp), Glide::rate(0.03, sr));
            let sq = self.tone.tick(Wave::Pulse(50), f, sr);
            let spk = self.speaker.tick(sq, 2900.0, 0.9, sr).band;
            let vol = self.volume.to(
                vol_to,
                Glide::rate(if vol_to < self.volume.v { 3.0 } else { 0.08 }, sr),
            );
            let vario = (0.4 * sq + 0.6 * spk) * gate * 0.13 * vol;
            // the cables: a click now and then, rung in the fuselage's tubes
            let click = if self.noise.uniform() < clicks / sr {
                self.noise.white() * 4.0
            } else {
                0.0
            };
            let cr = self.creak.tick(click, 1150.0, 0.96, sr).band
                + 0.6 * self.creak2.tick(click, 2480.0, 0.94, sr).band;
            let creak = cr * 0.12;
            // the gyro: spins up in a few seconds on entering cloud, down slowly in clear air
            let spin = self.gyro.to(
                gyro_to,
                Glide::rate(if gyro_to > 0.5 { 2.5 } else { 7.0 }, sr),
            );
            let gw = self.gyro_osc.tick(Wave::Triangle, 40.0 + 360.0 * spin, sr);
            let gyro = self.gyro_f.tick(gw, 1400.0, 0.5, sr).low * spin * spin * 0.05;
            // the air over the canopy: louder and brighter with speed, rough in cloud
            self.gust_t -= 1.0 / sr;
            if self.gust_t <= 0.0 {
                self.gust_t = 0.05 + 0.25 * self.noise.uniform();
                self.gust_to = self.noise.uniform() * cloud;
            }
            let gust = self.gust.to(self.gust_to, Glide::rate(0.05, sr));
            let w = self.pink.tick(self.noise.white());
            let a = self
                .air
                .tick(w, 180.0 + 28.0 * speed + 900.0 * gust, 0.7, sr);
            let k = (speed / 25.0).powi(2);
            let air = (a.low * 0.9 + a.band * 0.5) * (0.10 * k + 0.25 * gust);
            // the engine: a two-stroke's pulses, about 95 a second, through its muffler
            let e = self.engine.tick(Wave::Pulse(18), 94.0 + 6.0 * motor, sr);
            let eng = self.engine_f.tick(e, 700.0, 0.35, sr) * motor * 0.22;
            // a knock on the panel
            let kn = self.knock.tick(sr);
            let thud = self.knock_f.tick(self.noise.white(), 320.0, 0.5, sr).band * kn * 0.9;
            let body = self.body.tick(thud, 140.0, 0.3, sr).band * 0.6;
            let lvl = self.level.to(1.0, Glide::rate(0.5, sr));
            let mono = (vario + eng + thud + body + creak + gyro) * lvl;
            let (al, ar) = (1.0 - 0.35 * bank, 1.0 + 0.35 * bank);
            put(frame, soft(mono + air * al), soft(mono + air * ar));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lift_chirps_higher_and_faster() {
        let (a, _, ca) = vario(1.0);
        let (b, _, cb) = vario(3.0);
        assert!(b > a && cb > ca);
        assert_eq!(vario(0.0).1, -1.0);
        assert_eq!(vario(-3.0).1, 0.0);
        assert!(vario(f32::NAN).0.is_finite());
        assert_eq!(volume(0.0), 1.0);
        assert!(volume(60.0) < 0.3);
    }
}
