//! The shared world, proved without a network: an in-process hub (a mailbox a seat) with a keeper and forty
//! strangers, each stepping its own herd and link as a phone would, pushing at random; people come and go,
//! the keeper leaves and the next lowest takes over, and a stranger sends junk and replays.

use super::*;
use crate::herd::Rng;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Hub {
    boxes: BTreeMap<u32, VecDeque<(u32, String)>>,
    /// every message sent: (seat, time, its kind)
    log: Vec<(u32, f64, char)>,
    now: f64,
}

struct Port {
    hub: Arc<Mutex<Hub>>,
    seat: u32,
}

impl Net for Port {
    fn me(&self) -> u32 {
        self.seat
    }
    fn here(&self) -> Vec<u32> {
        self.hub.lock().unwrap().boxes.keys().copied().collect()
    }
    fn keeper(&self) -> bool {
        self.here().first() == Some(&self.seat)
    }
    fn send(&mut self, text: String) {
        let mut h = self.hub.lock().unwrap();
        let kind = if text.contains("\"w\"") { 'w' } else { 'p' };
        let now = h.now;
        h.log.push((self.seat, now, kind));
        for (s, b) in h.boxes.iter_mut() {
            if *s != self.seat {
                b.push_back((self.seat, text.clone()));
            }
        }
    }
    fn take(&mut self) -> Vec<(u32, String)> {
        let mut h = self.hub.lock().unwrap();
        h.boxes
            .get_mut(&self.seat)
            .map(|b| b.drain(..).collect())
            .unwrap_or_default()
    }
}

struct Phone {
    seat: u32,
    herd: Herd,
    link: Link,
    /// when the finger next goes down or up
    flip: f64,
}

fn join(hub: &Arc<Mutex<Hub>>, seat: u32, now: f64) -> Phone {
    hub.lock().unwrap().boxes.insert(seat, VecDeque::new());
    let net = Port {
        hub: hub.clone(),
        seat,
    };
    Phone {
        seat,
        herd: Herd::new(seat as u64 + 11),
        link: Link::new(Box::new(net)),
        flip: now + 1.0,
    }
}

fn leave(hub: &Arc<Mutex<Hub>>, phones: &mut Vec<Phone>, seat: u32) {
    hub.lock().unwrap().boxes.remove(&seat);
    phones.retain(|p| p.seat != seat);
}

const JUNK: [&str; 12] = [
    "",
    "{",
    "null",
    "{\"k\":\"p\",\"q\":1,\"x\":1e999,\"z\":0,\"s\":0,\"h\":0}",
    "{\"k\":\"p\",\"q\":2,\"x\":0,\"z\":0,\"s\":9,\"h\":0}",
    "{\"k\":\"p\",\"q\":3,\"x\":0,\"z\":0,\"s\":0,\"h\":7}",
    "{\"k\":\"p\",\"q\":4,\"x\":0,\"z\":-5,\"s\":0,\"h\":0}",
    "{\"k\":\"x\",\"q\":5}",
    "{\"k\":\"w\",\"q\":6,\"c\":1,\"n\":1,\"e\":9999}",
    "{\"k\":\"p\",\"q\":7,\"x\":0,\"z\":450,\"s\":0,\"h\":1,\"name\":\"hi\"}",
    "[1,2,3]",
    "{\"k\":\"p\",\"q\":\"8\",\"x\":0,\"z\":450,\"s\":0,\"h\":1}",
];

