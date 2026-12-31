//! The shared world proved without a phone: an in-process relay (a mailbox a seat) with a keeper and forty
//! strangers who join, leave, move their birds, call, send junk and replay old messages.

use super::*;
use std::cell::RefCell;
// (ordered maps: the test draws the same dice in the same order every run)
use std::collections::BTreeMap;
use std::rc::Rc;

#[derive(Default)]
struct Hub {
    here: Vec<u32>,
    boxes: BTreeMap<u32, Vec<(u32, String)>>,
    sent: BTreeMap<u32, Vec<(f64, String)>>,
    t: f64,
}

struct Seat(u32, Rc<RefCell<Hub>>);

impl Net for Seat {
    fn me(&self) -> u32 {
        self.0
    }
    fn here(&self) -> Vec<u32> {
        self.1.borrow().here.clone()
    }
    fn keeper(&self) -> bool {
        self.1.borrow().here.iter().min() == Some(&self.0)
    }
    fn send(&mut self, text: String) {
        let mut h = self.1.borrow_mut();
        let t = h.t;
        h.sent.entry(self.0).or_default().push((t, text.clone()));
        let others: Vec<u32> = h.here.iter().copied().filter(|s| *s != self.0).collect();
        for s in others {
            h.boxes.entry(s).or_default().push((self.0, text.clone()));
        }
    }
    fn take(&mut self) -> Vec<(u32, String)> {
        std::mem::take(self.1.borrow_mut().boxes.entry(self.0).or_default())
    }
}

/// A seeded stream of numbers.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

struct Person {
    world: World,
    clock: Clock,
    got: Option<(f64, f64)>,
}

const JUNK: &[&str] = &[
    "",
    "{",
    "null",
    "{\"k\":\"b\",\"x\":1e400,\"y\":0,\"s\":0,\"q\":1}",
    "{\"k\":\"b\",\"x\":99999,\"y\":0,\"s\":0,\"q\":1}",
    "{\"k\":\"b\",\"x\":-2147483648,\"y\":0,\"s\":0,\"q\":1}",
    "{\"k\":\"b\",\"x\":0,\"y\":-2147483648,\"s\":0,\"q\":1}",
    "{\"k\":\"b\",\"x\":0,\"y\":0,\"s\":200,\"q\":1}",
    "{\"k\":\"b\",\"x\":0,\"y\":0,\"q\":1}",
    "{\"k\":\"b\",\"x\":0,\"y\":0,\"s\":0}",
    "{\"k\":\"z\"}",
    "{\"k\":\"w\",\"u\":-9999999999999999,\"r\":1,\"q\":1}",
    "{\"k\":\"w\",\"u\":1,\"r\":7,\"q\":1}",
    "{\"k\":\"c\",\"n\":-1,\"q\":1}",
    "{\"k\":\"c\",\"n\":1,\"q\":-1}",
    "{\"k\":\"b\",\"x\":0,\"y\":0,\"s\":0,\"q\":1,\"name\":\"hello\"}",
    "[1,2,3]",
];

fn join(hub: &Rc<RefCell<Hub>>, people: &mut BTreeMap<u32, Person>, seat: u32, days: f64) {
    hub.borrow_mut().here.push(seat);
    people.insert(
        seat,
        Person {
            world: World::new(Box::new(Seat(seat, hub.clone()))),
            clock: Clock {
                days: days + seat as f64 * 0.01,
                hurried: true,
            },
            got: None,
        },
    );
}

fn leave(hub: &Rc<RefCell<Hub>>, people: &mut BTreeMap<u32, Person>, seat: u32) {
    let mut h = hub.borrow_mut();
    h.here.retain(|s| *s != seat);
    h.boxes.remove(&seat);
    people.remove(&seat);
}

fn junk(hub: &Rc<RefCell<Hub>>, d: &mut Dice, seat: u32) {
    let mut h = hub.borrow_mut();
    let replay = h.sent.values().flatten().map(|(_, s)| s.clone()).nth(5);
    let text = if d.next() < 0.5 {
        JUNK[(d.next() * JUNK.len() as f64) as usize % JUNK.len()].to_string()
    } else if d.next() < 0.5 {
        "x".repeat(100_000)
    } else {
        replay.unwrap_or_default()
    };
    // a stranger who isn't a person here, or one who is, sends it to all
    let others: Vec<u32> = h.here.clone();
    for s in others {
        h.boxes.entry(s).or_default().push((seat, text.clone()));
    }
}

