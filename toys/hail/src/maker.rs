//! Writes `plans/played.json`, a round played by a finger that knows the storm (`Storm::balance`'s aim:
//! into the core while the stone is low, to its edge as it rides up into the cold), by running the storm
//! as the toy will (its opening, the plan's frames) and dragging to where that player would. Run:
//!
//!     cargo test --release -p hail --lib maker -- --ignored --nocapture
//!
//! (it writes the plan), and play it with `hail-check play toys/hail/plans/played.json <out>`.

use crate::storm::{self, Phase, Storm};

const FPS: f64 = 30.0;
const SECONDS: f64 = 60.0;
/// The plan's screen, points.
const W: f64 = 393.0;
const H: f64 = 852.0;

fn px(x: f64) -> f64 {
    ((0.5 + x / (2.0 * storm::HALF)) * W).clamp(4.0, W - 4.0)
}

#[test]
#[ignore]
fn maker() {
    let mut s = Storm::new(crate::SEED);
    for _ in 0..(crate::OPENING * 30.0) as usize {
        s.step(1.0 / 30.0, 0.0);
    }
    let mut events = vec![r#"{"t": 0.0, "gravity": [0, -0.6, -0.8]}"#.to_string()];
    let mut target: Option<f64> = None;
    let mut span = (0.0, 0.0);
    let mut last = 0.0;
    let mut t = 0.0;
    let mut first = true;
    let y = H * 0.55;
    let mut kept = 0;
    while t < SECONDS {
        let dt = 1.0 / FPS;
        t += dt;
        // a finger held and moved to a new aim every 0.4 s while the first round flies (lifted for a
        // frame between: a plan's drag is a finger down, moved and lifted)
        if target.is_some() && t - last > 0.38 {
            target = None;
        }
        if kept == 0 && s.phase == Phase::Flying && t > 1.5 && t - last > 0.4 {
            let aim = s.core + 1.2 * smooth(7.5, 9.5, s.z);
            let from = target.unwrap_or(s.x);
            events.push(format!(
                r#"{{"t": {:.3}, "drag": [[{:.1}, {y:.1}], [{:.1}, {y:.1}]], "for": 0.37}}"#,
                t,
                px(from),
                px(aim)
            ));
            if first {
                s.claim();
                first = false;
            }
            target = Some(aim);
            span = (from, aim);
            last = t;
        }
        // the finger moves from the stone to the aim over the drag
        let k = ((t - last) / 0.37).clamp(0.0, 1.0);
        let steer = match target {
            Some(_) => ((span.0 + (span.1 - span.0) * k - s.x) * 2.2).clamp(-1.0, 1.0),
            None => 0.0,
        };
        if s.step(dt, steer) {
            kept += 1;
            eprintln!("landed at {t:.1} s, {:.2} cm", s.d);
        }
    }
    let plan = format!(
        r#"{{"audio": true, "film": {{"from": 0, "to": {SECONDS}, "every": 0.0333}}, "size": [590, 1278], "ppp": 1.5, "seconds": {SECONDS}, "fps": {FPS},
  "_": "Written by src/maker.rs: a round played by a finger that knows the storm, dragging the stone into the core while it is low in the wet cloud and out to the core's edge as it rides up into the cold. It grows to a big stone, falls, is cut open beside the thing it is as big as and kept in the first player's colour. Played beside plans/untouched.json.",
  "events": [
    {}],
  "shots": [{{"t": 6, "name": "early"}}, {{"t": 20, "name": "growing"}}, {{"t": 36, "name": "big"}}, {{"t": 44.2, "name": "cut-open"}}, {{"t": 48, "name": "kept"}}]}}"#,
        events.join(",\n    ")
    );
    let to = concat!(env!("CARGO_MANIFEST_DIR"), "/plans/played.json");
    std::fs::write(to, plan + "\n").expect("plans/played.json");
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
