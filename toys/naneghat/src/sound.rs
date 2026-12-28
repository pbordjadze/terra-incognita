//! The sound, as the ANS synthesizer would make it (SOURCES.md › The sound): Evgeny Murzin's photoelectronic
//! instrument (Moscow, built 1937–57), its pitches pure sine tones printed on glass discs, 72 to the octave
//! over ten octaves, sounded wherever the composer has scratched through the black mastic on a glass plate
//! that the light reads as it scans. Nothing here is recorded; every voice is a sine on that 1/72-octave grid,
//! sounded as if scratched:
//!
//! - the updraft is a scraped band of neighbouring pitches, its centre rising and its width growing with the
//!   gust, each line flickering as the uneven scratch passes the light;
//! - the spray flying up is a high, thin band, as loud as there is water aloft;
//! - a gust rising or falling (and the reader's drag) is a glissando, one line drawn slanting across the plate,
//!   stepping through the grid;
//! - rain and drops landing are grains, single dots picked in the mastic;
//! - a tap's surge is a vertical scratch: every pitch of two octaves at once, dying away;
//! - under it all, the photocells' hiss and the mains' hum, faint.

use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

#[derive(Default, Clone, Copy)]
pub struct Mix {
    /// The gust's strength now (1 = strong) and what the reader set.
    pub gust: f32,
    pub base: f32,
    /// Water flying above the lip, 0..1-ish.
    pub aloft: f32,
    /// Running counts: rain landed, drops landed, surges poured, lumps torn.
    pub patter: u32,
    pub landed: u32,
    pub pours: u32,
    pub splits: u32,
    /// The updraft switched on.
    pub updraft: bool,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Mix>>);

const TABLE: usize = 2048;
/// The grid: 72 pitches an octave from 20 Hz (ten octaves, 720 pitches).
const BASE_HZ: f32 = 20.0;
const PER_OCTAVE: f32 = 72.0;
const BAND: usize = 22;
const HIGH: usize = 10;
const MAX_GRAINS: usize = 40;
const CLUSTER: usize = 48;

fn grid(n: f32) -> f32 {
    BASE_HZ * (n / PER_OCTAVE).exp2()
}
fn step_of(hz: f32) -> f32 {
    PER_OCTAVE * (hz / BASE_HZ).log2()
}

impl Sound {
    pub fn set(&self, m: Mix) {
        if let Ok(mut s) = self.0.lock() {
            *s = m;
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        let table = (0..TABLE)
            .map(|i| (i as f32 / TABLE as f32 * std::f32::consts::TAU).sin())
            .collect();
        Box::new(Ans {
            mix: self.0.clone(),
            now: Mix::default(),
            heard: None,
            table,
            band: [Line::default(); BAND],
            high: [Line::default(); HIGH],
            gliss: Line::default(),
            gliss_at: 0.0,
            gliss_to: 0.0,
            gliss_amp: 0.0,
            gliss_env: 0.0,
            grains: Vec::with_capacity(MAX_GRAINS),
            cluster: [0.0; CLUSTER],
            cluster_amp: 0.0,
            cluster_env: 0.0,
            cluster_root: 0.0,
            seed: 0x51c3_a7e1,
            gust: 0.0,
            prev_gust: 0.0,
            prev_base: 1.0,
            aloft: 0.0,
            hiss: [0.0; 2],
            hum: 0.0,
            scan: 0.0,
            level: 0.0,
        })
    }
}

#[derive(Clone, Copy, Default)]
struct Line {
    phase: f32,
    /// the scratch's opacity now, and what it is heading to
    amp: f32,
    want: f32,
}

struct Grain {
    phase: f32,
    inc: f32,
    age: f32,
    len: f32,
    amp: f32,
    pan: f32,
}

struct Ans {
    mix: Arc<Mutex<Mix>>,
    now: Mix,
    heard: Option<(u32, u32, u32, u32)>,
    table: Vec<f32>,
    band: [Line; BAND],
    high: [Line; HIGH],
    gliss: Line,
    gliss_at: f32,
    gliss_to: f32,
    gliss_amp: f32,
    /// what is sounding, following gliss_amp over a few milliseconds so that no onset clicks
    gliss_env: f32,
    grains: Vec<Grain>,
    cluster: [f32; CLUSTER],
    cluster_amp: f32,
    cluster_env: f32,
    cluster_root: f32,
    seed: u32,
    gust: f32,
    prev_gust: f32,
    prev_base: f32,
    aloft: f32,
    hiss: [f32; 2],
    hum: f32,
    scan: f32,
    level: f32,
}

impl Ans {
    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    fn sine(&self, phase: f32) -> f32 {
        let i = (phase * TABLE as f32) as usize & (TABLE - 1);
        self.table[i]
    }