fn act(p: &mut Person, d: &mut Dice) {
    if d.next() < 0.02 {
        let lon = d.next() * 360.0 - 180.0;
        let lat = d.next() * 140.0 - 60.0;
        p.world.place(lon, lat, (d.next() * KINDS as f64) as u8);
        p.got = Some((lon, lat));
    }
    if d.next() < 0.01 {
        p.world.call((d.next() * 1e9) as u32);
    }
}

fn step_all(people: &mut BTreeMap<u32, Person>, d: &mut Dice, t: f64, dt: f64, acting: bool) {
    let mut seats: Vec<u32> = people.keys().copied().collect();
    seats.sort();
    for s in seats {
        let p = people.get_mut(&s).unwrap();
        if acting {
            act(p, d);
        }
        p.clock.advance(dt, 0.0);
        let news = p.world.step(t, p.clock.days, true);
        assert!(news.calls.len() <= CALLS_A_SECOND);
        if let Some((k, h)) = news.clock {
            p.clock.follow(k, h, dt);
        }
        assert!(p.world.peers.len() <= PEERS);
        for q in &p.world.peers {
            assert!(q.lon.abs() <= 180.0 && q.lat.abs() <= 90.0 && q.song < KINDS);
            assert!(q.seat < 9_000, "a seat not in the world kept");
        }
    }
}

fn converged(hub: &Rc<RefCell<Hub>>, people: &BTreeMap<u32, Person>) {
    // converged: every person sees every other's bird where it is, and the same dawn
    let here = hub.borrow().here.clone();
    let keeper = *here.iter().min().unwrap();
    let kd = people[&keeper].clock.days;
    for (s, p) in people {
        assert!((p.clock.days - kd).abs() < 0.002, "seat {s} clock off");
        for (o, q) in people {
            if o == s {
                continue;
            }
            let Some((lon, lat)) = q.got else { continue };
            let seen = p.world.peers.iter().find(|x| x.seat == *o);
            let seen = seen.unwrap_or_else(|| panic!("{s} doesn't see {o}"));
            assert!((seen.lon - lon).abs() < 0.006 && (seen.lat - lat).abs() < 0.006);
        }
        assert!(p.world.peers.iter().all(|x| here.contains(&x.seat)));
    }
}

fn within_budget(hub: &Rc<RefCell<Hub>>, end: f64) {
    // within the budget: bursts of at most 2 a second, 0.3 a second on average, and the keeper's clock 1 a second
    let h = hub.borrow();
    for (seat, sent) in &h.sent {
        let own: Vec<f64> = sent
            .iter()
            .filter(|(_, s)| !s.contains("\"k\":\"w\""))
            .map(|(t, _)| *t)
            .collect();
        for (i, &a) in own.iter().enumerate() {
            let in_a_second = own[i..].iter().take_while(|&&b| b - a < 1.0).count();
            assert!(in_a_second <= 2, "seat {seat}: {in_a_second} in a second");
        }
        let first = own.first().copied().unwrap_or(0.0);
        let span = (end - first).max(10.0);
        assert!(
            own.len() as f64 <= 2.0 + 0.3 * span,
            "seat {seat}: {} in {span} s",
            own.len()
        );
        let clocks: Vec<f64> = sent
            .iter()
            .filter(|(_, s)| s.contains("\"k\":\"w\""))
            .map(|(t, _)| *t)
            .collect();
        for w in clocks.windows(2) {
            assert!(w[1] - w[0] >= 0.999, "seat {seat}: clocks too fast");
        }
        assert!(sent.iter().all(|(_, s)| s.len() <= LONGEST));
    }
}

#[test]
fn forty_strangers_share_one_world() {
    let hub = Rc::new(RefCell::new(Hub::default()));
    let mut people: BTreeMap<u32, Person> = BTreeMap::new();
    let mut d = Dice(0x9E37_79B9_7F4A_7C15);
    let mut next_seat = 0u32;
    let days = 9_857.25;
    for _ in 0..41 {
        join(&hub, &mut people, next_seat, days);
        next_seat += 1;
    }
    let dt = 1.0 / 20.0;
    let busy = 120.0;
    let mut t = 0.0;
    while t < busy + 30.0 {
        hub.borrow_mut().t = t;
        if t < busy {
            if d.next() < 0.02 {
                join(&hub, &mut people, next_seat, days);
                next_seat += 1;
            }
            if d.next() < 0.015 && people.len() > 10 {
                let seats: Vec<u32> = people.keys().copied().collect();
                let s = seats[(d.next() * seats.len() as f64) as usize % seats.len()];
                leave(&hub, &mut people, s);
            }
            // the keeper leaves now and then: the next lowest takes over
            if (t - 40.0).abs() < dt / 2.0 || (t - 80.0).abs() < dt / 2.0 {
                let k = *hub.borrow().here.iter().min().unwrap();
                leave(&hub, &mut people, k);
            }
            if d.next() < 0.1 {
                let from = 9_000 + (d.next() * 5.0) as u32;
                junk(&hub, &mut d, from);
            }
        }
        step_all(&mut people, &mut d, t, dt, t < busy);
        t += dt;
    }
    converged(&hub, &people);
    within_budget(&hub, busy + 30.0);
}

