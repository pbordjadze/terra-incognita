//! The sound of a Victorian parlour with the zoetrope turning: the drum on its spindle and the air its slits
//! chop; a cylinder music box whose pins are the strip's drawings, so each drawing the slits show plucks its
//! row of the steel comb (spun faster the tune runs faster, backward it runs backward, stopped it stops);
//! and, for the birds, the two voices of the singing-bird automata of the same parlours (Bontems, Paris):
//! the piston flute's whistle, rising and falling on its cam, for his sky-pointing whistle, and the bellows
//! blown past a metal tongue for her honk.

use crate::pose::{Dance, FRAMES};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{self, Noise, OnePole, Svf};
use toy_kit::Synth;

/// Each dance's tune as the comb's rows, one row a drawing (MIDI notes; 0 is no pin). D major.
const TUNES: [[[u8; 2]; FRAMES]; 4] = [
    // the parade: a step on each foot lifted (drawings 3 and 10), a lilt between
    [
        [78, 0],
        [0, 0],
        [74, 0],
        [62, 69],
        [0, 0],
        [76, 0],
        [0, 0],
        [74, 0],
        [0, 0],
        [73, 0],
        [57, 64],
        [0, 0],
        [69, 0],
    ],
    // sky pointing: up to the held top while he points, and down again
    [
        [74, 0],
        [0, 0],
        [78, 0],
        [81, 74],
        [0, 0],
        [86, 0],
        [0, 0],
        [85, 0],
        [0, 0],
        [81, 0],
        [0, 0],
        [78, 0],
        [0, 0],
    ],
    // the twig: a bow down, the carrying, a chord as it is laid at her feet
    [
        [81, 0],
        [78, 0],
        [74, 0],
        [0, 0],
        [71, 0],
        [74, 0],
        [76, 0],
        [78, 0],
        [0, 0],
        [74, 81],
        [86, 0],
        [0, 0],
        [69, 0],
    ],
    // fishing: the glide over, the fall, the splash
    [
        [81, 0],
        [0, 0],
        [83, 0],
        [0, 0],
        [81, 0],
        [0, 0],
        [86, 81],
        [78, 0],
        [74, 0],
        [69, 62],
        [74, 78],
        [0, 0],
        [0, 0],
    ],
];

#[derive(Default, Clone, Copy)]
struct Levels {
    angle: f64,
    speed: f64,
    dance: u32,
    answered: bool,
    /// a strip changed (counted), a finger's touch (counted)
    changed: u32,
    touched: u32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Levels>>);

impl Sound {
    pub fn set(&self, angle: f64, speed: f64, dance: Dance, answered: bool) {
        if let Ok(mut l) = self.0.lock() {
            l.angle = angle;
            l.speed = speed;
            l.dance = dance.index();
            l.answered = answered;
        }
    }
    pub fn changed(&self) {
        if let Ok(mut l) = self.0.lock() {
            l.changed = l.changed.wrapping_add(1);
        }
    }
    pub fn touched(&self) {
        if let Ok(mut l) = self.0.lock() {
            l.touched = l.touched.wrapping_add(1);
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            shared: self.0.clone(),
            now: Levels::default(),
            angle: None,
            tines: [Tine::default(); 12],
            next: 0,
            noise: Noise::new(0x0B00_B1E5),
            rumble: [OnePole::default(), OnePole::default()],
            air: Svf::default(),
            rustle: 0.0,
            hp: OnePole::default(),
            flute: Flute::default(),
            reed: Reed::default(),
            room: Room::new(),
            heard: (0, 0),
        })
    }
}

/// The frame a centred eye sees when the drum stands at `angle` (drum.wgsl's `strip`, for the ray straight
/// through: the far wall at π).
pub fn frame_at(angle: f64) -> usize {
    let a = (std::f64::consts::PI - angle).rem_euclid(std::f64::consts::TAU);
    let s = 1.0 - a / std::f64::consts::TAU;
    ((s * FRAMES as f64).floor() as usize).min(FRAMES - 1)
}

/// One tooth of the comb, plucked: its tone and the higher, inharmonic mode a clamped steel tine has
/// (6.27 times the first), dying away, the bass teeth longer.
#[derive(Clone, Copy, Default)]
struct Tine {
    hz: f32,
    ph: [f32; 2],
    amp: f32,
    decay: f32,
    click: f32,
}