    fn grain(&mut self, lo: f32, hi: f32, amp: f32, len: f32, rate: f64) {
        if self.grains.len() >= MAX_GRAINS {
            return;
        }
        let n = (lo + (hi - lo) * self.rand()).round();
        let pan = self.rand() * 2.0 - 1.0;
        self.grains.push(Grain {
            phase: 0.0,
            inc: grid(n) / rate as f32,
            age: 0.0,
            len,
            amp,
            pan,
        });
    }

    /// Once a block: read the sim, start what its counts say happened.
    fn listen(&mut self, rate: f64) {
        // (never waits on the sim: a block that misses the lock keeps the last reading)
        if let Ok(m) = self.mix.try_lock() {
            self.now = *m;
        }
        let m = self.now;
        let counts = (m.patter, m.landed, m.pours, m.splits);
        let Some(h) = self.heard.replace(counts) else {
            self.prev_base = m.base;
            return;
        };
        // rain on rock: a few picked dots a block at most
        let rain = m.patter.wrapping_sub(h.0).min(4);
        for _ in 0..rain {
            if self.rand() < 0.5 {
                self.grain(step_of(2200.0), step_of(5200.0), 0.05, 0.018, rate);
            }
        }
        let drops = m.landed.wrapping_sub(h.1).min(3);
        for _ in 0..drops {
            if self.rand() < 0.3 {
                self.grain(step_of(700.0), step_of(1600.0), 0.06, 0.04, rate);
            }
        }
        if m.pours != h.2 {
            // the vertical scratch: a cluster two octaves up from where the band sits
            self.cluster_amp = 1.0;
            self.cluster_root = step_of(120.0 + 60.0 * m.gust);
            for i in 0..self.cluster.len() {
                self.cluster[i] = self.rand();
            }
        }
        // a gust turning, or the reader's drag: a glissando from where the band is to where it is going
        let d = m.base - self.prev_base;
        if d.abs() > 0.02 {
            self.gliss_to = step_of(band_hz(m.base));
            if self.gliss_amp < 0.05 {
                self.gliss_at = step_of(band_hz(self.prev_base));
            }
            self.gliss_amp = (self.gliss_amp + 0.5).min(1.0);
            self.prev_base = m.base;
        }
        let dg = m.gust - self.prev_gust;
        if dg.abs() > 0.004 && self.gliss_amp < 0.2 {
            self.gliss_to = step_of(band_hz(m.gust));
            self.gliss_at = step_of(band_hz(self.prev_gust));
            self.gliss_amp = (dg.abs() * 12.0).min(0.5);
        }
        self.prev_gust = m.gust;
        // the band's scratches: each line's opacity wanders as the uneven scratch passes the light
        let w = m.gust.clamp(0.0, 2.0);
        let width = 3.0 + 9.0 * w;
        for i in 0..BAND {
            let off = i as f32 - BAND as f32 * 0.5;
            let inside = (1.0 - (off.abs() / width).powi(2)).max(0.0);
            let flicker = 0.35 + 0.65 * self.rand();
            self.band[i].want = inside * flicker;
        }
        for i in 0..HIGH {
            self.high[i].want = (0.2 + 0.8 * self.rand()) * (self.rand() < 0.6) as u8 as f32;
        }
    }
}

/// Where the updraft's band sits (Hz) at a strength.
fn band_hz(g: f32) -> f32 {
    150.0 + 330.0 * g.clamp(0.0, 2.2)
}

impl Ans {
    /// The marks scratched on the plate over the steady lines: the glissando, the vertical scratch, the
    /// grains. One sample of each, left and right.
    fn marks(&mut self, r: f32) -> (f32, f32) {
        let (mut l, mut rr) = (0.0f32, 0.0f32);
        // the glissando, stepping through the grid toward where it is going
        // onsets ramp in over ~12 ms: a step in a sine's level is a click across the whole spectrum
        let ramp = 1.0 - (-1.0 / (0.012 * r)).exp();
        // (every level easing toward silence comes to rest at zero, never in slow subnormal numbers)
        self.gliss_env = rest(self.gliss_env + (self.gliss_amp - self.gliss_env) * ramp);
        self.cluster_env = rest(self.cluster_env + (self.cluster_amp - self.cluster_env) * ramp);
        if self.gliss_env > 1e-4 {
            // it moves 60 grid steps a second but sounds only every twelfth (a whole tone): the line
            // drawn across the plate lands on the grid's rows, so it is heard as a stair, five treads a second
            let rate_steps = 60.0 / r;
            self.gliss_at += (self.gliss_to - self.gliss_at).clamp(-rate_steps, rate_steps);
            let n = (self.gliss_at / 12.0).round() * 12.0 + 12.0;
            self.gliss.phase = (self.gliss.phase + grid(n) / r).fract();
            let v = self.sine(self.gliss.phase) * 0.09 * self.gliss_env;
            l += v;
            rr += v;
            self.gliss_amp = rest(self.gliss_amp * (1.0 - 1.4 / r));
        }
        // the vertical scratch
        if self.cluster_env > 1e-4 {
            let a = self.cluster_env * 0.022;
            for i in 0..CLUSTER {
                let n = self.cluster_root + (i * 3) as f32;
                self.cluster[i] = (self.cluster[i] + grid(n) / r).fract();
                let v = self.table[(self.cluster[i] * TABLE as f32) as usize & (TABLE - 1)] * a;
                if i % 2 == 0 {
                    l += v;
                } else {
                    rr += v;
                }
            }
            self.cluster_amp = rest(self.cluster_amp * (1.0 - 1.6 / r));
        }
        // the grains
        let mut gi = 0;
        while gi < self.grains.len() {
            let g = &mut self.grains[gi];
            g.age += 1.0 / r;
            if g.age > g.len {
                self.grains.swap_remove(gi);
                continue;
            }
            g.phase = (g.phase + g.inc).fract();
            let env = (std::f32::consts::PI * g.age / g.len).sin();
            let v = self.table[(g.phase * TABLE as f32) as usize & (TABLE - 1)] * g.amp * env;
            l += v * (0.5 - g.pan * 0.5);
            rr += v * (0.5 + g.pan * 0.5);
            gi += 1;
        }
        (l, rr)
    }
}

impl Synth for Ans {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let ch = channels.max(1);
        self.listen(rate);
        let m = self.now;
        let r = rate as f32;
        let frames = out.len() / ch;
        let k_slow = (-1.0 / (0.25 * r)).exp();
        let k_line = (-1.0 / (0.06 * r)).exp();
        let up_level = if m.updraft { 1.0 } else { 0.25 };
        for f in 0..frames {
            self.gust = rest(self.gust * k_slow + m.gust * (1.0 - k_slow));
            self.aloft = rest(self.aloft * k_slow + m.aloft.min(1.5) * (1.0 - k_slow));
            self.scan += 0.31 / r;
            let flutter = 1.0 + 0.004 * (self.scan * std::f32::consts::TAU).sin();
            let (mut l, mut rr) = (0.0f32, 0.0f32);
            // the updraft's band
            // the band moves a semitone at a time, as the plate's mask is slid by hand from row to row
            let centre = (step_of(band_hz(self.gust)) / 6.0).round() * 6.0;
            let band_amp = 0.075 * self.gust.powf(1.4).min(2.5) * up_level;
            for i in 0..BAND {
                let line = &mut self.band[i];
                line.amp = rest(line.amp * k_line + line.want * (1.0 - k_line));
                let n = (centre + i as f32 - BAND as f32 * 0.5).round();
                line.phase = (line.phase + grid(n) * flutter / r).fract();
                let s = line.amp * band_amp;
                let pan = i as f32 / BAND as f32;
                let v = self.table[(line.phase * TABLE as f32) as usize & (TABLE - 1)] * s;
                l += v * (1.0 - pan * 0.6);
                rr += v * (0.4 + pan * 0.6);
            }
            // the spray aloft, thin and high
            let hi_amp = 0.05 * self.aloft;
            let hroot = step_of(1800.0);
            for i in 0..HIGH {
                let line = &mut self.high[i];
                line.amp = rest(line.amp * k_line + line.want * (1.0 - k_line));
                let n = hroot + (i * 7) as f32;
                line.phase = (line.phase + grid(n) / r).fract();
                let v = self.table[(line.phase * TABLE as f32) as usize & (TABLE - 1)]
                    * line.amp
                    * hi_amp;
                if i % 2 == 0 {
                    l += v;
                } else {
                    rr += v;
                }
            }
            let (ml, mr) = self.marks(r);
            l += ml;
            rr += mr;
            // the photocells' hiss and the hum of the mains (50 Hz in Moscow)
            let n1 = self.rand() * 2.0 - 1.0;
            let n2 = self.rand() * 2.0 - 1.0;
            self.hiss[0] = rest(self.hiss[0] * 0.6 + n1 * 0.4);
            self.hiss[1] = rest(self.hiss[1] * 0.6 + n2 * 0.4);
            self.hum = (self.hum + 50.0 / r).fract();
            let hum = self.sine(self.hum) * 0.004 + self.sine((self.hum * 3.0).fract()) * 0.0015;
            l += self.hiss[0] * 0.006 + hum;
            rr += self.hiss[1] * 0.006 + hum;
            // a gentle fade in at the start, and a soft limit
            self.level = (self.level + 1.0 / (0.6 * r)).min(1.0);
            let (l, rr) = (
                (l * self.level * 1.4).tanh(),
                (rr * self.level * 1.4).tanh(),
            );
            let i = f * ch;
            out[i] = l;
            if ch > 1 {
                out[i + 1] = rr;
            }
            for c in 2..ch {
                out[i + c] = 0.0;
            }
        }
    }
}
