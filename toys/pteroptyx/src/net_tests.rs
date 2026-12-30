use super::*;
use crate::river::River;
use toy_kit::together::relay::{Phone, Relay};
use toy_kit::together::{Ask, State, Together};

fn game() -> Together {
    Together::new("pteroptyx", 4)
}

struct Side {
    line: Line,
    world: World,
    net: Net,
    /// This phone's own clock is the test's plus this (phones don't share a clock).
    skew: f64,
    heard: usize,
}

fn phone(seed: u64, skew: f64) -> Side {
    Side {
        line: Line::default(),
        world: World::new(River::new(0, seed)),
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
            let h = p.net.tick(&mut p.line, &mut p.world, own, dt as f32);
            p.world.advance(p.net.target(own));
            p.net.after(&p.world);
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

/// Both rivers at the newest tick both kept: the same to the bit.
fn same(a: &Side, b: &Side) {
    let (h, x) = a.world.newest().expect("the keeper kept a snap");
    let back = (0..20u64)
        .map(|k| h - k * 12)
        .find_map(|k| Some((k, a.world.hash_at(k)?, b.world.hash_at(k)?)));
    let (k, ha, hb) = back.expect("a tick both kept");
    assert_eq!(
        ha, hb,
        "the rivers differ at tick {k} (keeper's newest {h}, {x})"
    );
}

#[test]
fn a_friend_takes_the_keepers_clock_and_river() {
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
    assert_eq!(b.world.river.seed, a.world.river.seed);
    assert!(b.net.stream.is_some(), "joined the keeper's stream");
    same(&a, &b);
}

#[test]
fn taps_from_both_phones_leave_both_rivers_the_same() {
    let mut relay = Relay::new(0.35);
    let (mut a, mut b) = (phone(5, 0.0), phone(99, -50.0));
    meet(&mut relay, &mut a, &mut b);
    run(&mut relay, &mut [&mut a, &mut b], 1.0, 5.0);
    for k in 0..6 {
        let t = 5.0 + k as f64 * 0.4;
        let pa = a.world.river.trees[0].crown;
        a.net.tap(&mut a.line, &mut a.world, pa, t + a.skew);
        let pb = b.world.river.trees[2].crown;
        b.net.tap(&mut b.line, &mut b.world, pb, t + 0.1 + b.skew);
        run(&mut relay, &mut [&mut a, &mut b], t, t + 0.4);
    }
    run(&mut relay, &mut [&mut a, &mut b], 7.4, 9.0);
    assert_eq!(a.heard, 6);
    assert_eq!(b.heard, 6);
    assert_eq!(b.world.guesses().count(), 0, "every guess numbered");
    same(&a, &b);
}

#[test]
fn switches_reach_every_phone() {
    let mut relay = Relay::new(0.1);
    let (mut a, mut b) = (phone(5, 0.0), phone(6, 3.0));
    meet(&mut relay, &mut a, &mut b);
    run(&mut relay, &mut [&mut a, &mut b], 1.0, 3.0);
    b.net
        .switch(&mut b.line, &mut b.world, 1, false, 3.0 + b.skew);
    run(&mut relay, &mut [&mut a, &mut b], 3.0, 5.0);
    assert_eq!(a.world.river.on, [true, false]);
    assert_eq!(b.world.river.on, [true, false]);
    same(&a, &b);
}

#[test]
fn the_keeper_leaving_leaves_the_river_going() {
    let mut relay = Relay::new(0.1);
    let (mut a, mut b) = (phone(5, 0.0), phone(99, 7.0));
    meet(&mut relay, &mut a, &mut b);
    run(&mut relay, &mut [&mut a, &mut b], 1.0, 4.0);
    let seed = b.world.river.seed;
    relay.drop_phone(0, 4.0);
    a.line.ask(Ask::Leave, Some(&game()));
    run(&mut relay, &mut [&mut a, &mut b], 4.0, 8.0);
    assert!(b.line.keeper());
    assert_eq!(b.world.river.seed, seed, "no reset");
    assert!(b.net.friends.iter().all(|f| f.gone.is_some()) || b.net.friends.is_empty());
    // and its own taps are its own again at once
    let p = b.world.river.trees[1].crown;
    b.net.tap(&mut b.line, &mut b.world, p, 8.0 + b.skew);
    assert_eq!(b.world.guesses().count(), 0);
}

#[test]
fn a_third_friend_joins_the_same_river() {
    let mut relay = Relay::new(0.12);
    let (mut a, mut b, mut c) = (phone(5, 0.0), phone(6, 2.0), phone(7, -9.0));
    meet(&mut relay, &mut a, &mut b);
    let code = a.line.code().unwrap_or("").to_string();
    c.line.ask(Ask::Join(code), Some(&game()));
    run(&mut relay, &mut [&mut a, &mut b, &mut c], 1.0, 4.0);
    let p = c.world.river.trees[1].crown;
    c.net.tap(&mut c.line, &mut c.world, p, 4.0 + c.skew);
    run(&mut relay, &mut [&mut a, &mut b, &mut c], 4.0, 7.0);
    same(&a, &b);
    same(&a, &c);
    assert!(b.heard >= 1, "b saw c's firefly");
}

#[test]
fn junk_from_a_friend_does_nothing_bad() {
    let mut relay = Relay::new(0.05);
    let (mut a, mut b) = (phone(5, 0.0), phone(6, 3.0));
    meet(&mut relay, &mut a, &mut b);
    let junk = [
        r#"{"k":"t","x":1000000,"y":-5,"at":1e300,"id":1}"#,
        r#"{"k":"t","x":5,"y":4,"at":-1e20,"id":2}"#,
        r#"{"k":"o","e":1,"n":0,"i":[[18446744073709551615,9,0,1,1,1,1]]}"#,
        r#"{"k":"o","e":1,"n":4294967295,"i":[[10,1,7,1,1,1,1],[10,1,1,5,9,0,0]]}"#,
        r#"{"k":"w","s":1,"e":1,"n":4000000000,"h":1,"x":1,"ec":[[1,1e300,-1]]}"#,
        r#"{"k":"p","e":1,"id":1,"tk":1,"n":0,"i":0,"of":1,"d":"AAAA"}"#,
        r#"{"k":"p","e":1,"id":1,"tk":1,"n":0,"i":200,"of":255,"d":"$$"}"#,
        r#"{"k":"v","i":9,"on":true,"id":3}"#,
        r#"{"k":"r"}"#,
        r#"{"k":"c","s":"x"}"#,
        "not json",
        "",
    ];
    for j in junk {
        b.line.send(j);
        a.line.send(j);
    }
    run(&mut relay, &mut [&mut a, &mut b], 1.0, 3.0);
    for s in [&a, &b] {
        assert!(s.world.river.flies.iter().all(|f| f.phase.is_finite()));
        assert!(s.world.river.age.is_finite() && s.world.river.age < 1000.0);
        assert!(s.net.friends.len() <= MOST_FRIENDS);
    }
    run(&mut relay, &mut [&mut a, &mut b], 3.0, 6.0);
    same(&a, &b);
}

#[test]
fn a_keepers_snap_at_the_end_of_time_is_dropped() {
    let mut relay = Relay::new(0.05);
    let (mut a, mut b) = (phone(5, 0.0), phone(6, 3.0));
    meet(&mut relay, &mut a, &mut b);
    run(&mut relay, &mut [&mut a, &mut b], 1.0, 3.0);
    let text = crate::snap::b64(&a.world.round_now().bytes());
    let pieces: Vec<&[u8]> = text.as_bytes().chunks(crate::snap::PIECE).collect();
    for (k, tk) in [u64::MAX - 5, 1 << 40, a.world.tick + 1_000_000]
        .into_iter()
        .enumerate()
    {
        for (i, d) in pieces.iter().enumerate() {
            let d = std::str::from_utf8(d).unwrap();
            let of = pieces.len();
            a.line.send(&format!(
                r#"{{"k":"p","e":{},"id":77,"tk":{tk},"n":0,"i":{i},"of":{of},"d":"{d}"}}"#,
                a.net.nonce
            ));
        }
        let at = 3.0 + k as f64;
        run(&mut relay, &mut [&mut a, &mut b], at, at + 1.0);
        assert!(b.world.tick < 1 << 40, "took tick {}", b.world.tick);
    }
    assert!(near(a.world.tick, a.world.tick + 100));
    assert!(!near(u64::MAX, u64::MAX - 5));
    run(&mut relay, &mut [&mut a, &mut b], 6.0, 9.0);
    same(&a, &b);
}
