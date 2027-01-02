//! What each phone in a room plan sounds like, for the evidence (the check records only the screen's
//! sound): `cargo run -p howl --bin howl-pad-sound --release -- <plan.json> <out-dir>` writes
//! `<out-dir>/pad<n>.wav` (48 kHz, stereo, 16-bit) for each of the plan's `pads`, made by the phone's own
//! synth (`sound.rs`, its wolf in the hand, the world off) from that pad's touches as `pad.rs` takes them.
//! It leaves out the beating a phone hears on another's note (that needs the screen's word). Mix them
//! under the screen's `audio.wav` with ffmpeg's `amix` (`tools/toys/howl/evidence.sh`).

use howl::pad::Pad;
use howl::sound::{Near, Sound, PAD_GAIN, SLOTS};
use howl::voice::{self, Voice};
use std::io::Write;

const RATE: f64 = 48_000.0;
const STEP: f64 = 1.0 / 60.0;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let (Some(plan), Some(out)) = (args.get(1), args.get(2)) else {
        anyhow::bail!("usage: howl-pad-sound <plan.json> <out-dir>");
    };
    let plan: serde_json::Value = serde_json::from_slice(&std::fs::read(plan)?)?;
    let seconds = plan["seconds"].as_f64().unwrap_or(10.0);
    std::fs::create_dir_all(out)?;
    for (i, pad) in plan["pads"].as_array().into_iter().flatten().enumerate() {
        let path = format!("{out}/pad{}.wav", i + 1);
        write_wav(&path, &render(pad, seconds))?;
        println!("pad {} sound {path}", i + 1);
    }
    Ok(())
}

/// The pad's touches as (time, pitch or None for a lift), in order.
fn touches(pad: &serde_json::Value) -> Vec<(f64, Option<f32>)> {
    let size = pad["size"].as_array();
    let h = size
        .and_then(|s| s.get(1))
        .and_then(|v| v.as_f64())
        .unwrap_or(2556.0);
    let ppp = pad["ppp"].as_f64().unwrap_or(3.0).max(0.1);
    let mut out = Vec::new();
    for e in pad["events"].as_array().into_iter().flatten() {
        let t = e["t"].as_f64().unwrap_or(0.0);
        for (key, on) in [("down", true), ("move", true), ("up", false)] {
            if let Some(y) = e[key].get(1).and_then(|v| v.as_f64()) {
                out.push((t, on.then(|| Pad::pitch_at(y, h / ppp))));
            }
        }
        if e["together"].as_str() == Some("leave") {
            out.push((t, None));
        }
    }
    out
}

fn render(pad: &serde_json::Value, seconds: f64) -> Vec<f32> {
    let events = touches(pad);
    let sound = Sound::default();
    sound.gain(PAD_GAIN);
    sound.world(0.0);
    for i in 1..SLOTS {
        sound.silence(i);
    }
    let mut synth = sound.synth();
    synth.prepare(RATE);
    let mut v = Voice::new(0.5);
    let mut out = Vec::new();
    let mut next = 0;
    let mut t = 0.0;
    let mut buf = vec![0.0f32; (RATE * STEP) as usize * 2];
    while t < seconds {
        while let Some(&(at, p)) = events.get(next) {
            if at > t {
                break;
            }
            match p {
                Some(p) => v.hold(p),
                None => v.release(),
            }
            next += 1;
        }
        v.step(STEP as f32);
        // (as `toy.rs`'s pad_sound sets it)
        sound.voice(
            0,
            voice::hz(v.pitch),
            v.level * 0.9,
            0.5,
            Near::Hand,
            false,
            0.0,
        );
        buf.iter_mut().for_each(|x| *x = 0.0);
        synth.render(&mut buf, 2, RATE);
        out.extend_from_slice(&buf);
        t += STEP;
    }
    out
}

fn write_wav(path: &str, samples: &[f32]) -> anyhow::Result<()> {
    let data = (samples.len() * 2) as u32;
    let mut f = std::io::BufWriter::new(std::fs::File::create(path)?);
    f.write_all(b"RIFF")?;
    f.write_all(&(36 + data).to_le_bytes())?;
    f.write_all(b"WAVEfmt ")?;
    f.write_all(&16u32.to_le_bytes())?;
    f.write_all(&1u16.to_le_bytes())?;
    f.write_all(&2u16.to_le_bytes())?;
    f.write_all(&(RATE as u32).to_le_bytes())?;
    f.write_all(&(RATE as u32 * 4).to_le_bytes())?;
    f.write_all(&4u16.to_le_bytes())?;
    f.write_all(&16u16.to_le_bytes())?;
    f.write_all(b"data")?;
    f.write_all(&data.to_le_bytes())?;
    for s in samples {
        let x = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        f.write_all(&x.to_le_bytes())?;
    }
    Ok(())
}
