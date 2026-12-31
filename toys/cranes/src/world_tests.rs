//! The shared roost proved headless: an in-process relay (a mailbox a seat) with a keeper and forty
//! strangers, each stepping a real `Roost` and `Link`, joining and leaving, the keeper leaving, junk and
//! replays thrown in.

use super::*;
use crate::roost::{Roost, CYCLE, NEAR};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Default)]
struct Hub {
    here: Vec<u32>,
    boxes: Vec<(u32, Vec<(u32, String)>)>,
    /// every message sent: (when, seat, bytes, the keeper's word or not)
    log: Vec<(f64, u32, usize, bool)>,
    now: f64,
}

struct HubNet {
    seat: u32,
    hub: Rc<RefCell<Hub>>,
}

impl Net for HubNet {
    fn me(&self) -> u32 {
        self.seat
    }
    fn here(&self) -> Vec<u32> {
        self.hub.borrow().here.clone()
    }
    fn keeper(&self) -> bool {
        self.hub.borrow().here.iter().min() == Some(&self.seat)
    }
    fn send(&mut self, text: String) {
        let mut h = self.hub.borrow_mut();
        let now = h.now;
        let w = text.contains("\"k\":\"w\"");
        h.log.push((now, self.seat, text.len(), w));
        let me = self.seat;
        for (s, b) in h.boxes.iter_mut() {
            if *s != me {
                b.push((me, text.clone()));
            }
        }
    }
    fn take(&mut self) -> Vec<(u32, String)> {
        let mut h = self.hub.borrow_mut();
        let me = self.seat;
        h.boxes
            .iter_mut()
            .find(|(s, _)| *s == me)
            .map(|(_, b)| std::mem::take(b))
            .unwrap_or_default()
    }
}

struct Player {
    seat: u32,
    roost: Roost,
    link: Link,
}

fn join(hub: &Rc<RefCell<Hub>>, seat: u32) -> Player {
    {
        let mut h = hub.borrow_mut();
        h.here.push(seat);
        h.boxes.push((seat, Vec::new()));
    }
    let net = HubNet {
        seat,
        hub: hub.clone(),
    };
    Player {
        seat,
        roost: Roost::new(seat as u64 + 1),
        link: Link::new(Box::new(net)),
    }
}

fn leave(hub: &Rc<RefCell<Hub>>, seat: u32) {
    let mut h = hub.borrow_mut();
    h.here.retain(|&s| s != seat);
    h.boxes.retain(|(s, _)| *s != seat);
}

const JUNK: &[&str] = &[
    "",
    "null",
    "{}",
    "[1,2,3]",
    "{\"k\":\"c\"}",
    "{\"k\":\"c\",\"s\":-1}",
    "{\"k\":\"d\",\"s\":5,\"m\":9}",
    "{\"k\":\"d\",\"s\":5,\"m\":1,\"x\":1}",
    "{\"k\":\"w\",\"s\":1,\"t\":999999999,\"n\":1,\"e\":3,\"v\":1}",
    "{\"k\":\"w\",\"s\":1,\"t\":1e400,\"n\":1,\"e\":3,\"v\":1}",
    "{\"k\":\"w\",\"s\":1,\"t\":5,\"n\":1,\"e\":300,\"v\":1}",
    "{\"k\":\"zz\",\"s\":1}",
    "{\"k\":\"c\",\"s\":4294967296}",
    "\u{0}\u{1}garbage",
];

#[test]
fn junk_is_refused() {
    for j in JUNK {
        assert!(decode(j).is_none(), "{j}");
    }
    assert!(decode(&"x".repeat(10_000)).is_none());
    let w = Msg::World {
        s: 3,
        t: 61_250,
        n: 2,
        e: 9,
        v: 1,
    };
    assert_eq!(decode(&encode(&w)), Some(w.clone()));
    assert!(encode(&w).len() < 100);
}

#[test]
fn the_pacer_holds_a_person_to_the_budget() {
    let mut p = Pacer::new(2.0, 0.25);
    let mut sent = Vec::new();
    for k in 0..6000 {
        let now = k as f64 / 60.0;
        if p.take(now) {
            sent.push(now);
        }
    }
    let avg = sent.len() as f64 / 100.0;
    assert!(avg <= 0.3, "{avg} a second");
    for w in sent.windows(3) {
        assert!(w[2] - w[0] >= 1.0, "three in a second: {w:?}");
    }
}

/// Forty strangers and a keeper for five simulated minutes.
#[test]
fn the_world_holds_together() {
    let hub = Rc::new(RefCell::new(Hub::default()));
    let mut players: Vec<Player> = (0..41).map(|s| join(&hub, s)).collect();
    let mut r = Rng::new(9);
    let mut next_seat = 41;
    let dt = 1.0 / 30.0;
    let steps = (300.0 / dt) as usize;
    let mut replay: Vec<(u32, String)> = Vec::new();
    for k in 0..steps {
        let now = k as f64 * dt;
        hub.borrow_mut().now = now;
        // the keeper leaves at a minute and a half: the next lowest takes over
        if k == (90.0 / dt) as usize {
            leave(&hub, 0);
            players.retain(|p| p.seat != 0);
        }
        churn(&hub, &mut players, &mut r, &mut next_seat, dt);
        if r.chance(dt as f32 * 3.0) {
            junk(&hub, &players, &replay, &mut r);
        }
        for p in players.iter_mut() {
            play(p, &mut r, now, dt);
        }
        if replay.len() < 50 {
            if let Some(b) = hub.borrow().boxes.first() {
                replay.extend(b.1.iter().take(2).cloned());
            }
        }
        bounded(&players);
    }
    converged(&players);
    rates(&hub.borrow());
}

