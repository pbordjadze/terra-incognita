use super::*;
use crate::river::toward;
use toy_kit::together::relay::{Phone, Relay};
use toy_kit::together::{Ask, State, Together};

fn game() -> Together {
    Together::new("pteroptyx", 4)
}

struct Side {
    line: Line,
    river: River,
    net: Net,
    /// This phone's own clock is the test's plus this (phones don't share a clock).
    skew: f64,
    heard: usize,
}

fn phone(seed: u64, skew: f64) -> Side {
    Side {
        line: Line::default(),
        river: River::new(0, seed),
        net: Net::default(),
        skew,
        heard: 0,
    }
}

fn run(relay: &mut Relay, ps: &mut [&mut Side], from: f64, to: f64) {
    let dt = 1.0 / 30.0;
    let mut t = from;
    while t <= to {
        for (i, p) in ps.iter_mut().enumerate() {
            let own = t + p.skew;
            p.line.tick(own, Some(&game()));
            p.river.step(dt as f32);
            let h = p.net.tick(&mut p.line, &mut p.river, own, dt as f32);
            p.heard += h.taps.len();
            for op in p.line.take_ops() {
                relay.op(i as Phone, op, t);
            }
        }
        for (i, a) in relay.due(t) {
            ps[i].line.ask(a, Some(&game()));
        }
        t += dt;
    }
}

fn meet(relay: &mut Relay, a: &mut Side, b: &mut Side) {
    a.line.tick(a.skew, Some(&game()));
    a.line.ask(Ask::Start, Some(&game()));
    let code = a.line.code().unwrap_or("").to_string();
    b.line.ask(Ask::Join(code), Some(&game()));
    run(relay, &mut [a, b], 0.0, 1.0);
    assert_eq!(b.line.state(), State::Open);
}

#[test]
fn a_friend_learns_the_keepers_clock_and_night() {
    let mut relay = Relay::new(0.3);
    let (mut a, mut b) = (phone(5, 0.0), phone(99, 1234.5));
    meet(&mut relay, &mut a, &mut b);
    run(&mut relay, &mut [&mut a, &mut b], 1.0, 8.0);
    let t = 8.0;
    let shared_a = a.net.now(t + a.skew);
    let shared_b = b.net.now(t + b.skew);
    assert!(
        (shared_a - shared_b).abs() < 0.05,
        "{shared_a} vs {shared_b}"
    );
    assert_eq!(b.river.seed, a.river.seed);
    assert!((a.river.age - b.river.age).abs() < 0.3);
    // and the trees agree, patch by patch
    let (pa, pb) = (a.river.patches(), b.river.patches());
    let off: f32 = pa
        .iter()
        .zip(&pb)
        .map(|(x, y)| toward(x.0, y.0).abs())
        .fold(0.0, f32::max);
    assert!(off < 0.12, "patches differ by {off}");
}

#[test]
fn a_late_tap_lands_on_its_beat() {
    let mut relay = Relay::new(0.35);
    let (mut a, mut b) = (phone(5, 0.0), phone(99, -50.0));
    meet(&mut relay, &mut a, &mut b);
    run(&mut relay, &mut [&mut a, &mut b], 1.0, 6.0);
    let p = b.river.trees[1].crown;
    b.river.pulse(p, 0.0);
    b.net.tap(&mut b.line, p, 6.0 + b.skew);
    run(&mut relay, &mut [&mut a, &mut b], 6.0, 7.0);
    assert_eq!(a.heard, 1);
    let (pa, pb) = (a.river.patches(), b.river.patches());
    let off = toward(pa[PATCHES_A_TREE].0, pb[PATCHES_A_TREE].0).abs();
    assert!(off < 0.15, "tree 1 differs by {off} after the tap");
}

#[test]
fn the_keeper_leaving_leaves_the_river_going() {
    let mut relay = Relay::new(0.1);
    let (mut a, mut b) = (phone(5, 0.0), phone(99, 7.0));
    meet(&mut relay, &mut a, &mut b);
    run(&mut relay, &mut [&mut a, &mut b], 1.0, 4.0);
    let seed = b.river.seed;
    relay.drop_phone(0, 4.0);
    a.line.ask(Ask::Leave, Some(&game()));
    run(&mut relay, &mut [&mut a, &mut b], 4.0, 8.0);
    assert!(b.line.keeper());
    assert_eq!(b.river.seed, seed, "no reset");
    assert!(b.net.friends.iter().all(|f| f.gone.is_some()) || b.net.friends.is_empty());
}

#[test]
fn junk_from_a_friend_does_nothing_bad() {
    let mut relay = Relay::new(0.05);
    let (mut a, mut b) = (phone(5, 0.0), phone(6, 3.0));
    meet(&mut relay, &mut a, &mut b);
    let junk = [
        r#"{"k":"t","x":1e30,"y":-5,"at":1e300}"#,
        r#"{"k":"t","x":0.5,"y":0.4,"at":-1e20}"#,
        r#"{"k":"w","s":1,"night":4000000000,"seed":1,"age":1,"stars":1,"on":true,"ph":[],"ec":[]}"#,
        r#"{"k":"w","s":1,"night":3,"seed":1,"age":1e30,"stars":4294967295,"on":true,"ph":[5000,-30000],"ec":[[1,1e300,-1]]}"#,
        r#"{"k":"c","s":"x"}"#,
        "not json",
        "",
    ];
    for j in junk {
        b.line.send(j);
    }
    run(&mut relay, &mut [&mut a, &mut b], 1.0, 3.0);
    assert!(a.river.flies.iter().all(|f| f.phase.is_finite()));
    assert!(a.river.age.is_finite() && a.river.age < 1000.0);
    assert!(a.net.friends.len() <= MOST_FRIENDS);
}
