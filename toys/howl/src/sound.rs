//! The sound, made live from the night, as a sound designer of the film's time and place built a film's
//! track (the NFB, 2019: everything a made sound of its own thing, close and real, no score under it): each
//! howl a voice of its own, a wolf's nearly pure tone and its few harmonics with the breath through it,
//! climbing to its note and falling away at the end; the naturalist's howl a human voice's buzz through its
//! vowels; the lake's lap, the pines, the crickets of an August night and now and then a loon; and the lake
//! itself, a wide room with the far shore's echo, which carries a far pack's howls back thin and late.
//!
//! What sounds where: a phone plays its own wolf alone (the room's phones are the chorus); the big screen
//! plays the world and every voice that isn't a phone's; a phone alone plays all of it.

use std::sync::Arc;
use toy_kit::voice::{self, Ear, Glide, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

/// A phone's level: its own howl alone, set by the loudness meter to sit near -16 LUFS.
pub const PAD_GAIN: f32 = 0.72;

/// The voices one device can sound at once.
pub const SLOTS: usize = 16;

/// Where a voice is heard from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Near {
    /// in the hand (a phone's own wolf)
    Hand = 0,
    /// across the lake (the pack on the ridge, the naturalist on the road before you)
    Lake = 1,
    /// beyond the far hills (the pack that answers)
    Far = 2,
    /// on the road, a few steps off (the naturalist)
    Road = 3,
    /// only the far shore's echo of it (a phone's wolf, heard back from the lake on the big screen)
    Echo = 4,
}

#[derive(Default, Debug)]
struct Slot {
    hz: Ear,
    level: Ear,
    pan: Ear,
    near: Ear,
    human: Ear,
    /// another's note this close (Hz apart), for the beating a phone hears when it sits on it
    beat: Ear,
}

#[derive(Default, Debug)]
struct Shared {
    slots: [Slot; SLOTS],
    /// the world's own sounds (0 on a phone in the room), the loon's calls asked for
    world: Ear,
    loon: Ear,
    gain: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Shared>);

impl Sound {
    /// A voice in its slot: `p` 0..1 left to right.
    #[allow(clippy::too_many_arguments)] // (one voice's every word, set together each frame)
    pub fn voice(
        &self,
        slot: usize,
        hz: f32,
        level: f32,
        pan: f32,
        near: Near,
        human: bool,
        beat: f32,
    ) {
        if let Some(s) = self.0.slots.get(slot) {
            s.hz.set(hz);
            s.level.set(level);
            s.pan.set(pan);
            s.near.set(near as u8 as f32);
            s.human.set(human as u8 as f32);
            s.beat.set(beat);
        }
    }

    pub fn silence(&self, slot: usize) {
        if let Some(s) = self.0.slots.get(slot) {
            s.level.set(0.0);
        }
    }

    pub fn world(&self, on: f32) {
        self.0.world.set(on);
    }

    pub fn loon(&self) {
        self.0.loon.add(1.0);
    }

    pub fn gain(&self, g: f32) {
        self.0.gain.set(g);
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Mix::new(self.0.clone(), 48_000.0))
    }
}

/// One voice's state on the audio thread.
#[derive(Default, Clone, Copy)]
struct Sing {
    phase: f32,
    hz: Glide,
    level: Glide,
    beat: f32,
    breath: OnePole,
    air: OnePole,
    jitter: OnePole,
    f: [Svf; 3],
    saw: f32,
}

struct Mix {
    shared: Arc<Shared>,
    sing: [Sing; SLOTS],
    noise: Noise,
    pink: [Pink; 3],
    lap: [OnePole; 3],
    pines: Svf,
    swell: f32,
    cricket: f32,
    cricket_at: f32,
    loon_t: f32,
    loon_hz: Glide,
    loon_ph: f32,
    world: Glide,
    rate: f32,
    combs: [Vec<f32>; 4],
    comb_i: [usize; 4],
    comb_lp: [f32; 4],
    allp: [Vec<f32>; 2],
    allp_i: [usize; 2],
    echo: Vec<f32>,
    echo_i: usize,
    echo_lp: f32,
    t: f32,
}

