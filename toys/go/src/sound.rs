//! The sound: the stones themselves, close, as in a quiet room, the way a silent film's audience in a
//! 1920s Japanese cinema heard everything that wasn't the picture: live (`SOURCES.md`, The sound). Each
//! stone set on the board is an impact: a half-sine of contact force, shorter the harder it is struck,
//! ringing the kaya block's few low body modes and its surface's bright ones, a shell stone a little
//! brighter and lighter than slate, a hard "thwack" with the small second tap of the stone settling.
//! Fingers in a bowl are many small clicks of stone on stone in a wooden bowl; prisoners dropped into a
//! lid clatter on its thin wood. From the cinema's narimono, the hyoshigi's two wooden clappers mark the
//! game's beginning and, struck faster and faster, its count's end. Between the moves the room is never
//! quite silent: its air, and far off a projector's flutter at sixteen frames a second, as the cinema
//! was. Made from impulses, resonators and noise here; nothing is recorded.

use crate::table::Event;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{self, Noise};
use toy_kit::Synth;

const MAX_EVENTS: usize = 32;
const VOICES: usize = 24;
const MODES: usize = 6;
const PENDING: usize = 96;

#[derive(Default)]
struct Ears {
    events: Vec<Event>,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Ears>>);

impl Sound {
    /// Passes on this frame's events (they queue until the ear takes them).
    pub fn tell(&self, events: &[Event]) {
        if let Ok(mut e) = self.0.lock() {
            for ev in events {
                if e.events.len() < MAX_EVENTS {
                    e.events.push(*ev);
                }
            }
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Room::new(self.0.clone()))
    }
}

/// What kind of knock: its modes (Hz, decay seconds, gain) and its contact.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// Slate on kaya.
    Slate,
    /// Shell on kaya.
    Shell,
    /// Stone on stone in a wooden bowl.
    Bowl,
    /// Stone on a lid's thin wood.
    Lid,
    /// The hyoshigi's clappers.
    Clapper,
}

fn modes(k: Kind) -> [(f32, f32, f32); MODES] {
    match k {
        // the block's low body modes (a heavy board thocks), the surface's bright ones (the click)
        Kind::Slate => [
            (182.0, 0.09, 0.5),
            (431.0, 0.06, 0.6),
            (987.0, 0.035, 0.5),
            (2210.0, 0.022, 0.7),
            (3640.0, 0.014, 0.6),
            (5900.0, 0.008, 0.35),
        ],
        Kind::Shell => [
            (190.0, 0.08, 0.4),
            (452.0, 0.05, 0.5),
            (1060.0, 0.03, 0.5),
            (2480.0, 0.02, 0.75),
            (4100.0, 0.013, 0.7),
            (6700.0, 0.008, 0.45),
        ],
        Kind::Bowl => [
            (760.0, 0.05, 0.4),
            (1530.0, 0.03, 0.4),
            (3200.0, 0.02, 0.7),
            (4800.0, 0.012, 0.6),
            (6900.0, 0.008, 0.5),
            (8800.0, 0.005, 0.3),
        ],
        Kind::Lid => [
            (520.0, 0.06, 0.6),
            (1210.0, 0.04, 0.5),
            (2600.0, 0.025, 0.6),
            (4300.0, 0.015, 0.5),
            (6100.0, 0.009, 0.4),
            (8000.0, 0.006, 0.3),
        ],
        Kind::Clapper => [
            (1480.0, 0.16, 0.8),
            (2360.0, 0.11, 0.6),
            (3710.0, 0.08, 0.5),
            (5230.0, 0.05, 0.4),
            (820.0, 0.1, 0.3),
            (7400.0, 0.03, 0.25),
        ],
    }
}

#[derive(Clone, Copy, Default)]
struct Mode {
    re: f32,
    im: f32,
    c: f32,
    s: f32,
    damp: f32,
    gain: f32,
}

