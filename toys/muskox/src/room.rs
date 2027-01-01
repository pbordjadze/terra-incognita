//! Playing together: who holds which place in the ring, the keeper's world sent and adopted, a friend's
//! touches carried to the keeper, and what every phone shows (`shown`, eased toward the world it holds, so a
//! follower's herd moves smoothly between the keeper's messages).
//!
//! - The keeper (alone, or the lowest seat here) runs the world and sends it eight times a second.
//! - A follower runs it on between messages (so it never stands still), takes every message as the truth,
//!   run on by half the time its clock's echo took (the world's age when it came), and sends its touches;
//!   its own ox answers its finger at once.
//! - A friend who comes is given a place (seat 1 to 3: `SEAT_SLOTS`) and its collar is knitted on; one who
//!   goes leaves the ox to the herd, the collar fading the same way on every phone (the time it went is in
//!   the world). A keeper who goes hands the world on: the next lowest seat already holds it.

use crate::herd::{turn, Ox, World, N, SEAT_SLOTS};
use crate::net::{from_cm, from_mr, to_cm, to_mr, Msg, Seat, Snap, CLOCK_WRAP, SEATS};
use toy_kit::together::{Line, News};

/// How often the keeper sends the world, and how often a held finger's aim (s).
const SEND: f64 = 0.125;
const AIM: f64 = 0.1;
/// How often a follower asks the keeper's echo, and the most it runs a world on (s).
const CLOCK: f64 = 2.0;
const MOST_AHEAD: f64 = 0.5;
/// How long a collar takes to knit on, and to fade (s).
pub const KNIT: f64 = 1.2;
pub const FADE: f64 = 2.6;

pub struct Room {
    pub seats: [Seat; SEATS],
    /// My seat (0 alone).
    pub me: usize,
    pub keeper: bool,
    sent: f64,
    aimed: f64,
    /// The aim to tell the keeper (Some(None): let go).
    aim: Option<Option<f64>>,
    /// The newest event already played.
    pub seen: u32,
    /// When this phone last took the keeper's world over its own (the lamps dip, as at a splice).
    pub splice: f64,
    /// Whether the keeper's world has come since this phone joined.
    pub heard: bool,
    /// Who was here last frame, for the coming and going's sounds.
    pub was: [bool; SEATS],
    /// When this follower last sent its clock, and how old the keeper's world is when it comes (s).
    clocked: f64,
    pub ahead: f64,
    /// Clocks to echo (the keeper's), sent after the frame's messages.
    echo: Vec<(i32, u8)>,
    /// When (the world's time) this follower sent its ox out on a charge the keeper has not yet heard of:
    /// its own ox goes on charging until the keeper's world says it went, so the finger is answered at once.
    pub predicted: Option<f64>,
}

/// This phone's clock as it is sent for an echo (cs, wrapping).
fn clock(now: f64) -> i32 {
    if now.is_finite() {
        ((now * 100.0).round() as i64).rem_euclid(CLOCK_WRAP as i64) as i32
    } else {
        0
    }
}

pub fn slot_of(seat: usize) -> usize {
    SEAT_SLOTS[seat % SEATS] % N
}

impl Room {
    pub fn new() -> Room {
        let mut seats = [Seat {
            here: false,
            at: -100.0,
        }; SEATS];
        seats[0] = Seat {
            here: true,
            at: -100.0,
        };
        Room {
            seats,
            me: 0,
            keeper: true,
            sent: 0.0,
            aimed: 0.0,
            aim: None,
            seen: 0,
            splice: -100.0,
            heard: false,
            was: [true, false, false, false],
            clocked: -100.0,
            ahead: 0.1,
            echo: Vec::with_capacity(SEATS),
            predicted: None,
        }
    }

    /// How much of seat `s`'s collar shows at the world's time `t` (0 .. 1).
    pub fn collar(&self, s: usize, t: f64) -> f32 {
        let st = self.seats[s];
        let since = (t - st.at).max(0.0);
        if st.here {
            (since / KNIT).min(1.0) as f32
        } else {
            (1.0 - since / FADE).max(0.0) as f32
        }
    }

    /// Who holds slot `k`: the seat, if anyone's collar shows there.
    pub fn holder(&self, k: usize, t: f64) -> Option<usize> {
        (0..SEATS).find(|&s| slot_of(s) == k && self.collar(s, t) > 0.0)
    }