#[test]
fn junk_is_dropped_and_good_messages_kept() {
    for j in JUNK {
        assert_eq!(decode(j), None, "{j}");
    }
    assert_eq!(decode(&"a".repeat(1_000_000)), None);
    let m = Msg::Bird {
        x: -94,
        y: 5110,
        s: 0,
        q: 1,
    };
    assert_eq!(decode(&encode(&m)), Some(m));
    let w = Msg::World {
        u: 851_644_800_000,
        r: 1,
        q: 2,
    };
    assert_eq!(decode(&encode(&w)), Some(w));
}

#[test]
fn a_replay_is_refused_and_a_seat_given_again_counts_afresh() {
    let hub = Rc::new(RefCell::new(Hub::default()));
    let mut people = BTreeMap::new();
    join(&hub, &mut people, 1, 0.0);
    hub.borrow_mut().here.push(7);
    let say = |hub: &Rc<RefCell<Hub>>, m: &Msg| {
        let mut h = hub.borrow_mut();
        h.boxes.entry(1).or_default().push((7, encode(m)));
    };
    let call = |q| Msg::Call { n: 9, q };
    let bird = Msg::Bird {
        x: 100,
        y: 200,
        s: 0,
        q: 5,
    };
    let p = people.get_mut(&1).unwrap();
    say(&hub, &bird);
    p.world.step(1.0, 0.0, true);
    say(&hub, &call(6));
    assert_eq!(p.world.step(2.0, 0.0, true).calls, vec![(7, 9)]);
    // the same call again, and an older one: neither is heard
    say(&hub, &call(6));
    say(&hub, &call(3));
    assert!(p.world.step(3.0, 0.0, true).calls.is_empty());
    // the bird replayed from where it was after it moved: it stays where it went
    let moved = Msg::Bird {
        x: 300,
        y: 200,
        s: 0,
        q: 7,
    };
    say(&hub, &moved);
    say(&hub, &bird);
    p.world.step(4.0, 0.0, true);
    assert_eq!(p.world.peers[0].lon, 3.0);
    // seat 7 leaves and the relay gives it to someone new, who counts from 1
    hub.borrow_mut().here.retain(|s| *s != 7);
    p.world.step(5.0, 0.0, true);
    hub.borrow_mut().here.push(7);
    let anew = Msg::Bird {
        x: 100,
        y: 200,
        s: 0,
        q: 1,
    };
    say(&hub, &anew);
    p.world.step(6.0, 0.0, true);
    say(&hub, &call(2));
    assert_eq!(p.world.step(7.0, 0.0, true).calls, vec![(7, 9)]);
}

#[test]
fn alone_sends_nothing_and_a_leaver_falls_quiet() {
    let hub = Rc::new(RefCell::new(Hub::default()));
    let mut people = BTreeMap::new();
    join(&hub, &mut people, 3, 0.0);
    let p = people.get_mut(&3).unwrap();
    p.world.place(-0.94, 51.1, 0);
    p.world.call(1);
    for i in 0..100 {
        hub.borrow_mut().t = i as f64 * 0.1;
        p.world.step(i as f64 * 0.1, 0.0, true);
    }
    assert!(hub.borrow().sent.is_empty(), "alone, nothing goes out");
    join(&hub, &mut people, 7, 0.0);
    for i in 100..140 {
        let t = i as f64 * 0.1;
        hub.borrow_mut().t = t;
        for s in [3, 7] {
            people.get_mut(&s).unwrap().world.step(t, 0.0, true);
        }
    }
    assert_eq!(
        people[&7].world.others(),
        1,
        "the newcomer hears the bird within seconds"
    );
    leave(&hub, &mut people, 3);
    let w = &mut people.get_mut(&7).unwrap().world;
    w.step(14.0, 0.0, true);
    assert!(w.peers[0].gone.is_some(), "falling quiet, not cut off");
    w.step(14.0 + FADE + 0.1, 0.0, true);
    assert!(w.peers.is_empty());
}

#[test]
fn the_pacer_keeps_its_budget() {
    let mut p = Pacer::new(2.0, 0.3);
    let mut n = 0;
    for i in 0..1000 {
        if p.take(i as f64 * 0.1) {
            n += 1;
        }
    }
    assert!(n <= 2 + 30 + 1, "{n}");
}