#[derive(Clone, Copy, Default)]
struct Knock {
    modes: [Mode; MODES],
    /// The contact pulse: samples left, its length, its height.
    pulse_left: u32,
    pulse_len: u32,
    amp: f32,
    /// A short breath of noise in the contact (the grit of slate, the scrape of a slide).
    grit: f32,
    pan: (f32, f32),
    on: bool,
}

#[derive(Clone, Copy, Default)]
struct Later {
    at: u32,
    kind: Option<Kind>,
    hard: f32,
    pan: f32,
}

struct Room {
    ears: Arc<Mutex<Ears>>,
    taken: Vec<Event>,
    voices: [Knock; VOICES],
    next: usize,
    pending: [Later; PENDING],
    noise: Noise,
    clock: u32,
    rate: f32,
    /// A small room's few early reflections (a tatami room is quiet), left and right.
    echo: Vec<f32>,
    echo_at: usize,
    lp: [f32; 2],
    /// The room between the stones: its air (pink noise, low and soft, a little different each side),
    /// and far off, the cinema's projector at its sixteen frames a second, its shutter's flutter.
    pink: [voice::Pink; 2],
    air: [f32; 2],
    reel: [f32; 2],
    shutter: f32,
}

impl Room {
    fn new(ears: Arc<Mutex<Ears>>) -> Room {
        Room {
            ears,
            taken: Vec::with_capacity(MAX_EVENTS),
            voices: [Knock::default(); VOICES],
            next: 0,
            pending: [Later::default(); PENDING],
            noise: Noise::new(0x9015_7e5e),
            clock: 0,
            rate: 48_000.0,
            echo: vec![0.0; 2 * 4096],
            echo_at: 0,
            lp: [0.0; 2],
            pink: [voice::Pink::default(), voice::Pink::default()],
            air: [0.0; 2],
            reel: [0.0; 2],
            shutter: 0.0,
        }
    }

    /// A knock now.
    fn knock(&mut self, kind: Kind, hard: f32, pan: f32) {
        let sr = self.rate;
        let hard = hard.clamp(0.05, 1.0);
        let v = &mut self.voices[self.next];
        self.next = (self.next + 1) % VOICES;
        // a harder strike is a shorter contact, so brighter (Hertzian contact: duration falls with speed)
        let contact = match kind {
            Kind::Clapper => 0.00025,
            _ => 0.0009 - 0.0006 * hard,
        };
        v.pulse_len = (contact * sr).max(2.0) as u32;
        v.pulse_left = v.pulse_len;
        v.amp = hard * hard * 0.9 + 0.05;
        v.grit = if kind == Kind::Slate { 0.35 } else { 0.15 };
        v.pan = voice::pan(pan * 0.6);
        let bright = 0.5 + 0.5 * hard;
        for (m, (hz, decay, gain)) in v.modes.iter_mut().zip(modes(kind)) {
            let hz = hz.min(sr * 0.45);
            let w = std::f32::consts::TAU * hz / sr;
            m.c = w.cos();
            m.s = w.sin();
            m.damp = (-1.0 / (decay * sr)).exp();
            // the bright modes speak only when struck hard
            m.gain = gain * if hz > 2000.0 { bright } else { 1.0 };
            m.re = 0.0;
            m.im = 0.0;
        }
        v.on = true;
    }

    fn later(&mut self, after_s: f32, kind: Kind, hard: f32, pan: f32) {
        let at = self.clock.wrapping_add((after_s * self.rate) as u32);
        if let Some(slot) = self.pending.iter_mut().find(|l| l.kind.is_none()) {
            *slot = Later {
                at,
                kind: Some(kind),
                hard,
                pan,
            };
        }
    }

    /// The count's end: the clappers struck faster and faster, then a last pair.
    fn clappers(&mut self) {
        let mut t = 0.0;
        let mut gap = 0.32;
        for _ in 0..12 {
            self.later(t, Kind::Clapper, 0.7, 0.0);
            t += gap;
            gap = (gap * 0.8).max(0.06);
        }
        self.later(t + 0.4, Kind::Clapper, 1.0, 0.0);
        self.later(t + 0.65, Kind::Clapper, 1.0, 0.0);
    }

