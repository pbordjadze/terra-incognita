//! The sound's pieces at any rate, input and setting: what comes out is a number, held in bounds, and one bad
//! number in is one bad sample out, never a voice gone silent for good. And a WAV file's reader on junk.

use super::{each, Rng};
use crate::sound::{Bells, Note};
use crate::voice::analog::{Ladder, SampleHold, Vco, Wave};
use crate::voice::fm::{Env, Fm, OpPatch, Patch, ALG1, ALG32, ALG5};
use crate::voice::media::{FloatDac, Hold};
use crate::voice::music::{Once, Osc, Rand, Table};
use crate::voice::optical::{Drawn, Pendulum, Track};
use crate::voice::{pan, put, sine, Glide, Noise, OnePole, Op, Pink, Strike, Svf};
use crate::{Host, SharedSynth, Synth};
use std::sync::{Arc, Mutex};

/// The rates phones and browsers run at (and two odd ones a Bluetooth route or an old Android can give).
const RATES: [f32; 8] = [
    8_000.0, 16_000.0, 22_050.0, 24_000.0, 44_100.0, 48_000.0, 96_000.0, 192_000.0,
];

/// One sample from each of the pieces, `x` in, at `hz` and rate `sr`; `p` the pieces' own settings 0..1.
struct Rack {
    one: OnePole,
    svf: Svf,
    op: Op,
    strike: Strike,
    glide: Glide,
    pink: Pink,
    vco: Vco,
    ladder: Ladder,
    sh: SampleHold,
    hold: Hold,
    osc: Osc,
    once: Once,
    rand: Rand,
    track: Track,
    pendulum: Pendulum,
    drawn: Drawn,
    table: Table,
    env: Table,
}

impl Rack {
    fn new() -> Rack {
        Rack {
            one: OnePole::default(),
            svf: Svf::default(),
            op: Op::default(),
            strike: Strike::default(),
            glide: Glide::default(),
            pink: Pink::default(),
            vco: Vco::default(),
            ladder: Ladder::default(),
            sh: SampleHold::new(3),
            hold: Hold::default(),
            osc: Osc::default(),
            once: Once::default(),
            rand: Rand::new(5),
            track: Track::new(4000.0, 0.02),
            pendulum: Pendulum::new(220.0, 1.5),
            drawn: Drawn::shape(37, |u| (u * 7.0).sin() + u),
            table: Table::harmonics(&[1.0, 0.5, 0.25, 0.125]),
            env: Table::segments(&[(0.0, 0.0), (0.1, 1.0), (1.0, 0.0)]),
        }
    }

    /// Every piece's output this sample.
    fn tick(&mut self, x: f32, hz: f32, p: f32, sr: f32) -> [f32; 16] {
        let s = self.svf.tick(x, hz, p * 2.0, sr);
        if p > 0.999 {
            self.strike.start(p * 0.01, p);
            self.once.start(p);
            self.pendulum.push(p);
        }
        [
            self.one.low(x, hz, sr),
            s.low,
            s.band,
            s.high,
            self.op.tick(hz, x * 3.0, p * 2.0, sr),
            self.strike.tick(sr),
            self.glide.to(x, Glide::rate(p, sr)),
            self.pink.tick(x),
            self.vco.tick(
                [Wave::Saw, Wave::Pulse((p * 100.0) as u8), Wave::Triangle]
                    [((p * 2.99) as usize).min(2)],
                hz,
                sr,
            ),
            self.ladder.tick(x, hz, p, sr),
            self.sh.tick(hz, sr).0,
            self.hold.tick(x, hz, sr),
            self.osc.tick(&self.table, hz, 1.0, sr) + self.once.tick(&self.env, sr),
            self.rand.tick(hz, sr),
            self.track.tick(x, sr),
            self.pendulum.tick(sr) + self.drawn.tick(hz, sr),
        ]
    }
}

/// How large each piece may ring with a signal of -1..1 in (a resonant filter rings past its input).
const BOUND: f32 = 64.0;