    fn mark_played(&self, w: &mut World) {
        w.played = [false; N];
        for (s, st) in self.seats.iter().enumerate() {
            if st.here {
                w.played[slot_of(s)] = true;
            }
        }
    }

    /// The line's news and messages, the world run, the keeper's world sent.
    pub fn run(&mut self, line: &mut Line, w: &mut World, now: f64, dt: f64) {
        self.keeper = line.keeper();
        if let Some(me) = line.me() {
            self.me = (me as usize).min(SEATS - 1);
        }
        for n in line.take_news() {
            self.news(n, w);
        }
        // the keeper is the lowest seat here: only its world and its echoes are taken
        let keeper_seat = line.here().first().map(|s| *s as usize);
        for m in line.take() {
            let Some(msg) = Msg::read(&m.text) else {
                continue;
            };
            let from = m.from as usize;
            self.message(from, Some(from) == keeper_seat, msg, w, now);
        }
        for (q, s) in self.echo.drain(..) {
            line.send(Msg::Echo { q, s }.text());
        }
        w.quiet = !self.keeper;
        w.step(dt);
        w.quiet = false;
        if self.keeper {
            self.seats[self.me].here = true;
            self.mark_played(w);
            if now - self.sent >= SEND && line.with_friends() {
                self.sent = now;
                line.send(Msg::World(Snap::of(w, &self.seats)).text());
            }
        } else {
            if now - self.clocked >= CLOCK {
                self.clocked = now;
                line.send(Msg::Clock { q: clock(now) }.text());
            }
            if let Some(a) = self.aim {
                if now - self.aimed >= AIM || a.is_none() {
                    self.aimed = now;
                    self.aim = None;
                    line.send(Msg::Aim { h: a.map(to_mr) }.text());
                }
            }
        }
    }

    fn news(&mut self, n: News, w: &mut World) {
        match n {
            News::Joined(s) => {
                // in a room: only I am here until the keeper's world says who else is
                let had = self.seats[self.me].here;
                self.me = (s as usize).min(SEATS - 1);
                self.heard = false;
                for st in self.seats.iter_mut() {
                    st.here = false;
                }
                self.seats[self.me] = Seat {
                    here: true,
                    at: if had { w.t - KNIT } else { w.t },
                };
            }
            News::Came(s) => {
                let s = s as usize;
                if s < SEATS && self.keeper_of(w) {
                    self.seats[s] = Seat {
                        here: true,
                        at: w.t,
                    };
                }
            }
            News::Went(s) => {
                let s = s as usize;
                if s < SEATS && self.seats[s].here {
                    self.seats[s] = Seat {
                        here: false,
                        at: w.t,
                    };
                    w.steer[slot_of(s)].aim = None;
                }
            }
            News::Parted => {
                // alone again: the herd takes up every place but mine, and I keep my own ox and colour
                for (i, st) in self.seats.iter_mut().enumerate() {
                    if st.here && i != self.me {
                        *st = Seat {
                            here: false,
                            at: w.t,
                        };
                    }
                }
                let mine = self.seats[self.me];
                self.seats[self.me] = Seat {
                    here: true,
                    at: if mine.here {
                        mine.at.min(w.t - KNIT)
                    } else {
                        w.t
                    },
                };
                self.keeper = true;
            }
        }
    }

    fn keeper_of(&self, _w: &World) -> bool {
        self.keeper
    }

    /// The keeper's world taken as the truth, run on by its age.
    fn adopt(&mut self, s: &Snap, w: &mut World, now: f64) {
        if self.keeper {
            return;
        }
        let first = !self.heard;
        let k = slot_of(self.me);
        let mine = w.oxen[k];
        s.apply(w, &mut self.seats);
        // the world was this old when it came: run it on as far, quietly
        let mut left = self.ahead.clamp(0.0, MOST_AHEAD);
        w.quiet = true;
        while left > 1e-6 {
            let d = left.min(1.0 / 60.0);
            w.step(d);
            left -= d;
        }
        w.quiet = false;
        if let Some(t0) = self.predicted {
            // the keeper's world is older than my charge: keep my ox where my finger sent it
            if !w.oxen[k].home() || w.t - t0 > 1.5 || mine.home() {
                self.predicted = None;
            } else {
                w.oxen[k] = mine;
            }
        }
        if first {
            self.heard = true;
            self.splice = now;
            // what happened before this phone came is not played again
            self.seen = w.events.iter().map(|e| e.id).max().unwrap_or(0);
            self.was = self.seats.map(|s| s.here);
        }
    }