    fn hear(&mut self, e: Event) {
        match e {
            Event::Click { hard, white, pan } => {
                let kind = if white { Kind::Shell } else { Kind::Slate };
                self.knock(kind, hard, pan);
                if hard > 0.6 {
                    // the stone settles: a little second tap
                    self.later(0.011 + 0.004 * (1.0 - hard), kind, hard * 0.25, pan);
                }
            }
            Event::Rattle { seat } => {
                let pan = if seat == 0 { 0.3 } else { -0.3 };
                for i in 0..9 {
                    let r = self.noise.uniform();
                    self.later(i as f32 * 0.016 + r * 0.01, Kind::Bowl, 0.15 + 0.2 * r, pan);
                }
            }
            Event::Lid { seat, n } => {
                let pan = if seat == 0 { -0.2 } else { 0.2 };
                for i in 0..n.clamp(1, 12) {
                    let r = self.noise.uniform();
                    self.later(
                        0.3 + i as f32 * 0.05 + r * 0.02,
                        Kind::Lid,
                        0.35 + 0.3 * r,
                        pan,
                    );
                }
            }
            Event::Pass { seat } => {
                let pan = if seat == 0 { 0.1 } else { -0.1 };
                self.later(0.05, Kind::Bowl, 0.3, pan);
            }
            Event::Slide => {
                for i in 0..4 {
                    self.later(i as f32 * 0.03, Kind::Bowl, 0.12, 0.0);
                }
            }
            Event::Fill { white, pan } => {
                let kind = if white { Kind::Shell } else { Kind::Slate };
                self.knock(kind, 0.4, pan);
            }
            Event::Mark => self.knock(Kind::Bowl, 0.25, 0.0),
            // a paper counter laid on the mat: a soft, dry tap
            Event::Tally { pan, .. } => self.knock(Kind::Lid, 0.18, pan),
            Event::Incense { level, .. } => {
                self.knock(Kind::Lid, 0.2 + 0.15 * level.min(2) as f32, 0.0)
            }
            Event::Result(_) => self.clappers(),
            Event::Begin => {
                self.knock(Kind::Clapper, 0.9, 0.0);
                self.later(0.22, Kind::Clapper, 0.9, 0.0);
            }
        }
    }

    /// The quiet room: never silent between moves.
    fn room(&mut self) -> (f32, f32) {
        let sr = self.rate;
        let a = 1.0 - (-std::f32::consts::TAU * 260.0 / sr).exp();
        let b = 1.0 - (-std::f32::consts::TAU * 2600.0 / sr).exp();
        let mut out = [0.0; 2];
        self.shutter = (self.shutter + 16.0 / sr).fract();
        // the shutter's blade passes twice a frame: a soft flutter, not a click
        let blade = (std::f32::consts::TAU * 2.0 * self.shutter).sin();
        let flutter = 0.55 + 0.45 * blade * blade;
        for (c, o) in out.iter_mut().enumerate() {
            let w = self.noise.white();
            let p = self.pink[c].tick(w);
            self.air[c] = voice::rest(self.air[c] + (p - self.air[c]) * a);
            // the reel's hiss: what's above the air's low band, softened
            self.reel[c] = voice::rest(self.reel[c] + (w - self.reel[c]) * b);
            let hiss = self.reel[c] - self.air[c];
            *o = self.air[c] * 0.012 + hiss * 0.0035 * flutter;
        }
        (out[0], out[1])
    }