/// The lake's room: four combs (ms) and two all-passes, and the far shore's echo (ms).
const COMBS: [f32; 4] = [53.3, 61.9, 67.1, 73.7];
const ALLP: [f32; 2] = [6.1, 1.9];
const ECHO_MS: f32 = 420.0;
/// How much of the echo goes round again.
const ECHO_AGAIN: f32 = 0.55;

impl Mix {
    fn new(shared: Arc<Shared>, rate: f32) -> Mix {
        let mut m = Mix {
            shared,
            sing: [Sing::default(); SLOTS],
            noise: Noise::new(0x4041_A1C0),
            pink: [Pink::default(); 3],
            lap: [OnePole::default(); 3],
            pines: Svf::default(),
            swell: 0.0,
            cricket: 0.0,
            cricket_at: 0.0,
            loon_t: f32::INFINITY,
            loon_hz: Glide::default(),
            loon_ph: 0.0,
            world: Glide::default(),
            rate,
            combs: Default::default(),
            comb_i: [0; 4],
            comb_lp: [0.0; 4],
            allp: Default::default(),
            allp_i: [0; 2],
            echo: Vec::new(),
            echo_i: 0,
            echo_lp: 0.0,
            t: 0.0,
        };
        m.build(rate);
        // (the sine table is made here, off the audio thread)
        let _ = voice::sine(0.25);
        m
    }

    fn build(&mut self, rate: f32) {
        self.rate = rate;
        let n = |ms: f32| ((ms * 0.001 * rate) as usize).max(1);
        self.combs = COMBS.map(|ms| vec![0.0; n(ms)]);
        self.allp = ALLP.map(|ms| vec![0.0; n(ms)]);
        self.echo = vec![0.0; n(ECHO_MS)];
        self.comb_i = [0; 4];
        self.allp_i = [0; 2];
        self.echo_i = 0;
    }

    /// The lake's room on one sample (mono in, mono out).
    fn room(&mut self, x: f32) -> f32 {
        let mut y = 0.0;
        for i in 0..4 {
            let buf = &mut self.combs[i];
            let j = self.comb_i[i] % buf.len();
            let out = buf[j];
            // damping: the water and the trees take the highs first
            self.comb_lp[i] = voice::rest(out + (self.comb_lp[i] - out) * 0.35);
            buf[j] = voice::settled(x + self.comb_lp[i] * 0.83);
            self.comb_i[i] = (j + 1) % buf.len();
            y += out;
        }
        y *= 0.25;
        for i in 0..2 {
            let buf = &mut self.allp[i];
            let j = self.allp_i[i] % buf.len();
            let d = buf[j];
            let v = voice::settled(y + d * 0.6);
            buf[j] = voice::rest(v);
            y = d - v * 0.6;
            self.allp_i[i] = (j + 1) % buf.len();
        }
        y
    }

    /// The far shore's echo: what reaches it comes back, darker, and goes over again and again, fainter
    /// each time, as a still lake's echo rolls between its shores.
    fn shore(&mut self, x: f32) -> f32 {
        let n = self.echo.len();
        let j = self.echo_i % n;
        let out = self.echo[j];
        self.echo_lp = voice::rest(out + (self.echo_lp - out) * 0.5);
        self.echo[j] = voice::rest(voice::settled(x + self.echo_lp * ECHO_AGAIN));
        self.echo_i = (j + 1) % n;
        out
    }

