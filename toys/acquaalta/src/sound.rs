//! What the hall heard: Paulin's piano (`piano.rs`) and the effects Reynaud's band set off by itself:
//! silver tabs on the band closed a circuit as they passed, and an electromagnet struck a small drum or
//! sounded a buzzer. Here the band's tabs strike the drum when a board is set down, roll it when the gates
//! go up, and sound a water warbler (the theatre's bird whistle, half full of water) as the drains boil; the
//! sirens are a hand-cranked disc siren, the kind the city's first electro-mechanical ones replaced,
//! giving the attention call and then one tone for each 10 cm over 110, rising; and the finger cranks a
//! wind machine (the theatre's aeoliphone: a slatted drum turning against canvas), so the sirocco is heard
//! the moment it's held. Under it all, faintly, the band's perforations clicking over the drum's teeth.
//!
//! A small room's reverberation (the Musée Grévin's Cabinet fantastique) over everything.

use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

use crate::piano::{Mood, Piano};

/// What the scene is doing, as the sound needs it.
#[derive(Clone, Copy, Default)]
pub struct Cue {
    pub wind: f32,
    pub push: f32,
    pub held: bool,
    pub level: f32,
    pub deep: f32,
    pub bubbling: f32,
    pub walkers: f32,
}

#[derive(Default)]
struct Shared {
    cue: Cue,
    /// events, each a count that goes up when it happens
    sirens: (u32, u32),
    gates: u32,
    thump: u32,
    flush: u32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn set(&self, cue: Cue) {
        if let Ok(mut s) = self.0.lock() {
            s.cue = cue;
        }
    }
    /// The sirens, `n` tones after the call.
    pub fn sirens(&self, n: u32) {
        if let Ok(mut s) = self.0.lock() {
            s.sirens = (s.sirens.0 + 1, n);
        }
    }
    pub fn gates(&self, _up: bool) {
        if let Ok(mut s) = self.0.lock() {
            s.gates += 1;
        }
    }
    pub fn thump(&self) {
        if let Ok(mut s) = self.0.lock() {
            s.thump += 1;
        }
    }
    pub fn flush(&self) {
        if let Ok(mut s) = self.0.lock() {
            s.flush += 1;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// The disc siren's programme: the call (a long rise), then the tones.
struct Siren {
    t: f32,
    tones: u32,
    phase: f32,
    pitch: f32,
    on: bool,
}

impl Siren {
    /// Its pitch and loudness at `t` seconds into the programme, or None when done.
    fn shape(&self) -> Option<(f32, f32)> {
        let t = self.t;
        // the attention call: the disc spun up from rest, rising and opening, held, let go
        if t < 4.2 {
            let rise = (t / 3.0).min(1.0);
            let f = 150.0 + 300.0 * (rise * (2.0 - rise));
            let a = (t / 0.4).min(1.0) * if t > 3.6 { (4.2 - t) / 0.6 } else { 1.0 };
            return Some((f, a));
        }
        // then a tone per step, each a little higher: 110, 120, 130, 140 cm
        let k = ((t - 4.8) / 1.6).floor();
        if t < 4.8 || k < 0.0 {
            return Some((150.0, 0.0));
        }
        if k as u32 >= self.tones {
            return None;
        }
        let local = t - 4.8 - k * 1.6;
        let f = [440.0, 495.0, 556.0, 660.0][(k as usize).min(3)];
        // each tone: the crank catches it with a short glide up into the note
        let glide = (local / 0.15).min(1.0);
        let a = (local / 0.08).min(1.0) * ((1.25 - local) / 0.12).clamp(0.0, 1.0);
        Some((f * (0.93 + 0.07 * glide), a))
    }
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    seen: (u32, u32, u32, u32),
    cue: Cue,
    piano: Option<Piano>,
    rate: f32,
    seed: u32,
    // the wind machine: its crank's speed, the drum's angle, filters
    crank: f32,
    angle: f32,
    wf: [f32; 4],
    siren: Siren,
    siren_echo: Vec<f32>,
    echo_at: usize,
    // the drum: a struck membrane (two modes) and its snares' rattle
    drum: [f32; 4],
    drum_hit: f32,
    roll: f32,
    roll_at: f32,
    // the warbler's warble
    warble: f32,
    trill: f32,
    gate: f32,
    // the projector's click
    click: f32,
    click_env: f32,
    room: Room,
    t: f64,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            seen: (0, 0, 0, 0),
            cue: Cue::default(),
            piano: Some(Piano::new(48000.0)),
            rate: 48000.0,
            seed: 0xAC0A_1892,
            crank: 0.0,
            angle: 0.0,
            wf: [0.0; 4],
            siren: Siren {
                t: 99.0,
                tones: 0,
                phase: 0.0,
                pitch: 150.0,
                on: false,
            },
            siren_echo: vec![0.0; 48000],
            echo_at: 0,
            drum: [0.0; 4],
            drum_hit: 0.0,
            roll: 0.0,
            roll_at: 0.0,
            warble: 0.0,
            trill: 0.0,
            gate: 0.0,
            click: 0.0,
            click_env: 0.0,
            room: Room::new(48000.0),
            t: 0.0,
        }
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// Takes what happened since the last block.
    fn events(&mut self) {
        // never wait on the game's thread: a block that finds the lock taken takes the cues next time
        let Ok(s) = self.shared.try_lock() else {
            return;
        };
        self.cue = s.cue;
        if s.sirens.0 != self.seen.0 {
            self.seen.0 = s.sirens.0;
            self.siren = Siren {
                t: 0.0,
                tones: s.sirens.1.max(1),
                phase: 0.0,
                pitch: 150.0,
                on: true,
            };
            // the pianist stops for the sirens, unless the storm is blowing: then the tremolo plays on under them
            if let Some(p) = self.piano.as_mut() {
                if !s.cue.held {
                    p.rest = 4.8 + 1.6 * s.sirens.1 as f64 + 0.6;
                }
            }
        }
        if s.gates != self.seen.1 {
            self.seen.1 = s.gates;
            self.roll = 2.2;
        }
        if s.thump != self.seen.2 {
            self.seen.2 = s.thump;
            self.drum_hit = 1.0;
        }
        if s.flush != self.seen.3 {
            self.seen.3 = s.flush;
            self.roll = self.roll.max(0.6);
        }
    }

    /// The wind machine: a slatted wooden drum cranked against a sheet of canvas. The crank follows the
    /// finger at once; each slat drags the canvas in a whoosh, so the sound comes in strokes, faster and
    /// higher as the drum spins up (a resonant band, the canvas's own note, rising with the speed), and the
    /// drum's axle knocks once a turn.
    fn wind(&mut self, n: f32) -> f32 {
        let want = self.cue.wind.max(self.cue.push);
        let k = if want > self.crank { 0.0009 } else { 0.00012 };
        // (each recursion here comes to rest at zero once quiet, never in slow subnormal numbers)
        self.crank = rest(self.crank + (want - self.crank) * k);
        let speed = self.crank;
        let turns = (0.3 + 2.6 * speed) / self.rate; // turns a sample
        let before = self.angle;
        self.angle += turns * 8.0; // eight slats a turn
                                   // a slat's stroke: a quick swell as it bites the canvas, a longer fall as it lets go
        let ph = self.angle.fract();
        let stroke = if ph < 0.25 {
            ph / 0.25
        } else {
            ((1.0 - ph) / 0.75).powf(1.6)
        };
        let slat = 0.15 + 0.85 * stroke;
        // the canvas's note: a resonant band (a state-variable filter) from about 300 Hz to 1.5 kHz
        let fc = 280.0 + 1250.0 * speed * (0.92 + 0.08 * stroke);
        let f = 2.0 * (std::f32::consts::PI * fc / self.rate).sin();
        let q = 0.32;
        let high = n - self.wf[0] - q * self.wf[1];
        self.wf[1] = rest(self.wf[1] + f * high);
        self.wf[0] = rest(self.wf[0] + f * self.wf[1]);
        let band = self.wf[1].clamp(-4.0, 4.0);
        // the axle's knock, once a turn (a low, damped wooden note)
        if (self.angle / 8.0).floor() > (before / 8.0).floor() {
            self.wf[2] = 1.0;
        }
        self.wf[2] = rest(self.wf[2] * 0.9985);
        self.wf[3] =
            (self.wf[3] + 2.0 * std::f32::consts::PI * 95.0 / self.rate) % std::f32::consts::TAU;
        let knock = self.wf[2] * self.wf[2] * self.wf[3].sin() * 0.25 * speed;
        band * slat * speed * 0.9 + knock
    }

    /// The disc siren: a pulse of air each time a hole passes the jet, a buzzy, hollow tone, with the
    /// Piazza's arcades throwing it back.
    fn siren(&mut self, n: f32) -> f32 {
        let mut x = 0.0;
        if self.siren.on {
            match self.siren.shape() {
                Some((f, a)) => {
                    self.siren.pitch += (f - self.siren.pitch) * 0.002;
                    self.siren.phase = (self.siren.phase + self.siren.pitch / self.rate).fract();
                    let p = self.siren.phase;
                    let pulse = (p * std::f32::consts::TAU).sin().max(0.0).powf(1.6) - 0.32;
                    x = (pulse + n * 0.08) * a * 0.42;
                }
                None => self.siren.on = false,
            }
            self.siren.t += 1.0 / self.rate;
        }
        let len = self.siren_echo.len();
        let d1 = self.siren_echo[(self.echo_at + len - (0.21 * self.rate) as usize) % len];
        let d2 = self.siren_echo[(self.echo_at + len - (0.47 * self.rate) as usize) % len];
        let y = x + 0.35 * d1 + 0.2 * d2;
        self.siren_echo[self.echo_at] = x;
        self.echo_at = (self.echo_at + 1) % len;
        y
    }

    /// The small drum, struck (a board set down) or rolled (the gates; the pigeons going up).
    fn drum(&mut self, n: f32) -> f32 {
        if self.roll > 0.0 {
            self.roll -= 1.0 / self.rate;
            self.roll_at += 22.0 / self.rate;
            if self.roll_at >= 1.0 {
                self.roll_at -= 1.0;
                self.drum_hit = self
                    .drum_hit
                    .max(0.3 + 0.15 * self.roll.min(1.0) + 0.05 * n);
            }
        }
        let hit = self.drum_hit;
        self.drum_hit = 0.0;
        // two membrane modes, rung by the hit
        let w0 = std::f32::consts::TAU * 180.0 / self.rate;
        let w1 = std::f32::consts::TAU * 287.0 / self.rate;
        self.drum[0] += hit * 0.5;
        self.drum[2] += hit * 0.3;
        let (a, b) = (self.drum[0], self.drum[1]);
        self.drum[0] = rest((a * w0.cos() - b * w0.sin()) * 0.9993);
        self.drum[1] = rest((a * w0.sin() + b * w0.cos()) * 0.9993);
        let (c, d) = (self.drum[2], self.drum[3]);
        self.drum[2] = rest((c * w1.cos() - d * w1.sin()) * 0.999);
        self.drum[3] = rest((c * w1.sin() + d * w1.cos()) * 0.999);
        let body = self.drum[0] + self.drum[2];
        body + n * body.abs() * 1.4
    }

    /// The water warbler: a whistle bubbling through water, its pitch trilling as the bubbles break, in
    /// bursts as the drains boil.
    fn warbler(&mut self, n: f32) -> f32 {
        let want = (self.cue.bubbling / 25.0).clamp(0.0, 1.0);
        self.gate = rest(self.gate + (want - self.gate) * 0.0002);
        if self.gate < 0.01 {
            return 0.0;
        }
        self.trill += (24.0 + 8.0 * n) / self.rate;
        let burst = ((self.t * 1.7).sin() * (self.t * 0.63 + 1.0).sin()).max(0.0) as f32;
        let f = 1900.0 + 380.0 * (self.trill * std::f32::consts::TAU).sin() + 120.0 * n;
        self.warble = (self.warble + f / self.rate).fract();
        (self.warble * std::f32::consts::TAU).sin() * self.gate * burst.powf(0.7) * 0.07
    }

    /// The band's perforations over the drum's teeth, twelve to the second.
    fn click(&mut self, n: f32) -> f32 {
        self.click += 12.0 / self.rate;
        if self.click >= 1.0 {
            self.click -= 1.0;
            self.click_env = 1.0;
        }
        self.click_env = rest(self.click_env * 0.992);
        n * self.click_env * 0.012
    }

    fn mood(&mut self) {
        let level = self.cue.level;
        let mood = if self.cue.push > 0.35 || self.cue.wind > 0.6 {
            Mood::Storm
        } else if level > 95.0 {
            Mood::Rising
        } else {
            Mood::Calm
        };
        if let Some(p) = self.piano.as_mut() {
            p.mood = mood;
            // a held finger brings the pianist back in at once, if the sirens had stopped him
            if self.cue.held && p.rest > 0.25 {
                p.rest = 0.25;
            }
        }
    }
}

impl Voice {
    /// Built for 48 kHz in `synth()`; rebuilt for another rate, told first by `prepare` (off the audio
    /// thread), or in `render` if the rate moves mid-stream.
    fn at_rate(&mut self, rate: f64) {
        if self.piano.is_none() || (self.rate - rate as f32).abs() > 1.0 {
            self.rate = rate as f32;
            self.piano = Some(Piano::new(rate as f32));
            self.room = Room::new(rate as f32);
            self.siren_echo = vec![0.0; rate as usize];
            // the write head belongs to the old line: past the new one's end after a drop in rate
            self.echo_at = 0;
        }
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.at_rate(rate);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.at_rate(rate);
        self.events();
        self.mood();
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            let n = self.noise();
            let push = self.cue.push;
            let (pl, pr) = self.piano.as_mut().map_or((0.0, 0.0), |p| p.sample(push));
            let wind = self.wind(n);
            let siren = self.siren(n);
            let drum = self.drum(n);
            let warble = self.warbler(n);
            let click = self.click(n);
            // the wind from the right (south-east) toward the left; the siren from the bell tower, right
            let dry_l = pl + wind * 0.75 + siren * 0.8 + drum * 0.5 + warble * 0.6 + click;
            let dry_r = pr + wind * 1.05 + siren * 1.0 + drum * 0.5 + warble * 0.5 + click;
            let (wl, wr) = self.room.run((dry_l + dry_r) * 0.5);
            let l = soft(dry_l * 0.8 + wl * 0.35);
            let r = soft(dry_r * 0.8 + wr * 0.35);
            if channels >= 2 {
                out[f * channels] = l;
                out[f * channels + 1] = r;
                for c in 2..channels {
                    out[f * channels + c] = 0.0;
                }
            } else if channels == 1 {
                out[f] = 0.5 * (l + r);
            }
            self.t += 1.0 / rate;
        }
    }
}

/// A small hall: four combs and two all-passes (Schroeder's), slightly different left and right.
struct Room {
    combs: Vec<(Vec<f32>, usize, f32)>,
    alls: Vec<(Vec<f32>, usize)>,
}

impl Room {
    fn new(rate: f32) -> Room {
        let ms = |m: f32| ((m * rate / 1000.0) as usize).max(1);
        Room {
            combs: [29.7, 37.1, 41.1, 43.7, 31.3, 35.9, 39.7, 45.1]
                .iter()
                .map(|&m| (vec![0.0; ms(m)], 0, 0.77))
                .collect(),
            alls: [5.0, 1.7, 5.3, 1.9]
                .iter()
                .map(|&m| (vec![0.0; ms(m)], 0))
                .collect(),
        }
    }