    fn sample(&mut self) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        for v in &mut self.voices {
            if !v.on {
                continue;
            }
            let mut x = 0.0;
            if v.pulse_left > 0 {
                let k = 1.0 - v.pulse_left as f32 / v.pulse_len as f32;
                x = (std::f32::consts::PI * k).sin() * v.amp;
                x += self.noise.white() * v.grit * v.amp;
                v.pulse_left -= 1;
            }
            let mut y = 0.0;
            let mut alive = v.pulse_left > 0;
            for m in &mut v.modes {
                let re = (m.re * m.c - m.im * m.s) * m.damp + x;
                let im = (m.re * m.s + m.im * m.c) * m.damp;
                m.re = voice::rest(re);
                m.im = voice::rest(im);
                y += m.im * m.gain;
                alive |= m.re != 0.0 || m.im != 0.0;
            }
            v.on = alive;
            l += y * v.pan.0;
            r += y * v.pan.1;
        }
        (l, r)
    }
}

impl Synth for Room {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.rate = rate.clamp(8_000.0, 192_000.0) as f32;
        if let Ok(mut e) = self.ears.try_lock() {
            std::mem::swap(&mut self.taken, &mut e.events);
        }
        for i in 0..self.taken.len() {
            let ev = self.taken[i];
            self.hear(ev);
        }
        self.taken.clear();
        let ch = channels.max(1);
        let n = self.echo.len() / 2;
        let d1 = ((0.011 * self.rate) as usize).min(n - 1);
        let d2 = ((0.017 * self.rate) as usize).min(n - 1);
        for frame in out.chunks_mut(ch) {
            for k in 0..PENDING {
                let p = self.pending[k];
                if let Some(kind) = p.kind {
                    if self.clock.wrapping_sub(p.at) < u32::MAX / 2 {
                        self.pending[k].kind = None;
                        self.knock(kind, p.hard, p.pan);
                    }
                }
            }
            let (l, r) = self.sample();
            // the room: two early reflections, softened, crossed
            let at = self.echo_at;
            let el = self.echo[2 * ((at + n - d1) % n)];
            let er = self.echo[2 * ((at + n - d2) % n) + 1];
            self.lp[0] = voice::rest(self.lp[0] + (er - self.lp[0]) * 0.3);
            self.lp[1] = voice::rest(self.lp[1] + (el - self.lp[1]) * 0.3);
            let ol = l + self.lp[0] * 0.22;
            let or = r + self.lp[1] * 0.22;
            self.echo[2 * at] = voice::rest(l + self.lp[0] * 0.3);
            self.echo[2 * at + 1] = voice::rest(r + self.lp[1] * 0.3);
            self.echo_at = (at + 1) % n;
            self.clock = self.clock.wrapping_add(1);
            let (al, ar) = self.room();
            voice::put(
                frame,
                voice::soft(ol * 0.17 + al),
                voice::soft(or * 0.17 + ar),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_rings_and_comes_to_rest() {
        let s = Sound::default();
        let mut synth = s.synth();
        s.tell(&[Event::Click {
            hard: 1.0,
            white: false,
            pan: 0.0,
        }]);
        let mut buf = vec![0.0f32; 2 * 4800];
        synth.render(&mut buf, 2, 48_000.0);
        let peak = buf.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(peak > 0.05, "heard: {peak}");
        assert!(buf.iter().all(|x| x.is_finite()));
        for _ in 0..40 {
            synth.render(&mut buf, 2, 48_000.0);
        }
        // only the room is left: quiet, but there
        let quiet = buf.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(quiet < 0.03 && quiet > 1e-4, "the room: {quiet}");
    }

    #[test]
    fn a_hard_stone_is_louder_than_a_quiet_one() {
        let loud = |hard: f32| {
            let s = Sound::default();
            let mut synth = s.synth();
            s.tell(&[Event::Click {
                hard,
                white: true,
                pan: 0.0,
            }]);
            let mut buf = vec![0.0f32; 2 * 2400];
            synth.render(&mut buf, 2, 48_000.0);
            buf.iter().map(|x| x * x).sum::<f32>()
        };
        assert!(loud(1.0) > 3.0 * loud(0.2));
    }
}