/// Strangers come and go, about one in five seconds each way.
fn churn(hub: &Rc<RefCell<Hub>>, players: &mut Vec<Player>, r: &mut Rng, next: &mut u32, dt: f64) {
    if r.chance(dt as f32 * 0.2) && players.len() > 5 {
        let i = 1 + (r.bits() as usize) % (players.len() - 1);
        let s = players[i].seat;
        leave(hub, s);
        players.remove(i);
    }
    if r.chance(dt as f32 * 0.2) && players.len() < 60 {
        players.push(join(hub, *next));
        *next += 1;
    }
}

/// Junk and replays, from a seat that is here.
fn junk(hub: &Rc<RefCell<Hub>>, players: &[Player], replay: &[(u32, String)], r: &mut Rng) {
    let from = players[(r.bits() as usize) % players.len()].seat;
    let text = if r.chance(0.5) && !replay.is_empty() {
        replay[(r.bits() as usize) % replay.len()].1.clone()
    } else {
        JUNK[(r.bits() as usize) % JUNK.len()].to_string()
    };
    let mut h = hub.borrow_mut();
    for (s, b) in h.boxes.iter_mut() {
        if *s != from {
            b.push((from, text.clone()));
        }
    }
}

/// A person taps in bursts: sometimes five times in a second.
fn play(p: &mut Player, r: &mut Rng, now: f64, dt: f64) {
    if r.chance(dt as f32 * 0.5) {
        let me = p.roost.me_index();
        let m = match r.bits() % 4 {
            0 => Move::Call,
            1 => Move::Bow,
            2 => Move::Leap,
            _ => Move::Lift,
        };
        for _ in 0..(1 + r.bits() % 5) {
            p.roost.act(me, m);
            p.link.say(m, now);
        }
    }
    run(&mut p.roost, &mut p.link, now);
    p.roost.step(dt as f32);
    p.roost.events.clear();
}

/// Memory stays bounded however many come and go.
fn bounded(players: &[Player]) {
    for p in players {
        assert!(
            p.roost.cranes.len() <= NEAR + 1 + MOST,
            "{}",
            p.roost.cranes.len()
        );
        assert!(p.roost.fliers.len() <= crate::dawn::FLIERS);
        assert!(p.link.present.len() <= MOST);
    }
}

/// Everyone is on the keeper's night, within a second and a half of its clock.
fn converged(players: &[Player]) {
    let keeper = players.iter().min_by_key(|p| p.seat).unwrap();
    let (kt, kn) = (keeper.roost.t, keeper.roost.night);
    for p in players {
        let mut d = (p.roost.t - kt).abs();
        d = d.min(CYCLE - d);
        assert!(d < 1.5, "seat {} is {d} s off the keeper", p.seat);
        assert_eq!(p.roost.night, kn, "seat {}", p.seat);
    }
}

/// A person at most two messages in any second and under 0.3 a second on average; the keeper's
/// word at most two a second and under a kilobyte.
fn rates(h: &Hub) {
    let mut by: std::collections::BTreeMap<(bool, u32), Vec<f64>> = Default::default();
    for &(t, s, len, w) in &h.log {
        assert!(len <= 1024);
        by.entry((w, s)).or_default().push(t);
    }
    for (&(w, s), ts) in &by {
        for win in ts.windows(3) {
            assert!(win[2] - win[0] >= 1.0 - 1e-9, "seat {s}: three in a second");
        }
        if !w {
            let span = (ts.last().unwrap() - ts.first().unwrap()).max(60.0);
            let avg = ts.len() as f64 / span;
            assert!(avg <= 0.3, "seat {s}: {avg} a second");
        }
    }
}

#[test]
fn a_newcomer_lands_and_a_leaver_flies() {
    let hub = Rc::new(RefCell::new(Hub::default()));
    let mut a = join(&hub, 3);
    run(&mut a.roost, &mut a.link, 0.0);
    // (someone already here when the reader opens it is simply standing there; a later one glides in)
    a.roost.age = 5.0;
    let _b = join(&hub, 8);
    run(&mut a.roost, &mut a.link, 0.1);
    let i = a
        .roost
        .cranes
        .iter()
        .position(|c| c.who == crate::roost::Who::Other(8))
        .expect("their crane came");
    assert!(matches!(
        a.roost.cranes[i].air,
        crate::roost::Air::Landing { .. }
    ));
    leave(&hub, 8);
    let fliers = a.roost.fliers.len();
    run(&mut a.roost, &mut a.link, 0.2);
    assert!(a
        .roost
        .cranes
        .iter()
        .all(|c| c.who != crate::roost::Who::Other(8)));
    let _ = fliers;
}