    fn run(&mut self, x: f32) -> (f32, f32) {
        let mut out = [0.0f32; 2];
        for (k, (buf, at, g)) in self.combs.iter_mut().enumerate() {
            let y = buf[*at];
            buf[*at] = rest(x + y * *g);
            *at = (*at + 1) % buf.len();
            out[k / 4] += y * 0.25;
        }
        for (k, (buf, at)) in self.alls.iter_mut().enumerate() {
            let side = k / 2;
            let y = buf[*at];
            let v = out[side] + y * 0.5;
            buf[*at] = rest(v);
            *at = (*at + 1) % buf.len();
            out[side] = y - v * 0.5;
        }
        (out[0], out[1])
    }
}

fn soft(x: f32) -> f32 {
    x / (1.0 + x.abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A device that drops from 48 kHz to 16 kHz mid-echo (a route change) keeps rendering.
    #[test]
    fn echo_survives_a_drop_in_rate() {
        let mut v = Voice::new(Arc::new(Mutex::new(Shared::default())));
        let mut out = vec![0.0f32; 2 * 1000];
        for _ in 0..40 {
            v.render(&mut out, 2, 48000.0);
        }
        assert!(
            v.echo_at >= 16000,
            "the echo's head should be past a 16 kHz line"
        );
        v.render(&mut out, 2, 16000.0);
        v.render(&mut out, 2, 44100.0);
        assert!(out.iter().all(|x| x.is_finite()));
    }
}
