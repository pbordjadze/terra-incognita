//! Playing together: what this phone hears from the friends and what it tells them (net.rs is the
//! wire). A friend's whine is heard the moment their word arrives; their chucks when they let go. The
//! keeper (alone, or the lowest seat here) sends the world a few times a second and each call of a frog
//! no one plays; when it leaves, the next lowest seat carries on from the last world it heard. Nothing
//! waits for anyone: a friend gone mid-call leaves a frog the keeper plays from then on.

use crate::net::{self, Wire};
use crate::pond::{Event, SLOTS};
use crate::Tungara;
use toy_kit::together::News;
use toy_kit::Ctx;

/// How often the keeper sends the world (s).
const EVERY: f64 = 0.25;

impl Tungara {
    /// The slot of a seat (the room holds four; a fifth frog is always the keeper's).
    fn slot_of(seat: u8) -> usize {
        seat as usize % SLOTS
    }

    /// Who came and went: this phone's seat, a friend's new frog.
    pub(crate) fn news(&mut self, ctx: &mut Ctx, now: f64) {
        for n in ctx.together.take_news() {
            match n {
                News::Joined(seat) => {
                    let s = Tungara::slot_of(seat);
                    self.pond.swap(self.me, s);
                    self.me = s;
                    self.sent_at = -1.0;
                }
                News::Came(seat) => {
                    if ctx.together.keeper() {
                        self.pond.newcomer(Tungara::slot_of(seat), now);
                    }
                    self.sent_at = -1.0;
                }
                News::Went(_) => {}
                News::Parted => {
                    self.pond.swap(self.me, 0);
                    self.me = 0;
                }
            }
        }
        let mut people = [false; SLOTS];
        people[self.me] = true;
        for seat in ctx.together.here() {
            people[Tungara::slot_of(*seat)] = true;
        }
        self.pond.people = people;
    }

    /// The lowest seat here: the only one whose world and frogs this phone takes.
    fn keeper_seat(ctx: &Ctx) -> Option<u8> {
        ctx.together.here().first().copied()
    }

    /// What the friends said since the last frame.
    pub(crate) fn hear(&mut self, ctx: &mut Ctx, now: f64) {
        let keep = ctx.together.keeper();
        let boss = Tungara::keeper_seat(ctx);
        for m in ctx.together.take() {
            let Some(w) = Wire::read(&m.text) else {
                continue;
            };
            let s = Tungara::slot_of(m.from);
            if s == self.me {
                continue;
            }
            match w {
                Wire::Whine { n } => {
                    if self.heard_n[s] != Some(n) {
                        self.heard_n[s] = Some(n);
                        self.pond.begin(s, now, None);
                    }
                }
                Wire::End { n, c } => {
                    if self.heard_n[s] == Some(n) {
                        self.pond.finish(s, c);
                    }
                }
                Wire::Kick => {
                    self.pond.kick(s, now);
                }
                Wire::Rule { i, v } => {
                    if let Some(o) = self.pond.on.get_mut(i as usize) {
                        *o = v;
                    }
                }
                Wire::Ai { s: a, c } => {
                    let a = a as usize;
                    if !keep && boss == Some(m.from) && a < SLOTS && a != self.me {
                        self.pond.begin(a, now, Some(c));
                    }
                }
                Wire::Snap(snap) => {
                    if !keep && boss == Some(m.from) {
                        net::apply(&mut self.pond, &snap, now);
                    }
                }
            }
        }
    }

    /// The keeper's word: the world now and then, and each call of a frog no one plays.
    pub(crate) fn tell(&mut self, ctx: &mut Ctx, now: f64, events: &[Event]) {
        if !ctx.together.with_friends() {
            return;
        }
        if ctx.together.keeper() {
            for e in events {
                if let Event::Ai { slot, chucks } = *e {
                    ctx.together.send(
                        Wire::Ai {
                            s: slot as u8,
                            c: chucks,
                        }
                        .text(),
                    );
                }
            }
            if now - self.sent_at > EVERY || now < self.sent_at {
                self.sent_at = now;
                ctx.together
                    .send(Wire::Snap(net::snap(&self.pond, now)).text());
            }
        }
    }
}
