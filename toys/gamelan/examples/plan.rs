//! Writes the plans whose taps fall on the beat: the toy's clock is the same every run (it opens at the
//! same place in the piece and the check steps it at the plan's frame rate), so the strokes' times can be
//! worked out here and the taps put on them, as a player keeping time would.
//!
//! `cd toys && cargo run --release -p gamelan --example plan -- gamelan/plans`
//! writes `match.json` (two players, the saron and the kenong, a whole performance, a little off the beat
//! as a person is) and `miss.json` (the same start, then the saron's player tapping off the beat: a dead
//! stroke each time, and the passage lost) and `start.json` (the film: the gamelan playing itself, then a
//! player on the saron keeping time, a beginner's taps anywhere at random, two missed strokes, and the
//! saron on the beat again; each finger held a moment so the film shows where it lands).

use gamelan::cycle::{Cycle, Inst, Part, Stroke};
use toy_kit::seats::Seats;

const FPS: f64 = 30.0;

/// The strokes of `parts` from `t0` (when the match starts) for `secs`, as (time, part) pairs.
fn strokes(t0: f64, secs: f64, parts: &[Part]) -> Vec<(f64, Part)> {
    strokes_of(t0, secs, parts)
        .into_iter()
        .map(|(t, p, _)| (t, p))
        .collect()
}

/// The same with each stroke's instrument and note.
fn strokes_of(t0: f64, secs: f64, parts: &[Part]) -> Vec<(f64, Part, Inst)> {
    let mut c = Cycle::new();
    c.beat = 0.6;
    let mut out = Vec::new();
    let mut seen: Vec<(f64, Part, Inst)> = Vec::new();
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
                    seen.push((t - dt + f * dt, p, s.inst));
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
    start(&dir);
}

/// A hash in 0..1.
fn hash(k: f64) -> f64 {
    ((k * 12.9898).sin() * 43758.5453).fract().abs()
}

/// The film: five seconds of the gamelan alone, then touches, all in the first passage (lancar).
fn start(dir: &str) {
    let pts = [393.0, 852.0];
    let seats = Seats::facing(4, pts);
    // a point in seat `i`'s own frame, as fractions of its size
    let at = |i: usize, u: f64, v: f64| {
        let s = seats.seat(i);
        let [w, d] = s.size();
        let q = s.to_screen([w * u, d * v]);
        format!("[{:.1}, {:.1}]", q[0], q[1])
    };
    // the saron's key a stroke plays (instruments.rs: seven keys across 84% of the width from 8%)
    let key = |inst: Inst| {
        let k = match inst {
            Inst::Saron(1, _) => 1,
            Inst::Saron(2, _) => 2,
            Inst::Saron(3, _) => 3,
            Inst::Saron(5, _) => 4,
            Inst::Saron(_, _) => 5,
            _ => 3,
        } as f64;
        at(0, 0.08 + 0.12 * (k + 0.5), 0.62)
    };
    let hold = |t: f64, q: String| format!("{{\"t\": {t:.3}, \"hold\": {q}, \"for\": 0.14}}");
    let t0 = 5.0;
    let saron = strokes_of(t0 - 0.3, 11.0, &[Part::Saron]);
    let mut ev = Vec::new();
    // the first touch, on the first stroke after five seconds, starts the performance; the strokes'
    // times are the same either way (the match keeps the piece's pace)
    for &(t, _, inst) in &saron {
        let late = (hash(t) - 0.5) * 0.06;
        if t < t0 {
            continue;
        }
        if t < 9.0 || (14.5..15.6).contains(&t) {
            // keeping time, a little early or late
            ev.push(hold(t + late, key(inst)));
        } else if (11.9..14.4).contains(&t) {
            // missed: half a beat late, between the strokes, the mallet on a key still held
            ev.push(hold(t + 0.5, key(inst)));
        }
    }
    // a beginner, anywhere, at any moment: the gongs, the kenong, the drum, the saron
    for k in 0..9 {
        let t = 9.2 + k as f64 * 0.37 + hash(k as f64 + 0.5) * 0.2;
        let i = [2, 3, 1, 2, 0, 3, 3, 1, 2][k];
        ev.push(hold(
            t,
            at(
                i,
                0.2 + 0.6 * hash(k as f64 + 0.25),
                0.25 + 0.3 * hash(k as f64 + 0.75),
            ),
        ));
    }
    ev.sort_by(|a, b| {
        let t = |s: &str| {
            s[6..]
                .split(',')
                .next()
                .unwrap_or("0")
                .parse::<f64>()
                .unwrap_or(0.0)
        };
        t(a).total_cmp(&t(b))
    });
    let plan = format!(
        "{{ \"_\": \"The film: the gamelan plays itself (the saron's rays in its blue, inviting), then a player keeps time on the saron, a beginner taps anywhere at random, the saron's player misses twice between strokes (dead strokes), and keeps time again; each finger held a moment.\", \"size\": [1179, 2556], \"ppp\": 3, \"seconds\": 20, \"fps\": 24, \"events\": [{}], \"film\": {{ \"from\": 0.0, \"to\": 20.0, \"every\": 0.041666667, \"fingers\": true }}, \"shots\": [{{\"t\": 3.0, \"name\": \"alone\"}}, {{\"t\": 7.0, \"name\": \"keeping\"}}, {{\"t\": 10.5, \"name\": \"beginner\"}}, {{\"t\": 13.3, \"name\": \"miss\"}}], \"audio\": true }}\n",
        ev.join(", ")
    );
    std::fs::write(format!("{dir}/start.json"), plan).expect("write start.json");
}
