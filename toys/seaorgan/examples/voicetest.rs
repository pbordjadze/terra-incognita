//! The whole sound without pictures: one flight's five pipes given a steady wind for a second, then let
//! go, printing the level each tenth of a second: `cd toys && cargo run --release -p seaorgan --example voicetest`.
use seaorgan::sound::{Ears, Voice};
use toy_kit::Synth;
fn main() {
    let ears = Ears::new();
    let mut v = Voice::new(ears.clone());
    let mut buf = vec![0.0f32; 480 * 2];
    for b in 0..300 {
        let on = (50..150).contains(&b);
        for p in 15..20 {
            ears.wind[p].set(if on { 0.8 } else { 0.0 });
        }
        v.render(&mut buf, 2, 48_000.0);
        if b % 10 == 0 {
            let rms = (buf.iter().map(|x| x * x).sum::<f32>() / buf.len() as f32).sqrt();
            println!(
                "{:4.2}s {:6.1} dB",
                b as f32 * 0.01,
                20.0 * rms.max(1e-9).log10()
            );
        }
    }
}
