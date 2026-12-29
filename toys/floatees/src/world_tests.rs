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
    /// whether this person has dropped their toy yet (until then it isn't in the sea)
    dropped: bool,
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

/// The room: the hub, who is in it, and the messages kept to be played back later.
struct Room {
    hub: Rc<RefCell<Hub>>,
    players: Vec<Player>,
    next_seat: u32,
    seed: u32,
    replay: Vec<(u32, String)>,
}

impl Room {
    fn new(n: usize) -> Room {
        let mut r = Room {
            hub: Rc::new(RefCell::new(Hub::default())),
            players: Vec::new(),
            next_seat: 1,
            seed: 7,
            replay: Vec::new(),
        };
        for _ in 0..n {
            r.join();
        }
        r
    }

    fn join(&mut self) {
        let seat = self.next_seat;
        self.next_seat += 1;
        self.hub.borrow_mut().here.push(seat);
        self.players.push(Player {
            net: Seat {
                hub: self.hub.clone(),
                me: seat,
            },
            world: World::new(),
            spill: drift::Spill::new(),
            day: 0.0,
            dropped: false,
        });
    }

    fn leave(&mut self, i: usize) {
        let s = self.players.remove(i).net.me;
        self.hub.borrow_mut().here.retain(|&h| h != s);
    }

    /// Random joins and leaves; at 150 s the keeper itself leaves.
    fn churn(&mut self, step: usize) {
        if step % 90 == 45 {
            let n = self.players.len();
            if rng(&mut self.seed) < 0.5 && n > 2 {
                let i = 1 + (rng(&mut self.seed) * (n - 1) as f32) as usize % (n - 1);
                self.leave(i);
            } else if n < 60 {
                self.join();
            }
        }
        if step == 30 * 150 {
            self.leave(0);
        }
    }

    /// Junk and replays, from strangers in the room.
    fn junk(&mut self, step: usize) {
        if step.is_multiple_of(37) {
            let from = self.players[self.players.len() / 2].net.me;
            let j = JUNK[step % JUNK.len()].to_string();
            let mut h = self.hub.borrow_mut();
            let replay = self.replay.pop();
            for s in h.here.clone() {
                let b = h.boxes.entry(s).or_default();
                b.push((from, j.clone()));
                if let Some(r) = &replay {
                    b.push(r.clone());
                }
            }
        }
        if step.is_multiple_of(50) {
            let h = self.hub.borrow();
            if let Some(m) = h.boxes.values().next().and_then(|b| b.first()) {
                self.replay.push(m.clone());
            }
        }
    }

    /// Everyone's frame: people tap now and then, a few far too fast.
    fn play(&mut self, sea: &Sea, step: usize, now: f64, dt: f64) {
        for (i, p) in self.players.iter_mut().enumerate() {
            let eager = i % 10 == 3;
            if (eager && step.is_multiple_of(3)) || rng(&mut self.seed) < 0.002 {
                let lon = -170.0 + 40.0 * rng(&mut self.seed);
                let lat = -40.0 + 80.0 * rng(&mut self.seed);
                p.world.drop_mine(&p.net, lon, lat, now);
                p.dropped = true;
            }
            let days = (dt * 7.6) as f32;
            p.day += days as f64;
            let sync = (p.spill.cycle, p.day % drift::CYCLE);
            p.world.tick(&mut p.net, sea, now, days, 1.0, sync);
            assert!(p.world.toys.len() <= MOST + 1);
            assert!(p.world.events.len() <= 64);
            p.world.events.clear();
        }
    }
}

/// A person at most two a second in any window and 0.3 a second on average; a keeper's snapshots at most
/// two a second, each within its bytes.
fn check_rates(h: &Hub) {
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
}

/// Everyone sees the same toys where the keeper has them.
fn check_agreement(players: &[Player]) {
    let keeper = players.iter().min_by_key(|p| p.net.me).expect("someone");
    let live: Vec<&Floater> = keeper
        .world
        .toys
        .iter()
        .filter(|t| t.gone.is_none())
        .collect();
    let dropped = players.iter().filter(|p| p.dropped).count();
    assert!(
        live.len() + 1 >= dropped.min(MOST + 1) && live.len() <= dropped,
        "{} toys, {dropped} people who dropped one",
        live.len(),
    );
    for p in players.iter().filter(|p| !p.dropped) {
        assert!(
            live.iter().all(|t| t.seat != p.net.me),
            "seat {}: a toy it never dropped",
            p.net.me
        );
    }
    for p in players {
        let near = live
            .iter()
            .filter(|k| {
                p.world
                    .toys
                    .iter()
                    .find(|t| t.seat == k.seat)
                    .is_some_and(|o| sea::km((o.lon, o.lat), (k.lon, k.lat)) < 60.0)
            })
            .count();
        assert!(
            near * 10 >= live.len() * 9,
            "seat {}: {near} of {} agree",
            p.net.me,
            live.len()
        );
    }
}

#[test]
fn forty_strangers_share_one_sea() {
    let sea = Sea::flat(0.15);
    let mut room = Room::new(41);
    let dt = 1.0 / 30.0;
    for step in 0..30 * 400 {
        let now = step as f64 * dt;
        room.hub.borrow_mut().now = now;
        room.churn(step);
        room.junk(step);
        room.play(&sea, step, now, dt);
    }
    check_rates(&room.hub.borrow());
    check_agreement(&room.players);
}