#[test]
fn forty_strangers_share_one_crossing() {
    let hub = Arc::new(Mutex::new(Hub::default()));
    let mut rng = Rng::new(42);
    let mut phones: Vec<Phone> = (0..41).map(|s| join(&hub, s, 0.0)).collect();
    let mut next_seat = 41;
    let dt = 0.1;
    let (mut agree, mut asked) = (0usize, 0usize);
    let mut steps = 0;
    while steps < 2400 {
        let now = steps as f64 * dt;
        hub.lock().unwrap().now = now;
        // people come and go; at 120 s the keeper leaves
        if rng.f() < dt * 0.15 {
            let k = 1 + (rng.next() % (phones.len() as u64 - 1)) as usize;
            let seat = phones[k].seat;
            leave(&hub, &mut phones, seat);
        }
        if rng.f() < dt * 0.15 && phones.len() < 45 {
            phones.push(join(&hub, next_seat, now));
            next_seat += 1;
        }
        if steps == 1200 {
            let keeper = phones[0].seat;
            leave(&hub, &mut phones, keeper);
        }
        // a stranger who sends junk and replays
        if steps % 7 == 0 {
            let mut h = hub.lock().unwrap();
            let junk = JUNK[steps / 7 % JUNK.len()].to_string();
            let seat = *h.boxes.keys().nth(2).unwrap();
            for (s, b) in h.boxes.iter_mut() {
                if *s != seat {
                    b.push_back((seat, junk.clone()));
                    b.push_back((seat, "{\"k\":\"p\",\"q\":1,\"x\":0,\"z\":450,\"s\":0,\"h\":1}".into()));
                }
            }
        }
        for p in phones.iter_mut() {
            if now >= p.flip {
                let on = !p.herd.me().map(|i| p.herd.b[i].hold).unwrap_or(false);
                p.herd.hold(on);
                p.flip = now + 0.5 + 4.0 * rng.f();
            }
            p.herd.run(dt);
            p.herd.events.clear();
            p.link.step(&mut p.herd, now, dt);
            assert!(p.link.others() <= MOST_PEERS);
            for a in &p.herd.b {
                assert!(a.x.is_finite() && a.z.is_finite());
            }
        }
        // after a settling second, every phone's herd crossing when the keeper's is (a few seconds' grace
        // each way: a phone's own herd may still be finishing a crossing the keeper's has ended)
        if steps % 10 == 0 && now > 10.0 {
            let k = phones[0].herd.crossing;
            for p in &phones[1..] {
                asked += 1;
                if p.herd.crossing == k || p.herd.since < 6.0 {
                    agree += 1;
                }
            }
        }
        steps += 1;
    }
    let share = agree as f64 / asked as f64;
    eprintln!("{:.1}% of looks agreed", share * 100.0);
    assert!(share > 0.85, "only {:.0}% of looks agreed", share * 100.0);
    rates(&hub.lock().unwrap().log, 240.0);
}

/// Every seat's parts: no more than two in any one second, and 0.3 a second on average; the keeper's world
/// no more than two a second.
fn rates(log: &[(u32, f64, char)], secs: f64) {
    let mut by: BTreeMap<(u32, char), Vec<f64>> = BTreeMap::new();
    for &(s, t, k) in log {
        by.entry((s, k)).or_default().push(t);
    }
    for ((seat, kind), ts) in &by {
        for w in ts.windows(3) {
            assert!(w[2] - w[0] >= 1.0 - 1e-9, "seat {seat} sent three {kind} in {:.2} s", w[2] - w[0]);
        }
        if *kind == 'p' {
            let span = (ts.last().unwrap() - ts.first().unwrap()).max(secs.min(30.0));
            // past the first burst of two
            let avg = (ts.len() as f64 - 2.0).max(0.0) / span;
            assert!(avg <= 0.31, "seat {seat}: {avg:.2} parts a second");
        }
    }
}

#[test]
fn junk_never_reads() {
    for j in JUNK {
        if let Some(m) = decode(j) {
            // the only one that reads is the well-formed replay-shaped part
            assert!(matches!(m, Msg::Part { .. }), "{j} read as {m:?}");
        }
    }
    assert!(decode(&"x".repeat(5000)).is_none());
    let m = Msg::Part {
        q: 3,
        x: -34,
        z: 452,
        s: 2,
        h: 1,
    };
    assert_eq!(decode(&encode(&m)), Some(m));
    assert!(encode(&m).len() < 64);
    let w = Msg::World {
        q: 9,
        c: 1,
        n: 400,
        e: 120,
    };
    assert_eq!(decode(&encode(&w)), Some(w));
}

#[test]
fn the_pacer_holds_to_its_rate() {
    let mut p = Pacer::new(2.0, 0.3);
    let mut sent = 0;
    for k in 0..6000 {
        if p.ready(k as f64 * 0.01) {
            sent += 1;
        }
    }
    // a burst of two, then 0.3 a second for 60 s
    assert!((19..=21).contains(&sent), "{sent}");
}

#[test]
fn a_stranger_who_leaves_gives_their_animal_back() {
    let hub = Arc::new(Mutex::new(Hub::default()));
    let mut a = join(&hub, 1, 0.0);
    let mut b = join(&hub, 2, 0.0);
    for k in 0..30 {
        let now = k as f64 * 0.1;
        a.herd.run(0.1);
        b.herd.run(0.1);
        a.link.step(&mut a.herd, now, 0.1);
        b.link.step(&mut b.herd, now, 0.1);
    }
    let theirs = |h: &Herd| h.b.iter().filter(|x| x.who == Who::Seat(2)).count();
    assert_eq!(theirs(&a.herd), 1);
    hub.lock().unwrap().boxes.remove(&2);
    a.link.step(&mut a.herd, 3.1, 0.1);
    assert_eq!(theirs(&a.herd), 0);
    assert_eq!(a.link.others(), 0);
}
