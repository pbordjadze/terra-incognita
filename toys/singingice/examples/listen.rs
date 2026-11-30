//! Singing Ice's ear on its own: a row of knocks (a stone's touch at 8, 40 and 150 m, a crack's break at
//! 600 m, the ridge's shove at 45 m, a run of a crack receding), rendered through the toy's synth to a WAV,
//! with the tinfoil (`phono`) or without (`--bare`), and each knock's loudness printed. For tuning the
//! sound without the whole toy:
//!
//!     cd toys && cargo run --release -p singingice --example listen -- out.wav [--bare] [--flat]
//!
//! (`--flat`: the dispersion switch off; `--quiet`: no knocks, the phonograph's own noise.) Draw it with `tools/toys/singingice/spectro.py`.
use singingice::sound::{Ears, Hit, Kind};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = args.get(1).cloned().unwrap_or("listen.wav".into());
    let bare = args.iter().any(|a| a == "--bare");
    let flat = args.iter().any(|a| a == "--flat");
    let quiet = args.iter().any(|a| a == "--quiet");
    let ears = Ears::new();
    ears.disperse(!flat);
    ears.bare(bare);
    let mut synth = ears.synth();
    let rate = 48_000.0;
    let mut wav: Vec<f32> = Vec::new();
    let mut plan = knocks();
    if quiet {
        plan.clear();
    }
    plan.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut k = 0;
    let block = 480;
    let total = 26.0;
    let mut t = 0.0;
    while t < total {
        let mut hits = Vec::new();
        while k < plan.len() && plan[k].0 <= t {
            hits.push(plan[k].1);
            k += 1;
        }
        ears.hear(&mut hits);
        let mut buf = vec![0.0f32; block * 2];
        synth.render(&mut buf, 2, rate);
        wav.extend(buf.iter().step_by(2));
        t += block as f64 / rate;
    }
    let spans = [
        (0.5, 2.0),
        (2.0, 3.5),
        (3.5, 5.0),
        (5.0, 12.0),
        (12.0, 15.0),
        (15.0, 26.0),
    ];
    for (a, b) in spans {
        let s = &wav[(a * rate) as usize..((b * rate) as usize).min(wav.len())];
        let rms = (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
        let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        println!(
            "{a:5.1}-{b:5.1}s  rms {:6.1} dB  peak {peak:.2}",
            20.0 * rms.max(1e-9).log10()
        );
    }
    write_wav(&out, wav);
}

/// The row of knocks: a stone's touch at 8, 40 and 150 m, a crack's break at 600 m, the ridge's shove, and a
/// crack's run receding.
fn knocks() -> Vec<(f64, Hit)> {
    let mut plan: Vec<(f64, Hit)> = vec![
        (
            0.5,
            Hit {
                x: 8.0,
                amp: 0.6,
                kind: Kind::Knock,
            },
        ),
        (
            2.0,
            Hit {
                x: 40.0,
                amp: 0.6,
                kind: Kind::Knock,
            },
        ),
        (
            3.5,
            Hit {
                x: 150.0,
                amp: 0.6,
                kind: Kind::Knock,
            },
        ),
        (
            5.0,
            Hit {
                x: 600.0,
                amp: 0.8,
                kind: Kind::Break,
            },
        ),
        (
            12.0,
            Hit {
                x: 45.0,
                amp: 0.7,
                kind: Kind::Push,
            },
        ),
    ];
    for i in 0..80 {
        plan.push((
            15.0 + i as f64 * 0.06,
            Hit {
                x: 50.0 + 15.0 * i as f32,
                amp: 0.6,
                kind: Kind::Crack,
            },
        ));
    }
    plan
}

/// A 16-bit mono WAV at 48 kHz.
fn write_wav(out: &str, wav: Vec<f32>) {
    let mut f = std::fs::File::create(out).expect("write");
    use std::io::Write;
    let n = wav.len() as u32;
    let mut h = Vec::new();
    h.extend(b"RIFF");
    h.extend((36 + n * 2).to_le_bytes());
    h.extend(b"WAVEfmt ");
    h.extend(16u32.to_le_bytes());
    h.extend(1u16.to_le_bytes());
    h.extend(1u16.to_le_bytes());
    h.extend(48_000u32.to_le_bytes());
    h.extend(96_000u32.to_le_bytes());
    h.extend(2u16.to_le_bytes());
    h.extend(16u16.to_le_bytes());
    h.extend(b"data");
    h.extend((n * 2).to_le_bytes());
    for x in wav {
        h.extend(((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    f.write_all(&h).expect("write");
}
