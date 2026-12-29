//! A player who turns the phone in the swing's rhythm, played on the swing alone as the toy plays it
//! (`lib.rs`'s compass easing, the check's 24 frames a second and its heading ramps), so the plan it writes
//! (`plans/turn.json`, through `tools/toys/pendulum/plans.py`) shows an aimed round:
//! `cargo test --release -p pendulum --lib aimed -- --nocapture` prints its heading events as JSON.

use crate::swing::{omega, wrap, Swing, EARTH, PERIOD};
use std::f32::consts::PI;

/// The plan's frames, the toy's compass easing (`lib.rs` SETTLE) and how long each turn is ramped (s).
const DT: f64 = 1.0 / 24.0;
const SETTLE: f32 = 0.12;
const RAMP: f64 = 0.3;

/// Plays from plan time `t0` (heading `h0`) until the ring is down; returns the heading events, when, and
/// the round's misses.
pub fn play(t0: f64, h0: f32) -> (Vec<(f64, f32)>, f64, usize) {
    let mut s = Swing::new();
    let (mut eased, mut wanted, mut heading) = (h0, h0, h0);
    let mut events: Vec<(f64, f32)> = Vec::new();
    let mut ramp: Option<(f64, f32, f32)> = None;
    let mut t = 0.0;
    let mut begun = false;
    while t < 120.0 {
        // the plan's heading: ramped linearly over RAMP to each event's
        if let Some((at, from, to)) = ramp {
            let k = (((t - at) / RAMP) as f32).clamp(0.0, 1.0);
            heading = from + (to - from) * k;
            if k >= 1.0 {
                ramp = None;
            }
        }
        let d = heading - wanted;
        wanted += d;
        let step = (wanted - eased) * (1.0 - (-(DT as f32) / SETTLE).exp());
        eased += step;
        if !begun && (eased - h0).abs() > 6.0 {
            s.begin(s.t);
            begun = true;
        }
        let before = (omega() * s.t).sin();
        if step.abs() > 0.01 {
            s.play();
        }
        s.step(DT, -step.to_radians(), 0.0);
        let now = (omega() * s.t).sin();
        // the bob crosses the middle: turn to put the nearest standing peg under the end it goes to
        if t >= t0 && ramp.is_none() && before.signum() != now.signum() {
            let going_out = -now >= 0.0;
            let end = if going_out { s.alpha } else { s.alpha + PI };
            // the Earth's own turn until the bob gets there, a quarter period on
            let earth = EARTH * (PERIOD / 4.0) as f32;
            let need = s
                .pegs
                .iter()
                .filter(|p| !p.hit)
                .map(|p| wrap(end - earth - p.psi))
                .min_by(|a, b| a.abs().total_cmp(&b.abs()));
            if let Some(e) = need {
                // the floor turned by e (radians) is the heading turned by -e (degrees)
                let to = heading - e.to_degrees();
                ramp = Some((t, heading, to));
                events.push((t, to.rem_euclid(360.0)));
            }
        }
        t += DT;
        if !s.marks.is_empty() {
            return (events, t, s.marks[0].misses());
        }
    }
    (events, t, 0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn aimed() {
        let (events, t, misses) = super::play(1.5, 200.0);
        assert!(t < 60.0, "{t} s, {misses} misses");
        let json: Vec<String> = events
            .iter()
            .map(|(t, h)| {
                format!(
                    "{{\"t\": {t:.3}, \"heading\": {h:.2}, \"for\": {:.2}}}",
                    super::RAMP
                )
            })
            .collect();
        println!("AIMED {t:.2} {misses} [{}]", json.join(", "));
    }
}