    /// One voice's sample: (dry, send to the lake, send to the far shore's echo alone), and its pan.
    fn voice(&mut self, i: usize) -> (f32, f32, f32, f32) {
        let s = &self.shared.slots[i];
        let (hz, level, pan) = (s.hz.get(), s.level.get(), s.pan.get());
        let near = s.near.get() as u8;
        let human = s.human.get() > 0.5;
        let beat = s.beat.get();
        let sr = self.rate;
        let n = self.noise.white();
        let g = &mut self.sing[i];
        let lvl = g.level.to(level.clamp(0.0, 1.0), Glide::rate(0.03, sr));
        if lvl < 1e-5 && level <= 0.0 {
            g.level.v = 0.0;
            return (0.0, 0.0, 0.0, pan);
        }
        let hz = g.hz.to(hz.clamp(60.0, 1500.0), Glide::rate(0.012, sr));
        // a living voice wavers: a slow jitter of the pitch, a few cents
        let jit = g.jitter.low(n, 6.0, sr) * 0.06;
        let f = hz * (1.0 + jit);
        g.phase = voice::settled((g.phase + f / sr).fract());
        let x = if human {
            human_voice(g, f, hz, lvl, n, sr)
        } else {
            wolf_voice(g, lvl, n, sr)
        };
        // a phone sitting on another's note hears the two beat
        if beat > 0.2 {
            g.beat = (g.beat + beat.min(30.0) / sr).fract();
        }
        let x = if beat > 0.2 {
            x * (0.65 + 0.35 * voice::sine(g.beat))
        } else {
            x
        };
        let (dry, wet) = match near {
            0 => (0.95, 0.10),
            1 => (0.55, 0.35),
            3 => (0.85, 0.22),
            4 => {
                // the lake's echo of a phone's howl: darkened, and only as it comes back off the far shore
                let y = g.air.low(x, 1100.0, sr);
                return (0.0, 0.0, y * 0.65, pan);
            }
            _ => {
                // across the lake, nearer now: the air takes the highs, and the room much of it
                let y = g.air.low(x, 1900.0, sr);
                return (y * 0.30, y * 0.48, 0.0, pan);
            }
        };
        let y = if near == 1 {
            g.air.low(x, 3800.0, sr)
        } else {
            x
        };
        (y * dry, y * wet, 0.0, pan)
    }

    fn world(&mut self, w: f32) -> (f32, f32) {
        if w < 1e-4 {
            return (0.0, 0.0);
        }
        let sr = self.rate;
        let n = self.noise.white();
        // the lake lapping at the road's edge: low pink noise in small, slow waves
        self.swell = voice::settled(self.swell + 1.0 / sr);
        let waves = 0.5 + 0.3 * (self.swell * 0.71).sin() + 0.2 * (self.swell * 1.83).sin();
        let p = self.pink[0].tick(n);
        let lap = self.lap[0].low(p, 280.0, sr) * 0.10 * waves * waves;
        // the pines: the faintest moving air
        let p2 = self.pink[1].tick(self.noise.white());
        let pines = self.pines.tick(p2, 650.0, 0.4, sr).band
            * 0.012
            * (0.6 + 0.4 * (self.swell * 0.13).sin());
        // a cricket in the grass: three-pulse chirps near 4.5 kHz
        self.cricket_at += 1.0 / sr;
        let k = self.cricket_at % 0.62;
        let pulse = if k < 0.09 && (k * 33.0).fract() < 0.6 {
            1.0
        } else {
            0.0
        };
        self.cricket += (pulse - self.cricket) * 0.004;
        let cr = voice::sine(self.t * 4520.0) * self.cricket * 0.006;
        let loon = self.loon(sr);
        let l = (lap + pines) * w + cr * w + loon.0;
        let r = (lap * 0.9 + pines) * w + cr * 0.4 * w + loon.1;
        (l, r)
    }

