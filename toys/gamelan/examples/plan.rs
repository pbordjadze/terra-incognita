//! Writes the plans whose taps fall on the beat: the toy's clock is the same every run (it opens at the
//! same place in the piece and the check steps it at the plan's frame rate), so the strokes' times can be
//! worked out here and the taps put on them, as a player keeping time would.
//!
//! `cd toys && cargo run --release -p gamelan --example plan -- gamelan/plans`
//! writes `match.json` (two players, the saron and the kenong, a whole performance, a little off the beat
//! as a person is) and `miss.json` (the same start, then the saron's player tapping off the beat: a dead
//! stroke each time, and the passage lost).

use gamelan::cycle::{Cycle, Part, Stroke};

const FPS: f64 = 30.0;

/// The strokes of `parts` from `t0` (when the match starts) for `secs`, as (time, part) pairs.
fn strokes(t0: f64, secs: f64, parts: &[Part]) -> Vec<(f64, Part)> {
    let mut c = Cycle::new();
    c.beat = 0.6;
    let mut out = Vec::new();
    let mut seen: Vec<(f64, Part)> = Vec::new();
    let mut t = 0.0;
    let mut started = false;
    let mut scratch: Vec<Stroke> = Vec::new();
    while t < t0 + secs {
        let dt = 1.0 / FPS;
        if !started && t + dt >= t0 {
            c.play_match();
            started = true;
        }
        let before = c.beat;
        c.run(dt, 0.12, &mut out);
        t += dt;
        for e in std::mem::take(&mut c.ended) {
            if e == 1 {
                c.suwuk();
            }
        }
        if t >= t0 {
            for &p in parts {
                scratch.clear();
                c.part_between(p, before, c.beat, &mut scratch);
                for s in &scratch {
                    // the stroke's own time, between the two frames
                    let f = (s.pos - before) / (c.beat - before).max(1e-9);
                    seen.push((t - dt + f * dt, p));
                }
            }
        }
    }
    seen
}

fn main() {
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "gamelan/plans".into());
    let spot = |p: Part| match p {
        Part::Saron => "\"saron\"",
        Part::Kenong => "\"kenong\"",
        Part::Gong => "\"gong\"",
        Part::Kendhang => "\"kendhang\"",
    };
    // a person's timing: a little early or late, a hash of the stroke
    let jitter = |k: usize| ((k as f64 * 12.9898).sin() * 43758.5453).fract() * 0.07 - 0.035;
    let t0 = 2.0;
    let mut ev = vec![format!("{{\"t\": {t0:.3}, \"tap\": \"saron\"}}")];
    for (k, (t, p)) in strokes(t0 + 0.05, 52.0, &[Part::Saron, Part::Kenong])
        .iter()
        .enumerate()
    {
        ev.push(format!(
            "{{\"t\": {:.3}, \"tap\": {}}}",
            t + jitter(k),
            spot(*p)
        ));
    }
    let plan = format!(
        "{{ \"_\": \"Two players, the saron and the kenong, keep time through a whole performance: lancar, the drum slowing it to tanggung, back up fast to the last gong; each passage held puts jasmine on the wheel.\", \"size\": [1179, 2556], \"ppp\": 3, \"seconds\": 58, \"fps\": 30, \"events\": [{}], \"shots\": [1.9, 6.0, 14.0, 24.0, 36.0, 47.0, 52.0, 56.0], \"audio\": true }}\n",
        ev.join(", ")
    );
    std::fs::write(format!("{dir}/match.json"), plan).expect("write match.json");
    // the miss: the saron's player off the beat by half
    let mut ev = vec![format!("{{\"t\": {t0:.3}, \"tap\": \"saron\"}}")];
    for (t, _) in strokes(t0 + 0.05, 14.0, &[Part::Saron]).iter().step_by(1) {
        ev.push(format!("{{\"t\": {:.3}, \"tap\": \"saron\"}}", t + 0.5));
    }
    let plan = format!(
        "{{ \"_\": \"The saron's player taps between the strokes: each touch a dead stroke, the mallet on a key still held, and the passage is lost; the gamelan plays on by itself.\", \"size\": [1179, 2556], \"ppp\": 3, \"seconds\": 22, \"fps\": 30, \"events\": [{}], \"shots\": [2.6, 6.0, 12.0, 20.0], \"audio\": true }}\n",
        ev.join(", ")
    );
    std::fs::write(format!("{dir}/miss.json"), plan).expect("write miss.json");
}