    fn message(&mut self, from: usize, by_keeper: bool, msg: Msg, w: &mut World, now: f64) {
        match msg {
            Msg::World(s) if by_keeper => self.adopt(&s, w, now),
            Msg::Aim { h } if self.keeper && from < SEATS => {
                let k = slot_of(from);
                w.steer[k].aim = h.map(|h| (from_mr(h), w.t + 0.8));
            }
            Msg::Charge { x, z } if self.keeper && from < SEATS => {
                w.charge(slot_of(from), from_cm(x, z));
            }
            Msg::Clock { q } if self.keeper && from < SEATS => {
                // (a keeper's answer goes to everyone; the seat says whose it is)
                if self.echo.len() < SEATS {
                    self.echo.push((q, from as u8));
                }
            }
            Msg::Echo { q, s } if !self.keeper && s as usize == self.me => {
                let rtt = (clock(now) - q).rem_euclid(CLOCK_WRAP) as f64 / 100.0;
                if rtt < 2.0 * MOST_AHEAD {
                    self.ahead += (0.5 * rtt - self.ahead) * 0.5;
                }
            }
            Msg::Switch { i, on } if self.keeper => {
                if let Some(o) = w.on.get_mut(i as usize) {
                    *o = on;
                }
            }
            _ => {}
        }
    }

    /// My finger turns my horns toward `aim` (None: let go).
    pub fn steer(&mut self, line: &mut Line, w: &mut World, aim: Option<f64>) {
        let k = slot_of(self.me);
        w.steer[k].aim = aim.map(|a| (a, w.t + 0.6));
        if !self.keeper {
            self.aim = Some(aim);
            if aim.is_none() {
                line.send(Msg::Aim { h: None }.text());
                self.aim = None;
            }
        }
    }

    /// My tap: charge at `to` on the snow.
    pub fn charge(&mut self, line: &mut Line, w: &mut World, to: [f64; 2]) -> bool {
        let k = slot_of(self.me);
        if self.keeper {
            return w.charge(k, to);
        }
        let (x, z) = to_cm(to);
        line.send(Msg::Charge { x, z }.text());
        // seen at once here; the keeper's world will say whether it went
        w.quiet = true;
        let went = w.charge(k, to);
        w.quiet = false;
        if went {
            self.predicted = Some(w.t);
        }
        went
    }

    /// A rule switched here: the keeper's world is everyone's.
    pub fn switch(&mut self, line: &mut Line, w: &mut World, i: usize, on: bool) {
        if let Some(o) = w.on.get_mut(i) {
            *o = on;
        }
        if !self.keeper {
            line.send(Msg::Switch { i: i as u8, on }.text());
        }
    }
}

impl Default for Room {
    fn default() -> Room {
        Room::new()
    }
}

fn ease_angle(a: &mut f64, b: f64, k: f64) {
    *a += turn(*a, b) * k;
}

fn ease2(a: &mut [f64; 2], b: [f64; 2], k: f64) {
    let d = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
    if d > 4.0 {
        *a = b;
    } else {
        a[0] += (b[0] - a[0]) * k;
        a[1] += (b[1] - a[1]) * k;
    }
}

fn ease_ox(a: &mut Ox, b: &Ox, k: f64) {
    let keep = (a.face, a.dir, a.out, a.cover, a.stray, a.hook, a.graze);
    *a = *b;
    a.face = keep.0;
    a.dir = keep.1;
    ease_angle(&mut a.face, b.face, k);
    ease_angle(&mut a.dir, b.dir, k);
    a.out = keep.2 + (b.out - keep.2) * k;
    a.cover = keep.3 + (b.cover - keep.3) * k;
    a.stray = keep.4;
    ease2(&mut a.stray, b.stray, k);
    a.hook = keep.5 + (b.hook - keep.5) * k;
    a.graze = keep.6 + (b.graze - keep.6) * k;
}

