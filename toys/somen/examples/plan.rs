//! Writes the tilts of a plan that plays one real round, for the film and the comparisons: the flume run
//! headless from the toy's opening, frame for frame as the check runs it (30 a second, the first frame's
//! step 0 s), a hand's control chosen each frame and written as the phone's lean, read back through the
//! toy's own level (`somen::level`), so the plan plays in the toy exactly as here.
//!
//!     cd toys && cargo run --release -p somen --example plan -- <seconds> <claim_at> [good|flat|late] > events.json
//!
//! `good` rushes each bundle past the others and slows it for the guest who asked (`Flume::pilot`), `flat`
//! holds the flume flattest, `late` rushes but never slows. Prints the events' JSON array; each round's
//! fills on stderr.
use somen::flume::{Flume, Phase};
use somen::level::{self, Level};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seconds: f64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(48.0);
    let claim_at: f64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(1.5);
    let how = a.get(3).cloned().unwrap_or_else(|| "good".into());
    let mut f = Flume::new(somen::SEED);
    for _ in 0..(somen::OPENING * 30.0) as usize {
        let u = f.pilot();
        f.step(1.0 / 30.0, u);
    }
    let (y, z) = (-0.6f64, -0.8f64);
    let mut lv = Level::default();
    let mut events = vec![format!("{{\"t\": 0.0, \"gravity\": [0.0, {y}, {z}]}}")];
    let mut gx = 0.0f64;
    let mut rounds = f.rounds;
    let frames = (seconds * 30.0).round() as usize;
    for k in 0..frames {
        let t = k as f64 / 30.0;
        // (the check's own sum: one frame's time less the last's, not a thirtieth, so every float is the same)
        let dt = if k == 0 {
            0.0
        } else {
            t - (k - 1) as f64 / 30.0
        };
        // the hand: what it wants the flume to do now, as a lean from the level the toy holds
        if t >= claim_at {
            let want = match (f.phase, how.as_str()) {
                // one round: the hand is still once its tray is shown
                _ if f.rounds > 0 => 0.0,
                (Phase::Shown(_), _) => 0.0,
                (_, "flat") => -1.0,
                (_, "late") => f.pilot().max(0.0),
                _ => f.pilot(),
            };
            let n = lv.neutral.unwrap_or(gx);
            let target = n + level::lean_for(want);
            if (target - gx).abs() > 0.002 {
                gx = target;
                // the event's gravity, whose downhill's sideways part is exactly `gx`
                let x = gx;
                let r = (1.0 - x * x).max(0.0).sqrt();
                events.push(format!(
                    "{{\"t\": {t}, \"gravity\": [{x}, {}, {}]}}",
                    y * r,
                    z * r
                ));
            }
        }
        // the toy's update, as `Somen::update` does it
        let l = lv.lean(gx, t, dt, f.player.is_none());
        let (mut u, moved) = level::control(l);
        if moved {
            f.claim();
        }
        if f.player.is_none() && !moved {
            u = f.pilot();
        }
        f.step(dt, u);
        if f.rounds != rounds {
            rounds = f.rounds;
            lv.retake(t);
            eprintln!(
                "round ended at {t:.1}s: {:?}",
                f.marks.iter().flatten().last().map(|m| m.fills)
            );
        }
    }
    println!("[\n    {}\n]", events.join(",\n    "));
}