impl Tine {
    fn tick(&mut self, sr: f32) -> f32 {
        if self.amp < 1e-5 {
            return 0.0;
        }
        self.ph[0] = (self.ph[0] + self.hz / sr).fract();
        self.ph[1] = (self.ph[1] + self.hz * 6.27 / sr).fract();
        let s =
            voice::sine(self.ph[0]) + 0.35 * voice::sine(self.ph[1]) * (self.click * 4.0).min(1.0);
        self.amp *= self.decay;
        self.click *= 0.9993;
        s * self.amp
    }
}

/// The piston flute: a bellows-blown whistle whose piston glides it up and down on its cam.
#[derive(Default)]
struct Flute {
    ph: f32,
    hz: f32,
    level: f32,
    t: f32,
}

/// The bellows past a metal tongue: a buzzing reed, short.
#[derive(Default)]
struct Reed {
    ph: f32,
    env: f32,
    hz: f32,
    band: Svf,
}

/// A small papered parlour: two short reflections each side.
struct Room {
    buf: Vec<f32>,
    at: usize,
}

impl Room {
    fn new() -> Room {
        Room {
            buf: vec![0.0; 4096],
            at: 0,
        }
    }
    fn tick(&mut self, x: f32) -> (f32, f32) {
        let n = self.buf.len();
        let tap = |d: usize| self.buf[(self.at + n - d) % n];
        let l = tap(911) * 0.22 + tap(2203) * 0.12;
        let r = tap(1307) * 0.2 + tap(2797) * 0.11;
        self.buf[self.at] = voice::rest(x + (l + r) * 0.3);
        self.at = (self.at + 1) % n;
        (l, r)
    }
}

struct Voice {
    shared: Arc<Mutex<Levels>>,
    now: Levels,
    /// the drum's angle as the music box follows it
    angle: Option<f64>,
    tines: [Tine; 12],
    next: usize,
    noise: Noise,
    rumble: [OnePole; 2],
    air: Svf,
    rustle: f32,
    hp: OnePole,
    flute: Flute,
    reed: Reed,
    room: Room,
    heard: (u32, u32),
}

fn midi(n: u8) -> f32 {
    440.0 * 2f32.powf((n as f32 - 69.0) / 12.0)
}

impl Voice {
    fn pluck(&mut self, note: u8, loud: f32, sr: f32) {
        if note == 0 {
            return;
        }
        let hz = midi(note);
        let secs = (2.6 - (hz - 150.0) / 900.0).clamp(0.8, 2.6);
        let i = self.next;
        self.next = (i + 1) % self.tines.len();
        self.tines[i] = Tine {
            hz,
            ph: [0.0, 0.25],
            amp: 0.16 * loud,
            decay: (-6.9 / (secs * sr)).exp(),
            click: 1.0,
        };
    }

    /// A drawing came up in the slits: its row of the comb, and the birds' voices on theirs.
    fn drawing(&mut self, frame: usize, sr: f32) {
        let d = (self.now.dance as usize).min(TUNES.len() - 1);
        let loud = (self.now.speed.abs() as f32 / 3.0).clamp(0.35, 1.0);
        let row = TUNES[d][frame];
        self.pluck(row[0], loud, sr);
        self.pluck(row[1], loud * 0.8, sr);
        // her honk, on her bill's opening in sky pointing, and on her bow to the twig
        let honk = self.now.answered
            && ((d == 1 && (frame == 5 || frame == 8)) || (d == 2 && frame == 11));
        if honk {
            self.reed.env = 1.0;
            self.reed.hz = if frame == 8 { 196.0 } else { 220.0 };
        }
    }

    fn follow(&mut self, sr: f32) {
        let step = std::f64::consts::TAU / FRAMES as f64;
        let target = self.now.angle;
        let a = match self.angle {
            Some(a) if (target - a).abs() < 3.0 => {
                a + self.now.speed / sr as f64 + (target - a) * 0.0005
            }
            _ => target,
        };
        if let Some(before) = self.angle {
            let (k0, k1) = ((before / step).floor() as i64, (a / step).floor() as i64);
            if k0 != k1 && (k1 - k0).abs() < 4 {
                let m = if k1 > k0 { k1 } else { k0 };
                self.drawing(frame_at(m as f64 * step + step * 0.5), sr);
            }
        }
        self.angle = Some(a);
    }