/// What is shown, eased toward the world held (`k` the part of the way to go this frame; 1 for the keeper).
pub fn ease(shown: &mut World, w: &World, k: f64) {
    shown.t = w.t;
    shown.round = w.round;
    shown.phase = w.phase;
    shown.pt = w.pt;
    shown.nerve = w.nerve;
    shown.on = w.on;
    shown.played = w.played;
    for i in 0..N {
        ease_ox(&mut shown.oxen[i], &w.oxen[i], k);
    }
    for (a, b) in shown.pack.w.iter_mut().zip(&w.pack.w) {
        let (at, head, gait) = (a.at, a.head, a.gait);
        *a = *b;
        a.at = at;
        ease2(&mut a.at, b.at, k);
        a.head = head;
        ease_angle(&mut a.head, b.head, k);
        // the legs keep their own time, so a follower's wolves never skip a step
        a.gait = if k >= 1.0 {
            b.gait
        } else {
            (gait + (b.gait - gait).rem_euclid(1.0).min(0.2) * k).fract()
        };
    }
    for (a, b) in shown.calves.iter_mut().zip(&w.calves) {
        let (at, face) = (a.at, a.face);
        *a = *b;
        a.at = at;
        ease2(&mut a.at, b.at, k);
        a.face = face;
        ease_angle(&mut a.face, b.face, k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_collar_knits_on_and_fades_off() {
        let mut r = Room::new();
        r.seats[1] = Seat {
            here: true,
            at: 10.0,
        };
        assert_eq!(r.collar(1, 10.0), 0.0);
        assert_eq!(r.collar(1, 20.0), 1.0);
        r.seats[1] = Seat {
            here: false,
            at: 20.0,
        };
        assert!(r.collar(1, 20.8) > 0.0 && r.collar(1, 20.8) < 1.0);
        assert_eq!(r.collar(1, 30.0), 0.0);
        assert_eq!(r.holder(slot_of(1), 30.0), None);
    }

    #[test]
    fn a_followers_charge_is_kept_until_the_keeper_hears_of_it() {
        let mut keeper = World::new(4);
        let mut mine = keeper.clone();
        let mut r = Room::new();
        r.me = 1;
        r.keeper = false;
        r.heard = true;
        let k = slot_of(1);
        let at = crate::herd::ox_at(k, &mine.oxen[k]);
        let out = crate::herd::slot_angle(k);
        let to = [at[0] + 2.5 * out.cos(), at[1] + 2.5 * out.sin()];
        assert!(mine.charge(k, to));
        r.predicted = Some(mine.t);
        mine.step(0.1);
        // a world sent before the keeper heard: my ox stays out
        let old = Snap::of(&keeper, &r.seats);
        r.adopt(&old, &mut mine, 1.0);
        assert!(!mine.oxen[k].home());
        // the keeper's word of it: taken, and the prediction done
        assert!(keeper.charge(k, to));
        keeper.step(0.1);
        r.adopt(&Snap::of(&keeper, &r.seats), &mut mine, 1.1);
        assert!(!mine.oxen[k].home());
        assert!(r.predicted.is_none());
    }

    #[test]
    fn only_the_keepers_world_is_taken() {
        use toy_kit::together::{Ask, Together};
        let g = Together::new("muskox", SEATS as u8);
        let mut line = Line::default();
        line.ask(Ask::Join("BCDF".into()), Some(&g));
        line.ask(Ask::Got(r#"{"you":2,"here":[0,1,2]}"#.into()), Some(&g));
        let mut w = World::new(3);
        let mut r = Room::new();
        r.run(&mut line, &mut w, 0.0, 1.0 / 60.0);
        assert!(!r.keeper && !r.heard);
        let theirs = World::new(9);
        let text = Msg::World(Snap::of(&theirs, &r.seats)).text();
        let hand = |line: &mut Line, from: u8| {
            let raw = serde_json::json!({ "from": from, "m": text }).to_string();
            line.ask(Ask::Got(raw), None);
        };
        hand(&mut line, 1);
        r.run(&mut line, &mut w, 0.1, 1.0 / 60.0);
        assert!(!r.heard, "a world from seat 1, not the keeper, was taken");
        hand(&mut line, 0);
        r.run(&mut line, &mut w, 0.2, 1.0 / 60.0);
        assert!(r.heard, "the keeper's world was not taken");
    }

    #[test]
    fn left_alone_a_phone_keeps_its_own_ox() {
        let mut w = World::new(2);
        let mut r = Room::new();
        r.me = 1;
        r.seats[0] = Seat {
            here: true,
            at: 0.0,
        };
        r.seats[1] = Seat {
            here: true,
            at: 0.0,
        };
        w.t = 10.0;
        r.news(News::Parted, &mut w);
        assert_eq!(r.me, 1);
        assert!(r.seats[1].here && !r.seats[0].here);
        assert_eq!(r.collar(1, w.t), 1.0);
        assert!(r.collar(0, w.t + 0.5) > 0.0 && r.collar(0, w.t + 10.0) == 0.0);
    }
}
