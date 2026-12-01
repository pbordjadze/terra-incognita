//! The crowd without pictures, to see what each rule does: two full cycles of the lights from the toy's
//! opening, for every setting of the switches, printing how many were about at most, how long a crossing
//! took on average and at worst, how many stood still in the road (slower than 0.3 m/s at the cycle's
//! busiest) and how fast the crossers went then, and how mixed the flows were: of each crosser's neighbours on the same crosswalk
//! in line with it (within 0.9 m to the side, 3 m ahead or behind), the share walking the other way: lanes
//! make it small, a well-stirred crowd about a half.
//!
//! With `long <minutes>` it runs the lights that long instead, cars and all, with the switches as the
//! toy opens, and prints at every red-every-way how many are still crossing (it should stay near none),
//! waiting and about, and how many cars got through that cycle (some every cycle).
//!
//!     cd toys && cargo run --release -p scramble --example measure [-- path/to/shibuya.json]
//!     cd toys && cargo run --release -p scramble --example measure -- long 20

use scramble::cars::Cars;
use scramble::crowd::{Crowd, Stage, MOST};
use scramble::signal::{Phase, Signal};
use scramble::site::{dot, len, sub, Site};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let long = args.iter().position(|a| a == "long");
    let path = args
        .iter()
        .find(|a| a.ends_with(".json"))
        .cloned()
        .unwrap_or_else(|| "scramble/data/shibuya.json".into());
    let site = Site::load(&std::fs::read(&path).expect("the site")).expect("parsed");
    if let Some(i) = long {
        let minutes: f32 = args.get(i + 1).and_then(|m| m.parse().ok()).unwrap_or(20.0);
        return lights_long(&site, minutes);
    }
    for rules in 0..4u32 {
        run(&site, rules & 1 == 0, rules & 2 == 0);
    }
}

/// The lights for `minutes`, cars and all: what is left over at each red every way.
fn lights_long(site: &Site, minutes: f32) {
    let mut crowd = Crowd::new(7);
    for i in 0..420 {
        crowd.arrive(site, i % 4, true);
    }
    let mut cars = Cars::new(site);
    let mut signal = Signal::new(2.0 - scramble::signal::CARS_S - scramble::signal::CLEAR_S);
    let dt = 1.0 / 30.0;
    let mut t = 0.0f32;
    let (mut through, mut most, mut full) = (0usize, 0usize, 0usize);
    let mut was = signal.phase;
    while t < minutes * 60.0 {
        t += dt;
        signal.step(t);
        crowd.step(site, &signal, dt);
        let before = cars.cars.len();
        cars.step(&signal, &crowd, t, dt);
        through += before.saturating_sub(cars.cars.len());
        most = most.max(crowd.walkers.len());
        full += usize::from(crowd.walkers.len() >= MOST);
        if signal.phase == Phase::Clear && was != Phase::Clear {
            let (wait, cross) = crowd.counts();
            println!(
                "t {t:6.0} s: still crossing {cross:3}, waiting {wait:4}, about {:4} (most {most:4}), cars through {through:3}, queued {:3}",
                crowd.walkers.len(),
                cars.cars.len()
            );
            through = 0;
            most = 0;
        }
        was = signal.phase;
    }
    println!("steps at the cap of {MOST}: {full}");
}

fn run(site: &Site, step_aside: bool, wait: bool) {
    let mut crowd = Crowd::new(7);
    crowd.rules.step_aside = step_aside;
    crowd.rules.wait = wait;
    for i in 0..420 {
        crowd.arrive(site, i % 4, true);
    }
    let mut signal = Signal::new(2.0 - scramble::signal::CARS_S - scramble::signal::CLEAR_S);
    let dt = 1.0 / 30.0;
    let mut t = 0.0f32;
    let mut most = 0;
    let mut started: std::collections::HashMap<u64, f32> = Default::default();
    let mut took = Vec::new();
    let (mut mixed, mut pairs) = (0usize, 0usize);
    let mut stuck = 0usize;
    let (mut speed, mut movers) = (0.0f32, 0usize);
    for _ in 0..(150.0 / dt) as usize {
        t += dt;
        signal.step(t);
        crowd.step(site, &signal, dt);
        most = most.max(crowd.walkers.len());
        for w in &crowd.walkers {
            let key = (w.out[1][0].to_bits() as u64) << 32 | w.out[1][1].to_bits() as u64;
            match w.stage {
                Stage::Cross => {
                    started.entry(key).or_insert(t);
                }
                Stage::Out => {
                    if let Some(s) = started.remove(&key) {
                        took.push(t - s);
                    }
                }
                _ => {}
            }
        }
        // sampled at the busiest moment of each walk: twelve seconds in
        if signal.go() && (signal.age(t) - 12.0).abs() < dt * 0.5 {
            let cross: Vec<_> = crowd
                .walkers
                .iter()
                .filter(|w| w.stage == Stage::Cross)
                .collect();
            stuck += cross.iter().filter(|w| len(w.v) < 0.3).count();
            speed += cross.iter().map(|w| len(w.v)).sum::<f32>();
            movers += cross.len();
            for w in &cross {
                for o in &cross {
                    let along = [w.kerb_n[1], -w.kerb_n[0]];
                    let d = sub(o.p, w.p);
                    let (lat, lon) = (dot(d, along).abs(), dot(d, w.kerb_n).abs());
                    if o.way.walk == w.way.walk && lat < 0.9 && lon < 3.0 && !std::ptr::eq(*w, *o) {
                        pairs += 1;
                        if dot(w.kerb_n, o.kerb_n) < 0.0 {
                            mixed += 1;
                        }
                    }
                }
            }
        }
    }
    took.sort_by(f32::total_cmp);
    let mean = took.iter().sum::<f32>() / took.len().max(1) as f32;
    let worst = took.last().copied().unwrap_or(0.0);
    println!(
        "step aside {:5} wait {:5}: most {most:4}, crossings {:4}, mean {mean:5.1} s, worst {worst:5.1} s, standing {stuck:3}, speed {:.2} m/s, mixed {:.2}",
        step_aside,
        wait,
        took.len(),
        speed / movers.max(1) as f32,
        mixed as f32 / pairs.max(1) as f32
    );
}