#[test]
fn the_pieces_stay_in_bounds_at_any_rate() {
    each("pieces", 400, |r| {
        let sr = RATES[r.below(RATES.len())];
        let mut rack = Rack::new();
        let mut noise = Noise::new(r.next() as u32);
        let (mut hz, mut p) = (r.tame(0.0, sr as f64 * 0.6) as f32, r.f() as f32);
        for i in 0..4_000 {
            if r.chance(0.002) {
                hz = r.tame(0.0, sr as f64 * 0.6) as f32;
                p = r.f() as f32;
            }
            let x = if i % 900 < 450 { noise.white() } else { 0.0 };
            let out = rack.tick(x, hz, p, sr);
            for (k, y) in out.iter().enumerate() {
                assert!(
                    y.is_finite() && y.abs() <= BOUND,
                    "piece {k} gave {y} at sample {i} (rate {sr}, {hz} Hz, setting {p})"
                );
            }
        }
    });
}

#[test]
fn one_bad_number_is_one_bad_sample() {
    each("recovery", 400, |r| {
        let sr = RATES[r.below(RATES.len())];
        let mut rack = Rack::new();
        let mut noise = Noise::new(r.next() as u32);
        let (hz, p) = (r.tame(20.0, 8000.0) as f32, r.f() as f32);
        // a few samples of whatever a simulation could hand over, then good numbers again
        for _ in 0..r.below(4) + 1 {
            let bad = |r: &mut Rng, lo, hi| r.wild(lo, hi) as f32;
            let (x, h, q) = (bad(r, -1.0, 1.0), bad(r, 0.0, 20_000.0), bad(r, 0.0, 1.0));
            rack.tick(x, h, q, sr);
        }
        for i in 0..64 {
            let out = rack.tick(noise.white(), hz, p, sr);
            if i < 4 {
                continue;
            }
            for (k, y) in out.iter().enumerate() {
                assert!(
                    y.is_finite(),
                    "piece {k} still gives {y} {i} samples after the bad ones (rate {sr})"
                );
            }
        }
    });
}

#[test]
fn small_pieces_hold_their_ranges() {
    each("small", 50_000, |r| {
        let x = r.wild(-4.0, 4.0) as f32;
        let (l, g) = pan(x);
        if x.is_finite() {
            assert!((l * l + g * g - 1.0).abs() < 1e-5, "pan({x})");
        }
        let s = sine(x * 1000.0);
        if x.is_finite() {
            assert!(s.abs() <= 1.0 + 1e-6, "sine({x}) = {s}");
        }
        // a frame of any width takes a stereo sample without panic, extra channels silent
        let mut frame = vec![9.0f32; r.below(9)];
        put(&mut frame, 0.25, -0.5);
        assert!(frame.iter().skip(2).all(|c| *c == 0.0));
        let mut n = Noise::new(r.next() as u32);
        let w = n.white();
        assert!((-1.0..=1.0).contains(&w));
        let dac = FloatDac {
            bits: r.below(40) as u32,
            steps: r.below(40) as u32,
        };
        let y = dac.tick(x);
        if x.is_finite() {
            assert!(
                y.is_finite() && y.abs() <= 1.0 + 1e-6,
                "{dac:?} on {x}: {y}"
            );
        }
    });
}

fn patch(r: &mut Rng) -> Patch {
    let env = Env::new(
        [r.f() as f32, r.f() as f32, r.f() as f32, 0.0],
        [0.0, 0.0, 0.0, 0.0].map(|_: f32| r.tame(0.0, 2.0) as f32),
    );
    let ops = [(); 6].map(|_| OpPatch {
        ratio: r.tame(0.0, 14.0) as f32,
        fixed: r.chance(0.2),
        level: r.tame(0.0, 4.0) as f32,
        env,
    });
    Patch {
        algorithm: [ALG1, ALG5, ALG32][r.below(3)],
        ops,
        feedback: r.tame(0.0, 7.0) as f32,
    }
}

