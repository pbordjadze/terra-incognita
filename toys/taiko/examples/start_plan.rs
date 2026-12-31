//! The start plan's touches, worked out against the lesson itself (painting-company row 217): the toy
//! plays itself for a while, then a beginner takes the drum (taps anywhere, on and off the beat, a dead
//! stroke, a missed one) and then plays the answers back cleanly, so the film shows a player's touch, a
//! hit and a miss. It runs the same `Lesson` the toy does, at the plan's frame rate, so the answers' times
//! are the toy's own; the touches are points (not named places), so the check's film draws a ring at each.
//!
//!     cargo run --release -p taiko --example start_plan > toys/taiko/plans/start.json
//!
//! Then `tools/toys/taiko/fingers.py` marks each touch on the film's frames.

use taiko::drums::Kind;
use taiko::game::{Lesson, Part, SLOTS};
use taiko::print::Frame;
use taiko::scene::Layout;
use toy_kit::seats::Seats;

const SIZE: [f64; 2] = [393.0, 852.0];
const FPS: f64 = 24.0;
const SECONDS: f64 = 30.0;
const TAKE: f64 = 7.0;

struct Drum {
    layout: Layout,
}

impl Drum {
    /// A point on the big drum (screen points): `d` a share of the head's radius, `a` an angle.
    fn at(&self, d: f64, a: f64) -> [f64; 2] {
        let l = &self.layout;
        let q = [
            l.big_c[0] + l.big_r * d * a.cos(),
            l.big_c[1] + l.big_r * d * a.sin(),
        ];
        let p = l.big.px(q);
        let r = |x: f32| (x as f64 / l.big.ppp * 10.0).round() / 10.0;
        [r(p[0]), r(p[1])]
    }

    fn spot(&self, kind: Kind, n: usize) -> [f64; 2] {
        let wob = (n as f64 * 2.39).sin();
        match kind {
            Kind::Don => self.at(0.18 + 0.12 * wob.abs(), n as f64 * 2.1),
            // the rim at the far shoulders, side by side
            Kind::Ka => {
                let side = if n.is_multiple_of(2) { -1.0 } else { 1.0 };
                self.at(1.16, std::f64::consts::FRAC_PI_2 + side * (1.0 + 0.1 * wob))
            }
        }
    }

    fn local(&self, p: [f64; 2]) -> [f32; 2] {
        let l = &self.layout;
        let q = l.big.local(p);
        [
            ((q[0] - l.big_c[0]) / l.big_r) as f32,
            ((q[1] - l.big_c[1]) / l.big_r) as f32,
        ]
    }
}

fn main() {
    let seats = Seats::facing(2, SIZE);
    let ppp = 3.0;
    let drum = Drum {
        layout: Layout::new(Frame::of(seats.seat(0), ppp), Frame::of(seats.seat(1), ppp)),
    };
    let mut lesson = Lesson::new(0.0, 0x5AD0);
    lesson.bar.start = -lesson.bar.len * 0.6;
    // the beginner's first taps: anywhere on the drum, in no time with anything
    let mut taps: Vec<(f64, [f64; 2], &str)> = vec![
        (
            TAKE,
            drum.at(0.35, 1.0),
            "the first touch takes the drum: a count in",
        ),
        (
            TAKE + 0.55,
            drum.at(1.15, 0.6),
            "a rim stroke, anywhere in the count",
        ),
        (TAKE + 0.9, drum.at(0.55, 3.6), "off the centre"),
        (TAKE + 1.6, drum.at(0.1, 0.0), ""),
    ];
    let mut answers = 0;
    let mut planned_for = f64::NAN;
    let mut n = 0;
    let mut frame = 0u32;
    let mut done = 0usize;
    loop {
        let t = frame as f64 / FPS;
        if t > SECONDS {
            break;
        }
        // the touches due by this frame, then the frame's update, as the check plays them
        taps.sort_by(|a, b| a.0.total_cmp(&b.0));
        while done < taps.len() && taps[done].0 <= t {
            let (at, p, _) = taps[done];
            let spot = drum.local(p);
            let d = (spot[0] * spot[0] + spot[1] * spot[1]).sqrt() as f64;
            let kind = if d < taiko::scene::KA_FROM {
                Kind::Don
            } else {
                Kind::Ka
            };
            lesson.strike(at, kind, spot, 0.9);
            done += 1;
        }
        lesson.update(t);
        // as each answer bar is planned, the player's touches for it
        let bar = lesson.next_bar().filter(|b| b.part == Part::Answer);
        if let Some(bar) = bar.filter(|b| b.start != planned_for && t >= TAKE) {
            planned_for = bar.start;
            answers += 1;
            for i in 0..SLOTS {
                let Some(k) = lesson.phrase[i] else { continue };
                n += 1;
                let late = [0.018, -0.012, 0.03, -0.02][n % 4];
                match answers {
                    // the beginner: the first stroke late, two strokes where none was asked (the second
                    // pressed dead), the rest of the phrase missed
                    1 if i == 0 => {
                        taps.push((bar.at(i) + 0.07, drum.spot(k, n), "late, but in the window"));
                        taps.push((
                            bar.at(i) + bar.slot() * 1.5,
                            drum.spot(Kind::Don, n + 1),
                            "a stroke none asked for",
                        ));
                        taps.push((
                            bar.at(i) + bar.slot() * 2.5,
                            drum.spot(Kind::Don, n + 2),
                            "another: pressed dead",
                        ));
                    }
                    1 => {}
                    // then the answers played back, a little either side of the beat
                    _ => taps.push((bar.at(i) + late, drum.spot(k, n), "")),
                }
            }
        }
        frame += 1;
    }
    taps.sort_by(|a, b| a.0.total_cmp(&b.0));
    let events: Vec<String> = taps
        .iter()
        .map(|(t, p, _)| format!("    {{ \"t\": {t:.3}, \"tap\": [{}, {}] }}", p[0], p[1]))
        .collect();
    let shots = [0.1, 3.0, 6.0, 7.05, 9.0, 12.4, 13.5, 16.0, 22.0, 28.0];
    println!(
        "{{ \"_\": \"Left alone, the shime keeps the ji, the sensei calls a bar on the big drum and a student answers by itself, the phrase growing. At {TAKE} s a beginner takes the drum: taps anywhere in the count, then a first answer late, with two strokes none asked for (the second pressed dead) and the rest missed (a blot). Then the answers played back clean (red seals), the phrase growing. Made by examples/start_plan.rs.\", \"size\": [1179, 2556], \"ppp\": 3, \"seconds\": {SECONDS}, \"fps\": {FPS},\n  \"events\": [\n{}\n  ],\n  \"film\": {{ \"from\": 0.0, \"to\": {SECONDS}, \"every\": 0.041666667, \"fingers\": true }},\n  \"shots\": {shots:?}, \"audio\": true }}",
        events.join(",\n")
    );
}
