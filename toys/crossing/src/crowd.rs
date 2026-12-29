//! A world full of strangers, made up, for seeing the crowd without a network: an in-process hub (a
//! mailbox a seat) and `n` simulated strangers, each a phone of its own (its own herd and link) whose finger
//! pushes and lets go at random, more often at the edge, as the monkey plays. The toy, given `Crowd` as its
//! `Net` (`bin/crowd.rs` sets `CROWD`), sits at seat 0 and is the keeper. Never used on a phone.

use crate::herd::{Herd, Rng, State};
use crate::world::{Link, Net};
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex};

/// The mailboxes, and every message sent: (seat, time, kind).
#[derive(Default)]
pub struct Hub {
    pub boxes: BTreeMap<u32, VecDeque<(u32, String)>>,
    pub log: Vec<(u32, f64, char)>,
    pub now: f64,
}

/// One seat's way into the hub.
pub struct Port {
    pub hub: Arc<Mutex<Hub>>,
    pub seat: u32,
}

impl Port {
    pub fn join(hub: &Arc<Mutex<Hub>>, seat: u32) -> Port {
        if let Ok(mut h) = hub.lock() {
            h.boxes.insert(seat, VecDeque::new());
        }
        Port {
            hub: hub.clone(),
            seat,
        }
    }
}

impl Net for Port {
    fn me(&self) -> u32 {
        self.seat
    }
    fn here(&self) -> Vec<u32> {
        self.hub
            .lock()
            .map(|h| h.boxes.keys().copied().collect())
            .unwrap_or_default()
    }
    fn keeper(&self) -> bool {
        self.here().first() == Some(&self.seat)
    }
    fn send(&mut self, text: String) {
        let Ok(mut h) = self.hub.lock() else {
            return;
        };
        let kind = if text.contains("\"w\"") { 'w' } else { 'p' };
        let now = h.now;
        if h.log.len() < 100_000 {
            h.log.push((self.seat, now, kind));
        }
        for (s, b) in h.boxes.iter_mut() {
            if *s != self.seat && b.len() < 512 {
                b.push_back((self.seat, text.clone()));
            }
        }
    }
    fn take(&mut self) -> Vec<(u32, String)> {
        self.hub
            .lock()
            .ok()
            .and_then(|mut h| h.boxes.get_mut(&self.seat).map(|b| b.drain(..).collect()))
            .unwrap_or_default()
    }
}

/// A made-up stranger: a phone with its own herd, its link, and when its finger next goes down or up.
struct Stranger {
    herd: Herd,
    link: Link,
    flip: f64,
}

pub struct Crowd {
    port: Port,
    strangers: Vec<Stranger>,
    rng: Rng,
    at: f64,
}

impl Crowd {
    pub fn new(n: usize) -> Crowd {
        let hub = Arc::new(Mutex::new(Hub::default()));
        let port = Port::join(&hub, 0);
        let strangers = (1..=n as u32)
            .map(|s| Stranger {
                herd: Herd::new(100 + s as u64),
                link: Link::new(Box::new(Port::join(&hub, s))),
                flip: 0.5 + (s % 7) as f64 * 0.4,
            })
            .collect();
        Crowd {
            port,
            strangers,
            rng: Rng::new(77),
            at: 0.0,
        }
    }
}

impl Net for Crowd {
    fn me(&self) -> u32 {
        0
    }
    fn here(&self) -> Vec<u32> {
        self.port.here()
    }
    fn keeper(&self) -> bool {
        self.port.keeper()
    }
    fn send(&mut self, text: String) {
        self.port.send(text);
    }
    fn take(&mut self) -> Vec<(u32, String)> {
        self.port.take()
    }
    fn tick(&mut self, now: f64) {
        let dt = (now - self.at).clamp(0.0, 0.1);
        self.at = now;
        if let Ok(mut h) = self.port.hub.lock() {
            h.now = now;
        }
        for s in &mut self.strangers {
            if now >= s.flip {
                let me = s.herd.me().map(|i| s.herd.b[i]);
                let at_edge = me.is_some_and(|a| a.state == State::Plain);
                let on = !me.is_some_and(|a| a.hold);
                s.herd.hold(on);
                let long = if on && at_edge { 2.5 } else { 1.0 };
                s.flip = now + 0.4 + long * 3.0 * self.rng.f();
            }
            s.herd.run(dt);
            s.herd.events.clear();
            s.link.step(&mut s.herd, now, dt);
        }
    }
}
