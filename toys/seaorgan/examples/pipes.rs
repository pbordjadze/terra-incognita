//! Each pipe of the organ blown alone, then a section's chord, written as a WAV to listen to and to measure
//! its pitch: `cd toys && cargo run --release -p seaorgan --example pipes -- <out.wav>`.
use seaorgan::organ::{pitch, Pipe, Voicing, PER, PIPES};

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "pipes.wav".into());
    let rate = 48_000.0f32;
    let mut pipes: Vec<Pipe> = (0..PIPES).map(|i| Pipe::new(i as u32 + 7)).collect();
    let voicing: Vec<Voicing> = (0..PIPES)
        .map(|p| Voicing::new(pitch(p, true), rate))
        .collect();
    let mut s = Vec::new();
    // pipes 0..10 alone, 1.2 s each (wind 0.8), then section 0's and 1's chords, then an overblown pipe
    let mut plan: Vec<(Vec<usize>, f32, f32)> = (0..10).map(|p| (vec![p], 0.8, 1.2)).collect();
    plan.push(((0..PER).collect(), 0.8, 2.5));
    plan.push(((PER..2 * PER).collect(), 0.8, 2.5));
    plan.push((vec![1], 1.5, 2.0));
    for (on, wind, secs) in plan {
        let n = (secs * rate) as usize;
        for k in 0..n {
            let t = k as f32 / rate;
            let mut x = 0.0;
            for (p, pipe) in pipes.iter_mut().enumerate() {
                let w = if on.contains(&p) && t < secs - 0.4 {
                    wind
                } else if on.contains(&p) {
                    -0.15
                } else {
                    0.0
                };
                if pipe.awake(w) {
                    x += pipe.tick(&voicing[p], w, rate);
                }
            }
            s.push(x * 0.3);
        }
    }
    let mut f = Vec::new();
    let data = (s.len() * 2) as u32;
    f.extend_from_slice(b"RIFF");
    f.extend_from_slice(&(36 + data).to_le_bytes());
    f.extend_from_slice(b"WAVEfmt ");
    f.extend_from_slice(&16u32.to_le_bytes());
    f.extend_from_slice(&1u16.to_le_bytes());
    f.extend_from_slice(&1u16.to_le_bytes());
    f.extend_from_slice(&48_000u32.to_le_bytes());
    f.extend_from_slice(&96_000u32.to_le_bytes());
    f.extend_from_slice(&2u16.to_le_bytes());
    f.extend_from_slice(&16u16.to_le_bytes());
    f.extend_from_slice(b"data");
    f.extend_from_slice(&data.to_le_bytes());
    for x in s {
        f.extend_from_slice(&((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(&out, f).expect("write");
}
