//! The sea's calms, without pictures or fingers: runs the open sea for three minutes and prints the
//! longest stretch in which no pipe has more than a whisper of wind, and how much of the time is so
//! quiet: `cd toys && cargo run --release -p seaorgan --example calm`.
use seaorgan::sea::Sea;
fn main() {
    let mut s = Sea::new();
    let (dt, quiet_below) = (1.0 / 60.0, 0.25);
    let (mut run, mut longest, mut at, mut quiet) = (0.0f64, 0.0f64, 0.0f64, 0usize);
    let frames = 180 * 60;
    for f in 0..frames {
        s.run(dt);
        let most = s.wind.iter().copied().fold(0.0f64, f64::max);
        if most < quiet_below {
            run += dt;
            quiet += 1;
            if run > longest {
                longest = run;
                at = f as f64 * dt;
            }
        } else {
            run = 0.0;
        }
    }
    println!(
        "longest calm {longest:.2} s (ending {at:.1} s), quiet {:.1}% of the time",
        100.0 * quiet as f64 / frames as f64
    );
}
