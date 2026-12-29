//! The shared nest, proved without pictures: forty strangers and the real toy's state (`Play`) on an
//! in-process hub, joining and leaving, the keeper leaving, junk and replays thrown in.

use super::*;
use crate::hub::{Endpoint, Hub};
use crate::ink::Rng;
use crate::nest;
use crate::play::{self, Play};
use crate::sound::Sound;

#[test]
fn junk_is_dropped_whole() {
    for bad in [
        "",
        "null",
        "{}",
        "{\"k\":\"x\"}",
        "{\"k\":\"w\",\"s\":1,\"c\":[]}",
        "{\"k\":\"w\",\"s\":1,\"c\":[99999]}",
        "{\"k\":\"w\",\"s\":-1,\"c\":[3]}",
        "{\"k\":\"w\",\"s\":1,\"c\":[1,2,3,4,5,6,7,8,9]}",
        "{\"k\":\"w\",\"s\":1.5,\"c\":[3]}",
        "{\"k\":\"n\",\"g\":\"00\",\"a\":[]}",
        "{\"k\":\"w\",\"s\":1,\"c\":[3]",
    ] {
        assert_eq!(decode(bad), None, "{bad}");
    }
    let long = format!("{{\"k\":\"n\",\"g\":\"{}\",\"a\":[]}}", "g".repeat(CELLS));
    assert_eq!(decode(&long), None);
    let big = "x".repeat(MAX_TEXT + 1);
    assert_eq!(decode(&big), None);
    let ok = encode(&Msg::Weave {
        s: 3,
        c: vec![5, 6],
    });
    assert_eq!(
        decode(&ok),
        Some(Msg::Weave {
            s: 3,
            c: vec![5, 6]
        })
    );
    let nest = encode(&Msg::Nest {
        g: "0".repeat(CELLS),
        a: vec![[2, 9]; MAX_ACKS],
    });
    assert!(nest.len() <= 1024, "{}", nest.len());
    assert!(decode(&nest).is_some());
}

#[test]
fn a_pacer_holds_to_its_rate() {
    let mut p = Pacer::weaver();
    let mut n = 0;
    let mut t = 0.0;
    while t < 100.0 {
        if p.take(t) {
            n += 1;
        }
        t += 0.01;
    }
    assert!(n <= 2 + 30, "{n}");
}

struct Seat {
    net: Endpoint,
    world: World,
    next: f64,
}

/// Every seat's messages: never more than 2 in a second, at most 0.3 a second of weaves over the run, nests
/// at most 2 a second and 1024 bytes.
fn rates_hold(log: &[(u32, f64, usize, u8)], seconds: f64) {
    let mut seats: Vec<u32> = log.iter().map(|l| l.0).collect();
    seats.sort_unstable();
    seats.dedup();
    for s in seats {
        for kind in *b"wn" {
            let times: Vec<f64> = log
                .iter()
                .filter(|l| l.0 == s && l.3 == kind)
                .map(|l| l.1)
                .collect();
            for (i, t) in times.iter().enumerate() {
                let in_second = times[i..].iter().take_while(|u| **u < t + 1.0).count();
                assert!(
                    in_second <= 2,
                    "seat {s} sent {in_second} {} in a second",
                    kind as char
                );
            }
            if kind == b'w' {
                assert!(
                    (times.len() as f64) <= 2.0 + 0.3 * seconds,
                    "seat {s}: {} weaves",
                    times.len()
                );
            }
        }
        for l in log.iter().filter(|l| l.0 == s) {
            assert!(l.2 <= 1024, "seat {s} sent {} bytes", l.2);
        }
    }
}

