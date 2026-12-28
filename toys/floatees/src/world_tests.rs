//! The shared sea proved without a phone: an in-process hub (a mailbox a seat) with a keeper and forty
//! strangers, joining and leaving at random, the keeper leaving too, junk and replayed messages thrown in.

use super::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Default)]
struct Hub {
    here: Vec<u32>,
    boxes: HashMap<u32, Vec<(u32, String)>>,
    /// every message sent: (seat, time, bytes, kind)
    log: Vec<(u32, f64, usize, char)>,
    now: f64,
}

struct Seat {
    hub: Rc<RefCell<Hub>>,
    me: u32,
}

impl Net for Seat {
    fn me(&self) -> u32 {
        self.me
    }
    fn here(&self) -> Vec<u32> {
        self.hub.borrow().here.clone()
    }
    fn keeper(&self) -> bool {
        self.hub.borrow().here.iter().min() == Some(&self.me)
    }
    fn send(&mut self, text: String) {
        let mut h = self.hub.borrow_mut();
        let kind = text
            .split("\"k\":\"")
            .nth(1)
            .and_then(|s| s.chars().next())
            .unwrap_or('?');
        let now = h.now;
        h.log.push((self.me, now, text.len(), kind));
        let others: Vec<u32> = h.here.iter().copied().filter(|&s| s != self.me).collect();
        for s in others {
            let b = h.boxes.entry(s).or_default();
            if b.len() < 4096 {
                b.push((self.me, text.clone()));
            }
        }
    }
    fn take(&mut self) -> Vec<(u32, String)> {
        std::mem::take(self.hub.borrow_mut().boxes.entry(self.me).or_default())
    }
}

struct Player {
    net: Seat,
    world: World,
    spill: drift::Spill,
    day: f64,
}

fn rng(s: &mut u32) -> f32 {
    *s = drift::hash(*s, 0xBEEF);
    (*s >> 8) as f32 / (1u32 << 24) as f32
}

const JUNK: [&str; 9] = [
    "",
    "{",
    "{\"k\":\"w\",\"t\":1e999,\"c\":0,\"p\":[]}",
    "{\"k\":\"d\",\"x\":\"NaN\",\"y\":0}",
    "{\"k\":\"d\",\"x\":500,\"y\":0}",
    "{\"k\":\"zz\"}",
    "{\"k\":\"w\",\"t\":5,\"c\":0,\"p\":[[1,99999,0,1]]}",
    "{\"k\":\"w\",\"t\":5,\"c\":0,\"p\":[[-4,0,0,1]]}",
    "[1,2,3]",
];

#[test]
fn decode_rejects_junk_and_keeps_what_it_should() {
    for j in JUNK {
        assert_eq!(decode(j), None, "{j}");
    }
    let long = format!("{{\"k\":\"h\",\"pad\":\"{}\"}}", "x".repeat(2000));
    assert_eq!(decode(&long), None);
    let w = Msg::World {
        t: 12.5,
        c: 3,
        p: vec![[7, -3562, 894, 7]],
    };
    assert_eq!(decode(&encode(&w)), Some(w));
    assert_eq!(decode("{\"k\":\"h\"}"), Some(Msg::Hi));
}

#[test]
fn a_pacer_keeps_the_budget() {
    let mut p = Pacer::new(0.3, 2.0, 0.5);
    let mut sent = Vec::new();
    for i in 0..60_000 {
        let t = i as f64 * 0.01;
        if p.take(t) {
            sent.push(t);
        }
    }
    let avg = sent.len() as f64 / 600.0;
    assert!(avg <= 0.31, "{avg}");
    for w in sent.windows(3) {
        assert!(w[2] - w[0] >= 1.0, "three within a second");
    }
}

