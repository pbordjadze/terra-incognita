//! The opening's sound split into its parts, to weigh the organ against the sea: the toy's own sea run for
//! 20 s untouched (with a finger held from 6 to 9 s), its sound written three times, whole, the organ alone
//! and the sea alone (`<out>-all.wav`, `-organ.wav`, `-sea.wav`):
//! `cd toys && cargo run --release -p seaorgan --example stems -- /tmp/stems`, then
//! `python3 tools/toys/seaorgan/listen.py <out>-organ.wav --bands --window 4`.
use seaorgan::organ::{PIPES, SECTIONS};
use seaorgan::sea::Sea;
use seaorgan::sound::{Ears, Voice};
use toy_kit::Synth;

fn run(organ: bool, sea_on: bool) -> Vec<f32> {
    let ears = Ears::new();
    let mut v = Voice::new(ears.clone());
    let mut s = Sea::new();
    let mut out = Vec::new();
    let mut buf = vec![0.0f32; 800 * 2];
    for f in 0..1200 {
        if f == 360 {
            s.press(1, 3.5, 0.2);
        }
        if f == 540 {
            s.lift(1);
        }
        s.run(1.0 / 60.0);
        for p in 0..PIPES {
            ears.wind[p].set(if organ { s.wind[p] as f32 } else { 0.0 });
        }
        if sea_on {
            for k in 0..SECTIONS {
                if s.slaps[k] > 0.0 {
                    ears.slap[k].add(s.slaps[k] as f32);
                }
            }
            ears.sea.set(s.stir() as f32);
        }
        v.render(&mut buf, 2, 48_000.0);
        out.extend_from_slice(&buf);
    }
    out
}

fn write(path: &str, s: &[f32]) {
    let data = (s.len() * 2) as u32;
    let mut f = Vec::new();
    f.extend_from_slice(b"RIFF");
    f.extend_from_slice(&(36 + data).to_le_bytes());
    f.extend_from_slice(b"WAVEfmt ");
    for v in [16u32, 0x0002_0001, 48_000, 192_000, 0x0010_0004] {
        f.extend_from_slice(&v.to_le_bytes());
    }
    f.extend_from_slice(b"data");
    f.extend_from_slice(&data.to_le_bytes());
    for x in s {
        f.extend_from_slice(&((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(path, f).expect("write");
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "stems".into());
    write(&format!("{out}-all.wav"), &run(true, true));
    write(&format!("{out}-organ.wav"), &run(true, false));
    write(&format!("{out}-sea.wav"), &run(false, true));
}