#[test]
fn an_fm_instrument_played_by_anyone() {
    each("fm", 24, |r| {
        let sr = RATES[r.below(RATES.len())];
        let fm_patches: Vec<Patch> = (0..r.below(3) + 1).map(|_| patch(r)).collect();
        // (a release falls 80 dB in about 9.2 of its times: wait that long for the slowest, and a little)
        let tail = fm_patches
            .iter()
            .flat_map(|p| p.ops.iter().map(|o| o.env.times[3]))
            .fold(0.0f32, f32::max)
            * 9.5
            + 0.5;
        let mut fm = Fm::new(fm_patches);
        let mut keys = Vec::new();
        for i in 0..6_000 {
            if r.chance(0.01) {
                keys.push(fm.note(
                    r.below(5),
                    r.tame(20.0, 4000.0) as f32,
                    r.tame(0.0, 1.0) as f32,
                    r.tame(-1.0, 1.0) as f32,
                ));
            }
            if r.chance(0.008) && !keys.is_empty() {
                fm.release(keys.swap_remove(r.below(keys.len())));
            }
            fm.depth = r.tame(0.0, 2.0) as f32;
            let (l, g) = fm.tick(sr);
            assert!(
                l.is_finite() && g.is_finite() && l.abs() < BOUND && g.abs() < BOUND,
                "sample {i}: {l} {g}"
            );
            assert!(fm.sounding() <= 16);
        }
        // let go of everything: every voice dies and is freed
        keys.drain(..).for_each(|k| fm.release(k));
        for _ in 0..(sr * tail) as usize {
            fm.tick(sr);
        }
        assert_eq!(fm.sounding(), 0, "voices left sounding");
    });
}