#[test]
fn forty_strangers_share_one_sea() {
    let sea = Sea::flat(0.15);
    let hub = Rc::new(RefCell::new(Hub::default()));
    let mut players: Vec<Player> = Vec::new();
    let mut next_seat = 1u32;
    let mut seed = 7u32;
    let join = |players: &mut Vec<Player>, seat: u32, hub: &Rc<RefCell<Hub>>| {
        hub.borrow_mut().here.push(seat);
        players.push(Player {
            net: Seat {
                hub: hub.clone(),
                me: seat,
            },
            world: World::new(),
            spill: drift::Spill::new(),
            day: 0.0,
        });
    };
    for _ in 0..41 {
        join(&mut players, next_seat, &hub);
        next_seat += 1;
    }
    let dt = 1.0 / 30.0;
    let mut replay: Vec<(u32, String)> = Vec::new();
    let steps = 30 * 400;
    for step in 0..steps {
        let now = step as f64 * dt;
        hub.borrow_mut().now = now;
        // random joins and leaves; at 150 s the keeper itself leaves
        if step % 90 == 45 {
            if rng(&mut seed) < 0.5 && players.len() > 2 {
                let i = 1
                    + (rng(&mut seed) * (players.len() - 1) as f32) as usize % (players.len() - 1);
                let s = players.remove(i).net.me;
                hub.borrow_mut().here.retain(|&h| h != s);
            } else if players.len() < 60 {
                join(&mut players, next_seat, &hub);
                next_seat += 1;
            }
        }
        if step == 30 * 150 {
            let s = players.remove(0).net.me;
            hub.borrow_mut().here.retain(|&h| h != s);
        }
        // junk and replays, from strangers in the room
        if step % 37 == 0 {
            let from = players[players.len() / 2].net.me;
            let j = JUNK[step % JUNK.len()].to_string();
            let mut h = hub.borrow_mut();
            let all: Vec<u32> = h.here.clone();
            for s in all {
                h.boxes.entry(s).or_default().push((from, j.clone()));
            }
            if let Some(r) = replay.pop() {
                for s in h.here.clone() {
                    h.boxes.entry(s).or_default().push(r.clone());
                }
            }
        }
        for (i, p) in players.iter_mut().enumerate() {
            // people tap now and then: a few tap far too fast
            let eager = i % 10 == 3;
            if (eager && step % 3 == 0) || rng(&mut seed) < 0.002 {
                let (lon, lat) = (
                    -170.0 + 40.0 * rng(&mut seed),
                    -40.0 + 80.0 * rng(&mut seed),
                );
                p.world.drop_mine(&p.net, lon, lat, now);
            }
            let days = (dt * 7.6) as f32;
            p.day += days as f64;
            let spill = &p.spill;
            let mut among = |_s: u32| (-150.0, 10.0);
            let _ = spill;
            p.world.tick(
                &mut p.net,
                &sea,
                now,
                days,
                1.0,
                (0, p.day % drift::CYCLE),
                &mut among,
            );
            assert!(p.world.toys.len() <= MOST + 1);
            assert!(p.world.events.len() <= 64);
            p.world.events.clear();
        }
        if step % 50 == 0 {
            if let Some(m) = hub.borrow().log.last() {
                let _ = m;
            }
            let h = hub.borrow();
            if let Some(b) = h.boxes.values().next() {
                if let Some(m) = b.first() {
                    replay.push(m.clone());
                }
            }
        }
    }
    // rates: a person at most two a second in any window and 0.3 a second on average; a keeper's snapshots
    // at most two a second, each within its bytes
    let h = hub.borrow();
    let mut by: HashMap<u32, Vec<(f64, usize, char)>> = HashMap::new();
    for &(s, t, n, k) in &h.log {
        by.entry(s).or_default().push((t, n, k));
    }
    for (s, msgs) in &by {
        let own: Vec<f64> = msgs.iter().filter(|m| m.2 != 'w').map(|m| m.0).collect();
        for w in own.windows(3) {
            assert!(w[2] - w[0] >= 1.0, "seat {s} sent three within a second");
        }
        if own.len() > 4 {
            let span = (own[own.len() - 1] - own[0]).max(1.0);
            assert!(
                (own.len() - 1) as f64 / span <= 0.32,
                "seat {s}: {} in {span:.0} s",
                own.len()
            );
        }
        let snaps: Vec<&(f64, usize, char)> = msgs.iter().filter(|m| m.2 == 'w').collect();
        for w in snaps.windows(5) {
            assert!(w[4].0 - w[0].0 >= 1.9, "seat {s}: snapshots too fast");
        }
        assert!(
            snaps.iter().all(|m| m.1 <= SNAP_BYTES),
            "seat {s}: a snapshot too big"
        );
    }
    // everyone sees the same toys where the keeper has them
    let keeper = players.iter().min_by_key(|p| p.net.me).expect("someone");
    let live: Vec<&Floater> = keeper
        .world
        .toys
        .iter()
        .filter(|t| t.gone.is_none())
        .collect();
    assert!(
        live.len() >= players.len().min(MOST + 1) - 1,
        "{} toys, {} people",
        live.len(),
        players.len()
    );
    for p in &players {
        let mut near = 0;
        for k in &live {
            if let Some(o) = p.world.toys.iter().find(|t| t.seat == k.seat) {
                if sea::km((o.lon, o.lat), (k.lon, k.lat)) < 60.0 {
                    near += 1;
                }
            }
        }
        assert!(
            near * 10 >= live.len() * 9,
            "seat {}: {near} of {} agree",
            p.net.me,
            live.len()
        );
    }
}