    fn whistle(&mut self, sr: f32) -> f32 {
        // he whistles while the drum shows him pointing (drawings 3 to 10 of the sky-pointing strip)
        let f = self.angle.map(frame_at).unwrap_or(0);
        let on = self.now.dance == 1 && (3..=10).contains(&f);
        let moving = (self.now.speed.abs() as f32 / 2.0).min(1.0);
        let aim = if on { moving } else { 0.0 };
        let fl = &mut self.flute;
        fl.level += (aim - fl.level) * if aim > fl.level { 0.0015 } else { 0.0006 };
        if fl.level < 1e-4 {
            fl.t = 0.0;
            return 0.0;
        }
        fl.t += 1.0 / sr;
        // the cam: a rise, a long held note with the bellows' tremble, a fall
        let cam = 1650.0 + 700.0 * (1.0 - (-fl.t * 5.0).exp())
            - 300.0 * (fl.t * 0.9).min(1.0) * (fl.t * 0.9).min(1.0);
        fl.hz += (cam - fl.hz) * 0.01;
        let trem = 1.0 + 0.012 * (fl.t * 31.0).sin();
        fl.ph = (fl.ph + fl.hz * trem / sr).fract();
        let breath = self.noise.white() * 0.08;
        (voice::sine(fl.ph) + breath) * fl.level * 0.11
    }

    fn honk(&mut self, sr: f32) -> f32 {
        let r = &mut self.reed;
        if r.env < 1e-4 {
            return 0.0;
        }
        r.env *= (-1.0 / (0.16 * sr)).exp();
        r.ph = (r.ph + r.hz / sr).fract();
        let buzz = if r.ph < 0.18 { 1.0 } else { -0.22 };
        let o = r.band.tick(buzz, 900.0, 0.7, sr);
        (o.band * 0.6 + o.low * 0.25) * r.env.min(0.6) * 0.5
    }

    fn sample(&mut self, sr: f32) -> (f32, f32) {
        self.follow(sr);
        let n = self.noise.white();
        let w = self.now.speed.abs() as f32;
        let turn = (w / 6.0).min(1.3);
        // the spindle's rumble, once round a turn heavier, and the air the slits chop
        let rev = self.angle.unwrap_or(0.0) as f32;
        let low = self.rumble[0].low(n, 90.0, sr);
        let low = self.rumble[1].low(low, 90.0, sr) * (1.0 + 0.4 * rev.sin()) * turn * 1.4;
        let chop = (rev * 13.0).sin().max(0.0);
        let air = self.air.tick(n, 1100.0, 1.4, sr).band * chop * turn * 0.05;
        let mut comb = 0.0;
        for i in 0..self.tines.len() {
            comb += self.tines[i].tick(sr);
        }
        // a strip slid in: paper on tin
        self.rustle *= (-1.0 / (0.2 * sr)).exp();
        let hiss = n - self.hp.low(n, 2500.0, sr);
        let rustle = hiss * self.rustle * 0.12;
        let birds = self.whistle(sr) + self.honk(sr);
        let dry = comb + birds + rustle;
        let (rl, rr) = self.room.tick(dry);
        let bed = low + air;
        (dry * 0.95 + bed + rl, dry + bed * 0.9 + rr)
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let target = self.shared.lock().map(|l| *l).unwrap_or_default();
        let sr = rate as f32;
        if target.changed != self.heard.0 {
            self.rustle = 1.0;
        }
        if target.touched != self.heard.1 {
            // a finger on the drum: a pin plucks the comb's top at once
            self.pluck(86, 0.8, sr);
        }
        self.heard = (target.changed, target.touched);
        self.now = target;
        for frame in out.chunks_mut(channels.max(1)) {
            let (l, r) = self.sample(sr);
            voice::put(frame, voice::soft(l * 1.05), voice::soft(r * 1.05));
        }
    }
}