#[test]
fn bells_struck_any_way_stay_a_sound() {
    each("bells", 40, |r| {
        let bells = Bells::new();
        let synth: SharedSynth = Arc::new(Mutex::new(bells.synth()));
        let channels = 1 + r.below(3);
        let rate = RATES[r.below(RATES.len())] as f64;
        let mut out = vec![0.0f32; channels * (64 + r.below(2048))];
        // (a note struck with NaN or infinity is the toy's own fault: then only the host's side is held)
        let mut wild = false;
        for block in 0..40 {
            for _ in 0..r.below(6) {
                let w = r.chance(0.1);
                wild |= w;
                let mut v = |lo, hi| if w { r.wild(lo, hi) } else { r.tame(lo, hi) } as f32;
                bells.strike(Note {
                    freq: v(20.0, 6000.0),
                    amp: v(0.0, 1.0),
                    decay: v(0.0, 4.0),
                    pan: v(-1.0, 1.0),
                    bright: v(0.0, 3.0),
                });
            }
            if r.chance(0.2) {
                bells.bed(r.tame(0.0, 1.0) as f32, r.tame(20.0, 200.0) as f32);
            }
            // straight from the synth (as the monkey listens): never NaN, never past full scale
            synth.lock().unwrap().render(&mut out, channels, rate);
            for (i, s) in out.iter().enumerate() {
                assert!(
                    wild || (s.is_finite() && s.abs() <= 1.0),
                    "block {block}, sample {i}: {s}"
                );
            }
            // and what the host hands the speaker, always
            Host::<NoToy>::audio(Some(&synth), &mut out, channels, rate);
            assert!(out.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        }
    });
}

#[test]
fn the_host_gives_the_speaker_silence_for_nonsense() {
    struct Wild(f32);
    impl Synth for Wild {
        fn render(&mut self, out: &mut [f32], _channels: usize, _rate: f64) {
            out.iter_mut().for_each(|s| *s = self.0);
        }
    }
    for v in [f32::NAN, f32::INFINITY, -f32::INFINITY, 7.0, -7.0, 0.5] {
        let synth: SharedSynth = Arc::new(Mutex::new(Box::new(Wild(v))));
        let mut out = vec![1.0f32; 64];
        Host::<NoToy>::audio(Some(&synth), &mut out, 2, 48_000.0);
        assert!(
            out.iter().all(|s| s.is_finite() && s.abs() <= 1.0),
            "{v}: {out:?}"
        );
        // no channels, or a rate that isn't one: silence, no panic
        for (c, rate) in [
            (0, 48_000.0),
            (2, 0.0),
            (2, f64::NAN),
            (2, -1.0),
            (1, f64::INFINITY),
        ] {
            out.fill(1.0);
            Host::<NoToy>::audio(Some(&synth), &mut out, c, rate);
            assert!(out.iter().all(|s| *s == 0.0), "{c} channels at {rate}");
        }
    }
}

#[test]
fn a_wav_file_of_junk_is_an_error_not_a_panic() {
    let dir = std::env::temp_dir().join(format!("toy-kit-wav-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let good = wav(2, 16, 1, 48_000, 100);
    each("wav", 3_000, |r| {
        let mut b = match r.below(3) {
            0 => wav(
                r.below(4) as u16,
                [0, 1, 7, 8, 12, 16, 20, 24, 32, 64][r.below(10)],
                [1, 3, 0xFFFE, 7][r.below(4)],
                r.next() as u32,
                r.below(300),
            ),
            1 => good.clone(),
            _ => (0..r.below(200)).map(|_| r.next() as u8).collect(),
        };
        // a few bytes changed, the file cut short, or a chunk's length made huge
        for _ in 0..r.below(6) {
            if !b.is_empty() {
                let i = r.below(b.len());
                b[i] = r.next() as u8;
            }
        }
        if r.chance(0.3) {
            b.truncate(r.below(b.len() + 1));
        }
        if r.chance(0.2) && b.len() >= 44 {
            b[40..44].copy_from_slice(&u32::MAX.to_le_bytes());
        }
        let p = dir.join("junk.wav");
        std::fs::write(&p, &b).unwrap();
        if let Ok(f) = crate::AudioFile::wav(&p) {
            assert_eq!(f.left.len(), f.right.len());
            // (a float file may go past full scale; never past a number)
            assert!(f.left.iter().chain(&f.right).all(|s| s.is_finite()));
        }
    });
    let _ = std::fs::remove_dir_all(&dir);
}

/// A WAV file's bytes: `ch` channels of `bits`, format `tag`, `frames` frames of a ramp.
fn wav(ch: u16, bits: u16, tag: u16, rate: u32, frames: usize) -> Vec<u8> {
    let w = (bits as usize).div_ceil(8);
    let data: Vec<u8> = (0..frames * ch as usize * w).map(|i| i as u8).collect();
    let mut fmt = Vec::new();
    fmt.extend_from_slice(&tag.to_le_bytes());
    fmt.extend_from_slice(&ch.to_le_bytes());
    fmt.extend_from_slice(&rate.to_le_bytes());
    fmt.extend_from_slice(&rate.wrapping_mul(ch as u32 * w as u32).to_le_bytes());
    fmt.extend_from_slice(&((ch as usize * w) as u16).to_le_bytes());
    fmt.extend_from_slice(&bits.to_le_bytes());
    if tag == 0xFFFE {
        fmt.extend_from_slice(&[22, 0, bits as u8, 0, 3, 0, 0, 0, 1, 0]);
    }
    let mut b = b"RIFF\0\0\0\0WAVE".to_vec();
    for (id, body) in [(b"fmt ", fmt), (b"data", data)] {
        b.extend_from_slice(id);
        b.extend_from_slice(&(body.len() as u32).to_le_bytes());
        b.extend_from_slice(&body);
    }
    b
}

/// A toy with nothing, for the host's sound alone.
struct NoToy;

impl crate::Toy for NoToy {
    fn new(_: &mut crate::Ctx) -> anyhow::Result<Self> {
        Ok(NoToy)
    }
    fn pointer(&mut self, _: &mut crate::Ctx, _: crate::PointerEvent) {}
    fn update(&mut self, _: &mut crate::Ctx, _: f64, _: f64) {}
    fn draw(&mut self, _: &mut crate::Ctx, _: &wgpu::TextureView) {}
}
