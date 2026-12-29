//! The boats: barques waiting in the basin to go up the stairs and in the long pound to come down, one to
//! a chamber. A boat goes on through a gate as soon as its keepers open it (the levels either side equal);
//! two boats going opposite ways in neighbouring chambers pass each other through the one gate.

use crate::flight::{Event, Flight, MUD, PITCH, REGIONS};

/// The most boats a go has.
pub const MAX: usize = 8;
/// A boat's rest in a chamber, and the queues' places (m along the flight from the bottom gate).
pub fn rest(r: usize) -> f64 {
    PITCH * r as f64 - PITCH * 0.5
}
const BASIN_FRONT: f64 = -17.0;
const POUND_FRONT: f64 = 317.0;
const QUEUE_GAP: f64 = 25.0;
/// Where a boat that has left goes, out of sight.
const GONE_UP: f64 = 470.0;
const GONE_DOWN: f64 = -160.0;
/// The water a laden barque needs under it (m).
const DRAUGHT: f64 = 1.6;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum State {
    #[default]
    Resting,
    /// going through `gate` into region `to`
    Moving {
        gate: usize,
        to: usize,
    },
    /// out of the flight, sailing away
    Leaving,
    Done,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Boat {
    pub live: bool,
    /// +1 going up, -1 coming down
    pub dir: i8,
    pub region: usize,
    /// metres along the flight
    pub s: f64,
    pub v: f64,
    pub state: State,
    /// lean in the mud, 0 afloat
    pub tilt: f64,
    /// seen, 0 to 1 (fades in on arrival, out as it goes)
    pub alpha: f64,
    /// a little seed for its drawing and its rocking
    pub look: f64,
}

impl Boat {
    pub fn new(dir: i8, region: usize, look: f64) -> Boat {
        let s = match region {
            0 => BASIN_FRONT,
            r if r == REGIONS - 1 => POUND_FRONT,
            r => rest(r),
        };
        Boat {
            live: true,
            dir,
            region,
            s,
            v: 0.0,
            state: State::Resting,
            tilt: 0.0,
            alpha: 1.0,
            look,
        }
    }

    pub fn resting(&self) -> bool {
        self.live && self.state == State::Resting
    }

    pub fn finished(&self) -> bool {
        !self.live || matches!(self.state, State::Leaving | State::Done)
    }

    /// The gate it goes through next.
    pub fn gate(&self) -> Option<usize> {
        match self.dir {
            1 if self.region < REGIONS - 1 => Some(self.region),
            -1 if self.region > 0 => Some(self.region - 1),
            _ => None,
        }
    }

    fn next(&self) -> usize {
        if self.dir > 0 {
            self.region + 1
        } else {
            self.region.saturating_sub(1)
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Boats {
    pub b: [Boat; MAX],
}

impl Boats {
    pub fn add(&mut self, boat: Boat) {
        if let Some(slot) = self.b.iter_mut().find(|b| !b.live) {
            *slot = boat;
        }
    }

    pub fn live(&self) -> impl Iterator<Item = &Boat> {
        self.b.iter().filter(|b| b.live)
    }

    /// Every boat through, up or down.
    pub fn all_through(&self) -> bool {
        self.live().all(|b| b.finished())
    }

    /// The boat at the head of a queue in the basin (up) or the pound (down), or the one in a chamber.
    fn front(&self, i: usize) -> bool {
        let b = &self.b[i];
        if b.region != 0 && b.region != REGIONS - 1 {
            return true;
        }
        !self.b.iter().enumerate().any(|(j, o)| {
            j != i
                && o.resting()
                && o.region == b.region
                && o.dir == b.dir
                && if b.region == 0 { o.s > b.s } else { o.s < b.s }
        })
    }

    /// Whether boat `i` is waiting at gate `g` and could go: at rest at a queue's head, afloat.
    fn waiting_at(&self, flight: &Flight, i: usize, g: usize) -> bool {
        let b = &self.b[i];
        b.resting() && b.gate() == Some(g) && self.front(i) && afloat(flight, b)
    }

    /// Whether region `r` can take a boat coming through gate `g` (a pound always can; a chamber if
    /// empty, or if its boat is waiting to go out the same way the other comes in).
    fn room(&self, flight: &Flight, r: usize, g: usize, coming: usize) -> bool {
        if r == 0 || r == REGIONS - 1 {
            return true;
        }
        self.b.iter().enumerate().all(|(j, o)| {
            if j == coming || !o.live {
                return true;
            }
            match o.state {
                State::Moving { to, .. } => to != r,
                State::Resting if o.region == r => self.waiting_at(flight, j, g),
                _ => true,
            }
        })
    }

    /// Whether some boat would go through gate `g` if it were open.
    pub fn wants(&self, flight: &Flight, g: usize) -> bool {
        (0..MAX).any(|i| self.ready(flight, i, g))
    }

    fn ready(&self, flight: &Flight, i: usize, g: usize) -> bool {
        self.waiting_at(flight, i, g) && self.room(flight, self.b[i].next(), g, i)
    }

    /// Whether a boat is in gate `g` now (once it's well clear, the keepers may shut it).
    pub fn crossing(&self, g: usize) -> bool {
        let at = PITCH * g as f64;
        self.live().any(|b| match b.state {
            State::Moving { gate, .. } if gate == g => (b.s - at) * (b.dir as f64) < 14.0,
            _ => false,
        })
    }

    pub fn run(&mut self, flight: &mut Flight, dt: f64) {
        for i in 0..MAX {
            if !self.b[i].live {
                continue;
            }
            self.start(flight, i);
            self.travel(flight, i, dt);
            let b = &mut self.b[i];
            let lean = if afloat(flight, b) || b.finished() {
                0.0
            } else {
                0.16 * (0.5 + b.look)
            };
            b.tilt += (lean - b.tilt) * (1.0 - (-dt / 0.8).exp());
            if matches!(b.state, State::Resting | State::Moving { .. }) {
                // a morning's boats come up out of the night wherever they lie
                b.alpha = (b.alpha + dt * 0.8).min(1.0);
            }
        }
        self.queue(dt);
    }

    /// A resting boat whose gate is open goes.
    fn start(&mut self, flight: &mut Flight, i: usize) {
        let Some(g) = self.b[i].gate() else {
            return;
        };
        if flight.gates[g].open < 0.75 || !self.ready(flight, i, g) {
            return;
        }
        let to = self.b[i].next();
        self.b[i].state = State::Moving { gate: g, to };
        if (to == 0 || to == REGIONS - 1) && flight.events.len() < 64 {
            flight.events.push(Event::Away { dir: self.b[i].dir });
        }
    }

    fn travel(&mut self, flight: &mut Flight, i: usize, dt: f64) {
        let b = &mut self.b[i];
        let target = match b.state {
            State::Moving { to, .. } if to == 0 && b.dir < 0 => GONE_DOWN,
            State::Moving { to, .. } if to == REGIONS - 1 && b.dir > 0 => GONE_UP,
            State::Moving { to, .. } => rest(to),
            State::Leaving => {
                if b.dir > 0 {
                    GONE_UP
                } else {
                    GONE_DOWN
                }
            }
            _ => return,
        };
        let left = target - b.s;
        // hauled through: a quick start, slowing into the chamber
        let want = (left * 3.4).clamp(-26.0, 26.0);
        b.v += (want - b.v) * (1.0 - (-dt / 0.22).exp());
        b.s += b.v * dt;
        b.region = region_at(b.s);
        if let State::Moving { to, .. } = b.state {
            if to == 0 || to == REGIONS - 1 {
                if b.region == to {
                    b.state = State::Leaving;
                }
            } else if (target - b.s).abs() < 1.5 && b.v.abs() < 5.0 {
                b.s = target;
                b.v = 0.0;
                b.region = to;
                b.state = State::Resting;
                let (dir, region) = (b.dir, to);
                if flight.events.len() < 64 {
                    flight.events.push(Event::Stepped { dir, region });
                }
            }
        }
        if b.state == State::Leaving {
            let far = (b.s - target).abs();
            b.alpha = (far / 60.0).clamp(0.0, 1.0);
            if far < 2.0 {
                b.state = State::Done;
                b.alpha = 0.0;
            }
        }
    }

    /// Boats waiting in the basin and the pound close up behind the one that went.
    fn queue(&mut self, dt: f64) {
        for (region, dir) in [(0usize, 1i8), (REGIONS - 1, -1)] {
            let mut order: [(f64, usize); MAX] = [(0.0, MAX); MAX];
            let mut n = 0;
            for (i, b) in self.b.iter().enumerate() {
                if b.resting() && b.region == region && b.dir == dir {
                    order[n] = (b.s, i);
                    n += 1;
                }
            }
            let order = &mut order[..n];
            // nearest the gate first
            order.sort_by(|a, b| (dir as f64 * a.0).total_cmp(&(dir as f64 * b.0)));
            for (k, &(_, i)) in order.iter().enumerate() {
                let spot = if region == 0 {
                    BASIN_FRONT - QUEUE_GAP * k as f64
                } else {
                    POUND_FRONT + QUEUE_GAP * k as f64
                };
                let b = &mut self.b[i];
                b.s += (spot - b.s) * (1.0 - (-dt / 1.2).exp());
                b.alpha = (b.alpha + dt * 0.8).min(1.0);
            }
        }
    }
}

/// The region a point along the flight is in.
pub fn region_at(s: f64) -> usize {
    if s < 0.0 {
        0
    } else {
        ((s / PITCH).floor() as usize + 1).min(REGIONS - 1)
    }
}

/// Whether a boat has the water it needs under it.
pub fn afloat(flight: &Flight, b: &Boat) -> bool {
    let r = b.region.min(REGIONS - 1);
    match r {
        0 => true,
        r if r == REGIONS - 1 => flight.z[r] >= MUD,
        r => flight.z[r] >= crate::flight::floor(r) + DRAUGHT,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::{h, Flight};

    fn run(f: &mut Flight, b: &mut Boats, secs: f64) {
        let mut t = 0.0;
        while t < secs {
            f.run(b, 1.0 / 60.0);
            t += 1.0 / 60.0;
        }
    }

    #[test]
    fn a_boat_climbs_the_stairs_on_eight_taps() {
        let mut f = Flight::new();
        // chamber 1 empty, the rest full: the way up is ready
        f.z[1] = h(0);
        let mut b = Boats::default();
        b.add(Boat::new(1, 0, 0.3));
        run(&mut f, &mut b, 8.0);
        assert_eq!(b.b[0].region, 1, "it went into the empty chamber");
        for g in 1..=8 {
            f.tap(g);
            run(&mut f, &mut b, 12.0);
            assert!(
                b.b[0].region > g || b.b[0].finished(),
                "at gate {g}: {:?}",
                b.b[0]
            );
        }
        run(&mut f, &mut b, 20.0);
        assert!(b.all_through());
    }

    #[test]
    fn two_boats_pass_through_one_gate() {
        let mut f = Flight::new();
        f.z[4] = h(3);
        f.z[5] = h(5);
        let mut b = Boats::default();
        b.add(Boat::new(1, 4, 0.1));
        b.add(Boat::new(-1, 5, 0.7));
        f.tap(4);
        run(&mut f, &mut b, 14.0);
        assert_eq!(b.b[0].region, 5);
        assert_eq!(b.b[1].region, 4);
    }
}