    /// The common loon's wail across the water: a slow climb to a high note and a step down.
    fn loon(&mut self, sr: f32) -> (f32, f32) {
        if self.shared.loon.take() > 0.5 && !self.loon_t.is_finite() {
            self.loon_t = 0.0;
        }
        if !self.loon_t.is_finite() {
            return (0.0, 0.0);
        }
        let s = self.loon_t;
        self.loon_t += 1.0 / sr;
        if s > 4.8 {
            self.loon_t = f32::INFINITY;
            return (0.0, 0.0);
        }
        let note = if s < 1.5 {
            620.0 + 380.0 * (s / 1.5)
        } else if s < 3.2 {
            1000.0
        } else {
            780.0
        };
        let f = self.loon_hz.to(note, Glide::rate(0.08, sr));
        let env = (s / 0.3).min(1.0) * ((4.8 - s) / 0.8).clamp(0.0, 1.0);
        self.loon_ph = voice::settled((self.loon_ph + f / sr).fract());
        let x = (voice::sine(self.loon_ph) + 0.15 * voice::sine(self.loon_ph * 2.0)) * env * 0.035;
        (x * 0.4, x)
    }
}

/// A wolf's howl: nearly a pure tone, its fundamental strongest (SOURCES.md), a few harmonics and the
/// breath through it, thinner at the quiet ends.
fn wolf_voice(g: &mut Sing, lvl: f32, n: f32, sr: f32) -> f32 {
    let p = g.phase;
    let tone =
        voice::sine(p) + 0.22 * voice::sine(2.0 * p + 0.1) + 0.07 * voice::sine(3.0 * p + 0.3);
    let breath = g.breath.low(n, 900.0, sr) * 0.35;
    // the edges of a howl are breathier
    let b = 0.35 + 0.65 * (1.0 - lvl);
    (tone * lvl + breath * b * lvl) * 0.5
}

/// A person howling: a voice's buzz through its vowels, "oo" opening toward "ah" at the top of the howl.
fn human_voice(g: &mut Sing, f: f32, hz: f32, lvl: f32, n: f32, sr: f32) -> f32 {
    let dt = (f / sr).min(0.45);
    let p = g.phase;
    // a band-limited saw (polyBLEP)
    let mut s = 2.0 * p - 1.0;
    if p < dt {
        let x = p / dt;
        s -= x + x - x * x - 1.0;
    } else if p > 1.0 - dt {
        let x = (p - 1.0) / dt;
        s -= x * x + x + x + 1.0;
    }
    g.saw = s;
    let open = ((hz - 200.0) / 120.0).clamp(0.0, 1.0);
    let f1 = 320.0 + 380.0 * open;
    let f2 = 800.0 + 400.0 * open;
    let src = s + n * 0.12;
    let a = g.f[0].tick(src, f1, 0.18, sr).band;
    let b = g.f[1].tick(src, f2, 0.2, sr).band * 0.5;
    let c = g.f[2].tick(src, 2500.0, 0.25, sr).band * 0.18;
    (a + b + c) * lvl * 0.55
}

impl Synth for Mix {
    fn prepare(&mut self, rate: f64) {
        if (rate as f32 - self.rate).abs() > 0.5 && rate > 1000.0 {
            self.build(rate as f32);
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let ch = channels.max(1);
        let sr = rate.clamp(8000.0, 384_000.0) as f32;
        let r0 = self.rate;
        self.rate = sr;
        let w_aim = self.shared.world.get().clamp(0.0, 1.0);
        let gain = self.shared.gain.get().clamp(0.0, 4.0);
        for frame in out.chunks_mut(ch) {
            let mut l = 0.0;
            let mut r = 0.0;
            let mut send = 0.0;
            let mut late = 0.0;
            for i in 0..SLOTS {
                let (dry, wet, back, pan) = self.voice(i);
                let (pl, pr) = voice::pan(pan * 2.0 - 1.0);
                l += dry * pl;
                r += dry * pr;
                send += wet;
                late += back;
            }
            let w = self.world.to(w_aim, Glide::rate(0.5, sr));
            let (wl, wr) = self.world(w);
            let echo = self.shore(send * 0.5 + late);
            let room = self.room(send + echo * 0.35);
            l += wl + room * 0.9 + echo * 0.12;
            r += wr + room * 0.9 + echo * 0.18;
            self.t = voice::settled((self.t + 1.0 / sr).fract());
            voice::put(frame, voice::soft(l * gain), voice::soft(r * gain));
        }
        self.rate = r0.max(1.0);
    }
}