#[test]
fn forty_strangers_build_one_nest() {
    let hub = Hub::new();
    let mut rng = Rng::new(99);
    // the toy itself, on seat 7
    let mut toy = Play::new(Box::new(Hub::join(&hub, 7)), Sound::default());
    let base = nest::base();
    let mut seats: Vec<Seat> = (0..41)
        .filter(|&s| s != 7)
        .map(|s| Seat {
            net: Hub::join(&hub, s),
            world: World::new(),
            next: rng.unit() * 5.0,
        })
        .collect();
    let dt = 1.0 / 30.0;
    let mut t = 0.0;
    let mut next_seat = 100;
    let mut toy_tap = 1.0;
    let mut sheets = 0;
    let run = 180.0;
    while t < run + 20.0 {
        hub.borrow_mut().now = t;
        let weaving = t < run;
        // people come and go; at 60 s the keeper (seat 0) leaves, and at 120 the next
        if weaving && rng.unit() < dt * 0.3 {
            let s = next_seat;
            next_seat += 1;
            seats.push(Seat {
                net: Hub::join(&hub, s),
                world: World::new(),
                next: t + 1.0,
            });
        }
        if weaving && rng.unit() < dt * 0.25 && seats.len() > 5 {
            let i = 2 + (rng.unit() * (seats.len() - 2) as f64) as usize % (seats.len() - 2);
            let s = seats.remove(i);
            Hub::leave(&hub, s.net.seat);
        }
        for gone in [(60.0, 0), (120.0, 1)] {
            if (t - gone.0).abs() < dt / 2.0 {
                seats.retain(|s| s.net.seat != gone.1);
                Hub::leave(&hub, gone.1);
            }
        }
        // junk and replays, on purpose
        if weaving && rng.unit() < dt * 2.0 {
            let junk = [
                "{\"k\":\"w\",\"s\":1,\"c\":[1,2,3]}".to_string(),
                "{\"k\":\"n\",\"g\":\"ffff\",\"a\":[]}".to_string(),
                format!("{{\"k\":\"n\",\"g\":\"{}\",\"a\":[]}}", "f".repeat(CELLS)),
                "not json".to_string(),
                format!("{{\"k\":\"w\",\"s\":{},\"c\":[{}]}}", u32::MAX, CELLS - 1),
            ];
            let j = &junk[(rng.unit() * junk.len() as f64) as usize % junk.len()];
            // from a seat that isn't the keeper (a nest from it is to be ignored)
            Hub::inject(&hub, 39, j);
        }
        for s in seats.iter_mut() {
            s.world.step(&mut s.net, t);
            s.world.events.clear();
            s.world.arrived.clear();
            s.world.left.clear();
            if weaving && t >= s.next {
                s.next = t + 1.0 + 6.0 * rng.unit();
                let home = nest::site(nest::site_of(s.net.seat));
                if let Some(c) = play::pick(&base, &s.world.view(), home, &[]) {
                    s.world.weave(&s.net, c, t);
                }
            }
            assert!(s.world.pending.len() <= MAX_PENDING && s.world.events.len() <= MAX_EVENTS);
            assert!(s.world.seats.len() <= MAX_SEATS);
        }
        if weaving && t >= toy_tap {
            toy_tap = t + 0.7;
            let p = [rng.signed() * 3.0, 3.0 + 2.5 * rng.unit()];
            toy.tap(p);
        }
        toy.update(t, dt);
        if toy.new_sheet {
            // the sheet is drawn again only when the toy opens and each morning, never as straws cross
            sheets += 1;
            let _ = toy.sheet();
        }
        assert!(toy.others.len() <= play::MAX_DRAWN);
        t += dt;
    }
    // all quiet: every seat sees the keeper's nest, and so does the toy
    let keeper = seats.iter().find(|s| s.net.keeper()).expect("a keeper");
    let truth = keeper.world.view();
    assert!(
        truth.iter().map(|&v| v as u32).sum::<u32>() > 200,
        "the nest grew"
    );
    for s in &seats {
        assert_eq!(s.world.view(), truth, "seat {}", s.net.seat);
    }
    assert_eq!(toy.world.view(), truth, "the toy");
    assert!(sheets <= 1 + toy.day.days as usize, "{sheets} sheets");
    rates_hold(&hub.borrow().log, run + 20.0);
}

#[test]
fn alone_the_nest_is_yours_and_nothing_is_sent() {
    let mut toy = Play::new(Box::new(Alone), Sound::default());
    let mut t = 0.0;
    for k in 0..900 {
        if k % 30 == 0 {
            toy.tap([2.4, 3.8]);
        }
        toy.update(t, 1.0 / 30.0);
        t += 1.0 / 30.0;
    }
    let laid: u32 = toy.world.view().iter().map(|&v| v as u32).sum();
    assert!(laid >= 10, "{laid}");
    assert_eq!(toy.world.sent, 0);
}
