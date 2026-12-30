//! Writes the start plan (`plans/start.json`): the opening untouched, then a beginner's random taps, a
//! phrase answered right and one answered with a wrong bell, every touch a fingertip held a moment at a point,
//! so the film draws its mark where each lands (`film.fingers`). It plays the round itself
//! (`game.rs`, headless) to learn each phrase before it answers it.
//!
//!     cargo run --release -p bianzhong --example start_plan > toys/bianzhong/plans/start.json

use bianzhong::bells::Rack;
use bianzhong::game::{beat_s, Note, Round};

const SIZE: [f64; 2] = [393.0, 852.0];
const STEP: f64 = 1.0 / 240.0;

fn run(r: &mut Round, to: f64) {
    let mut t = r.call_at().min(to);
    while t < to {
        t += STEP;
        r.update(t, 0.15);
        r.asks.clear();
    }
}

fn main() {
    let rack = Rack::new(SIZE);
    let mut r = Round::new(0x433);
    let mut taps: Vec<(f64, [f64; 2])> = Vec::new();
    // 1. the opening, untouched: the painted players call and answer each other for an exchange
    run(&mut r, 6.6);
    let mut now = 6.6;
    let mut tap = |r: &mut Round, now: &mut f64, t: f64, p: [f64; 2]| {
        while *now < t {
            *now += STEP;
            r.update(*now, 0.15);
            r.asks.clear();
        }
        if let Some((i, x)) = rack.hit(p) {
            r.struck(i, x, t);
        }
        taps.push((t, p));
    };
    // 2. a beginner: random taps on the melody bells across the next call and answer, out of time
    let mut seed = 0x5eed_u32;
    let mut rnd = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f64 / u32::MAX as f64
    };
    let first = r.call_at();
    let mut t = first + 0.6;
    while t < first + 6.0 {
        let i = (rnd() * 6.0) as usize % 6;
        let x = (rnd() * 2.0 - 1.0) as f32 * 0.8;
        tap(&mut r, &mut now, t, rack.places[i].spot(x));
        t += 0.35 + rnd() * 0.6;
    }
    // 3 and 4: the next two calls answered: the first right (a little late or early, as a hand is), the
    // second right but for its last melody note, a wrong bell
    for go in 0..2 {
        // wait for the next call to begin, then learn its phrase
        let start = loop {
            now += STEP;
            r.update(now, 0.15);
            r.asks.clear();
            if r.call_at() > now && r.call_at() - now < 0.5 {
                break r.call_at();
            }
        };
        let a0 = start + 4.0 * beat_s();
        let notes: Vec<Note> = r
            .phrase()
            .iter()
            .copied()
            .filter(|n| n.tier() == 0)
            .collect();
        for (k, n) in notes.iter().enumerate() {
            let late = [0.03, -0.02, 0.045, 0.01, -0.035, 0.02][k % 6];
            let bell = if go == 1 && k + 1 == notes.len() {
                (n.bell + 2) % 6
            } else {
                n.bell
            };
            tap(
                &mut r,
                &mut now,
                a0 + n.beat * beat_s() + late,
                rack.places[bell].spot(n.x()),
            );
        }
        eprintln!(
            "go {go}: call at {start:.2}, {} melody notes, score now {}",
            notes.len(),
            r.score
        );
    }
    run(&mut r, now + 6.0);
    eprintln!("score at the end {}", r.score);
    let events: Vec<String> = taps
        .iter()
        .map(|(t, p)| {
            format!(
                "{{\"t\": {t:.3}, \"hold\": [{:.1}, {:.1}], \"for\": 0.15}}",
                p[0], p[1]
            )
        })
        .collect();
    let end = (taps.last().map(|t| t.0).unwrap_or(20.0) + 4.5).ceil();
    println!(
        "{{ \"_\": \"Made by examples/start_plan.rs. The opening untouched (the painted players call and answer, the drum keeps the beat), then a beginner's random taps on the melody bells, then a phrase answered right (the run up the bells, a gold ring by the drum) and one with a wrong last bell (the palm's choked clank, the bells stilled).\", \"size\": [1179, 2556], \"ppp\": 3, \"seconds\": {end}, \"fps\": 24,\n  \"events\": [\n    {}\n  ],\n  \"shots\": [{{\"t\": 0.1, \"name\": \"opening\"}}, {{\"t\": 18.05, \"name\": \"called\"}}, {{\"t\": 18.25, \"name\": \"hit\"}}, {{\"t\": 21.1, \"name\": \"held\"}}, {{\"t\": 26.95, \"name\": \"wrong\"}}], \"film\": {{\"from\": 0.0, \"to\": {end}, \"every\": 0.0417, \"fingers\": true}}, \"audio\": true }}",
        events.join(",\n    ")
    );
}
