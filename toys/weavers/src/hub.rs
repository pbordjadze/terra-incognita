//! An in-process stand-in for the relay: seats in one world, a mailbox each, everything sent delivered to
//! every other seat on the next take. For the world's tests and the crowd's harness only; the toy on a
//! phone is on the kit's line. It counts what each seat sent, to hold everyone to the rates.

use crate::world::Net;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Default)]
pub struct Hub {
    /// seats here, and each one's mail
    pub seats: Vec<(u32, Vec<(u32, String)>)>,
    /// every message sent: (seat, time, bytes, its kind's letter)
    pub log: Vec<(u32, f64, usize, u8)>,
    pub now: f64,
}

pub type Shared = Rc<RefCell<Hub>>;

impl Hub {
    pub fn new() -> Shared {
        Rc::new(RefCell::new(Hub::default()))
    }
    pub fn join(hub: &Shared, seat: u32) -> Endpoint {
        let mut h = hub.borrow_mut();
        if !h.seats.iter().any(|s| s.0 == seat) {
            h.seats.push((seat, Vec::new()));
        }
        Endpoint {
            hub: hub.clone(),
            seat,
        }
    }
    pub fn leave(hub: &Shared, seat: u32) {
        hub.borrow_mut().seats.retain(|s| s.0 != seat);
    }
    /// Something sent by no seat's own World: junk, a replay.
    pub fn inject(hub: &Shared, from: u32, text: &str) {
        for s in hub.borrow_mut().seats.iter_mut() {
            if s.0 != from && s.1.len() < 4096 {
                s.1.push((from, text.to_string()));
            }
        }
    }
}

/// One seat's line.
pub struct Endpoint {
    pub hub: Shared,
    pub seat: u32,
}

impl Net for Endpoint {
    fn me(&self) -> u32 {
        self.seat
    }
    fn here(&self) -> Vec<u32> {
        self.hub.borrow().seats.iter().map(|s| s.0).collect()
    }
    fn keeper(&self) -> bool {
        self.hub.borrow().seats.iter().map(|s| s.0).min() == Some(self.seat)
    }
    fn send(&mut self, text: String) {
        let mut h = self.hub.borrow_mut();
        let now = h.now;
        let kind = text.as_bytes().get(6).copied().unwrap_or(b'?');
        h.log.push((self.seat, now, text.len(), kind));
        let me = self.seat;
        for s in h.seats.iter_mut() {
            // (the relay drops a seat's backlog past a bound; so does this)
            if s.0 != me && s.1.len() < 4096 {
                s.1.push((me, text.clone()));
            }
        }
    }
    fn take(&mut self) -> Vec<(u32, String)> {
        let mut h = self.hub.borrow_mut();
        h.seats
            .iter_mut()
            .find(|s| s.0 == self.seat)
            .map(|s| std::mem::take(&mut s.1))
            .unwrap_or_default()
    }
}
