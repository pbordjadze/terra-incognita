//! Fingers on the table. A finger down in a seat belongs to that seat (`toy_kit::seats`). The first touch
//! takes a seat from the toy and begins a new game; a touch on the far side later sits a second person
//! there. A person throws by flicking the dice (or a tap: an easy throw), lifts a checker that may move
//! and slides it to a marked point (or taps it, then taps the point); a drop anywhere else slides it back.
//! The cups set how hard the toy plays.

use crate::engine::Strength;
use crate::game::{Phase, BAR};
use crate::sound::Hit;
use crate::{Flight, Held, Nardi, Show, Throwing};
use toy_kit::{Ctx, Phase as Touch, PointerEvent};

/// The info mark's ghost fingers' ids start here (toy-kit info.rs): a demo, not a person.
const GHOST: u64 = 1 << 48;

fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

impl Nardi {
    /// The sides whose ends of the table hold the toy's wine horns: every side it plays (both while it plays
    /// itself, the one across from a person, none when two people play).
    pub(crate) fn horn_sides(&self) -> impl Iterator<Item = u8> + '_ {
        (0..2u8).filter(|&s| !self.humans[s as usize])
    }

    pub(crate) fn touch(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let seat = self.seats.finger(&e).map(|s| s.min(1) as u8);
        let p = self.table.to_sheet([e.x, e.y]);
        match e.phase {
            Touch::Down => self.down(ctx, &e, seat, p),
            Touch::Move => self.moved(&e, p),
            Touch::Up | Touch::Cancel => self.up(ctx, &e, p),
        }
    }

    fn down(&mut self, ctx: &mut Ctx, e: &PointerEvent, seat: Option<u8>, p: [f64; 2]) {
        let Some(seat) = seat else {
            return;
        };
        let ghost = e.id >= GHOST;
        if !ghost {
            self.last_touch[seat as usize] = e.t;
        }
        if self.horn_touch(ctx, p) {
            return;
        }
        if let Show::End { shut, .. } = self.show {
            if shut {
                self.matched.touch(e.t);
            }
            return;
        }
        if ghost && !self.humans.iter().any(|&h| h) {
            self.ghost_down(e, p);
            return;
        }
        if !self.humans.iter().any(|&h| h) {
            // the toy was playing itself: this person takes their seat, and a game begins
            self.humans[seat as usize] = true;
            self.matched.restart();
            self.afresh(e.t);
            ctx.feel(toy_kit::chrome::Haptic::Firm);
            return;
        }
        let mover = self.game.side;
        // a tap on where a chosen checker goes is the mover's, whichever side of the table it falls on
        if self.chosen.is_some() && self.humans[mover as usize] && self.tap_to(ctx, p) {
            return;
        }
        // a touch on one of the mover's own checkers that may move is the mover's, wherever it lies
        let seat = if self.humans[mover as usize] && self.on_movable(p) {
            mover
        } else {
            seat
        };
        if !self.humans[seat as usize] {
            // someone sits down on the far side (by touching their own dice or checkers)
            if !self.owns(seat, p) {
                return;
            }
            self.humans[seat as usize] = true;
            if seat == mover {
                self.think = None;
                self.plan.clear();
            }
            ctx.feel(toy_kit::chrome::Haptic::Soft);
        }
        if seat != mover {
            return;
        }
        match self.show {
            Show::Wait { .. } => {
                self.throwing = Some(Throwing {
                    finger: e.id,
                    samples: [(p, e.t); 4],
                    n: 1,
                });
            }
            Show::Play { .. } => self.lift(ctx, e, p),
            _ => {}
        }
    }

    /// The demo's ghost finger shows the throw on the toy's own game: it takes no seat.
    fn ghost_down(&mut self, e: &PointerEvent, p: [f64; 2]) {
        if matches!(self.show, Show::Wait { .. }) {
            self.throwing = Some(Throwing {
                finger: e.id,
                samples: [(p, e.t); 4],
                n: 1,
            });
        }
    }

    /// A touch on the wine horns sets how hard the toy plays.
    fn horn_touch(&mut self, ctx: &mut Ctx, p: [f64; 2]) -> bool {
        // the wine horns: how hard the toy plays
        let hit = self
            .horn_sides()
            .any(|hs| (0..3).any(|k| dist(p, self.table.cup(hs, k)) < self.table.cw * 0.7));
        if !hit {
            return false;
        }
        let next = (self.strength.index() + 1) % 3;
        self.strength = Strength::from_index(next);
        self.sound.hit(Hit::Doli {
            low: false,
            vel: 0.5 + 0.2 * next as f32,
        });
        ctx.feel(toy_kit::chrome::Haptic::Tick);
        self.dirty = true;
        true
    }

    /// Whether `p` is on a checker the side to move may move now.
    fn on_movable(&self, p: [f64; 2]) -> bool {
        let side = self.game.side;
        self.game.legal().iter().any(|s| {
            dist(self.top(side, s.from), p) < self.table.r * 1.35
                || (s.from != BAR && self.along_pile(side, s.from, p) == 0.0)
        })
    }

    /// Whether `p` is on one of `side`'s checkers or its dice.
    fn owns(&self, side: u8, p: [f64; 2]) -> bool {
        let v = self.game.rules.variant;
        let on_dice = self
            .dice
            .iter()
            .any(|d| dist(d.at, p) < self.die_size() * 1.5)
            && self.game.side == side
            && matches!(self.show, Show::Wait { .. });
        let mine = (1..=24u8).any(|q| {
            let i = crate::game::index(v, side, q);
            self.men.pts[i]
                .last()
                .is_some_and(|&id| crate::men::side_of(id) == side)
                && self.table.in_point(i, p, 0.0)
        });
        on_dice || mine
    }

    /// A tap on a marked point for the chosen checker plays it there; on the checker itself, puts it back.
    fn tap_to(&mut self, ctx: &mut Ctx, p: [f64; 2]) -> bool {
        let Some(c) = self.chosen else {
            return false;
        };
        if dist(p, c.at) < self.table.r * 1.1 {
            self.put_back(c);
            self.chosen = None;
            return true;
        }
        if let Some(s) = self.drop_step(c.from, p) {
            self.chosen = None;
            if self.make_step(s, Some((c.id, c.at))) {
                ctx.feel(toy_kit::chrome::Haptic::Tick);
            }
            return true;
        }
        false
    }

    /// The legal step from `from` whose landing is nearest `p`, if near enough.
    fn drop_step(&self, from: u8, p: [f64; 2]) -> Option<crate::game::Step> {
        let v = self.game.rules.variant;
        let side = self.game.side;
        let mut best = None;
        let mut bd = self.table.cw * 0.8;
        let mut legal = self.game.legal();
        legal.sort_by_key(|s| s.die);
        for s in legal.into_iter().filter(|s| s.from == from) {
            let d = self.table.distance_to(v, side, s.to, p);
            if d < bd {
                bd = d;
                best = Some(s);
            }
        }
        best
    }

    /// Lets go of a lifted or chosen checker at once (the screen turned, the toy paused): it is back on
    /// its point, where the game still has it.
    pub(crate) fn let_go(&mut self) {
        let v = self.game.rules.variant;
        let side = self.game.side;
        for h in [self.held.take(), self.chosen.take()].into_iter().flatten() {
            self.men.put(v, side, h.from, h.id);
        }
        self.dirty = true;
    }

    fn put_back(&mut self, h: Held) {
        self.flights.push(Flight {
            id: h.id,
            from: h.at,
            side: self.game.side,
            to: h.from,
            t0: self.t,
            dur: 0.16,
            hop: false,
        });
        self.dirty = true;
    }

    /// Lifts the movable checker under `p`, if there is one.
    fn lift(&mut self, ctx: &mut Ctx, e: &PointerEvent, p: [f64; 2]) {
        if !self.flights.is_empty() || self.held.is_some() {
            return;
        }
        if let Some(c) = self.chosen.take() {
            self.put_back(c);
        }
        let side = self.game.side;
        let legal = self.game.legal();
        let mut best: Option<(u8, f64)> = None;
        for s in &legal {
            let at = self.top(side, s.from);
            let d = dist(at, p);
            // a pile is taken by its top checker, or anywhere along it
            let along = if s.from == BAR {
                d
            } else {
                d.min(self.along_pile(side, s.from, p))
            };
            if along < self.table.r * 1.35 && best.is_none_or(|(_, b)| along < b) {
                best = Some((s.from, along));
            }
        }
        let Some((from, _)) = best else {
            // forcing off: a touch on the dice ends the turn early once a step is made
            if self.game.may_end() && !self.game.turn_done() {
                let dd = self
                    .dice
                    .iter()
                    .map(|d| dist(d.at, p))
                    .fold(f64::MAX, f64::min);
                if dd < self.die_size() * 1.2 && self.game.end_turn() {
                    self.show = Show::Wait { at: self.t };
                }
            }
            return;
        };
        let at = self.top(side, from);
        let v = self.game.rules.variant;
        if let Some(id) = self.men.take(v, side, from) {
            self.held = Some(Held {
                finger: e.id,
                id,
                from,
                at,
                down: p,
                moved: false,
                last: (p, e.t),
            });
            let pan = (at[0] / self.table.sheet[0] * 2.0 - 1.0) as f32;
            self.sound.hit(Hit::Lift { pan });
            ctx.feel(toy_kit::chrome::Haptic::Tick);
            self.dirty = true;
        }
    }

    /// How far `p` is from the column of `side`'s pile on `from`.
    fn along_pile(&self, side: u8, from: u8, p: [f64; 2]) -> f64 {
        let i = crate::game::index(self.game.rules.variant, side, from);
        if self.table.in_point(i, p, 0.0) {
            0.0
        } else {
            f64::MAX
        }
    }

    fn moved(&mut self, e: &PointerEvent, p: [f64; 2]) {
        if let Some(h) = self.held.as_mut().filter(|h| h.finger == e.id) {
            // held a little above the finger, toward the middle, so the finger doesn't hide it
            let up = if self.game.side == 0 { -1.0 } else { 1.0 };
            let at = [p[0], p[1] + up * self.table.r * 0.9];
            if dist(p, h.down) > 6.0 {
                h.moved = true;
            }
            let dt = (e.t - h.last.1).max(1e-3);
            let speed = dist(p, h.last.0) / dt;
            self.slide = self.slide.max(speed.min(3000.0));
            h.last = (p, e.t);
            h.at = at;
            self.dirty = true;
        }
        if let Some(th) = self.throwing.as_mut().filter(|t| t.finger == e.id) {
            th.samples.rotate_left(1);
            th.samples[3] = (p, e.t);
            th.n += 1;
        }
    }

    fn up(&mut self, ctx: &mut Ctx, e: &PointerEvent, p: [f64; 2]) {
        if let Some(h) = self.held.filter(|h| h.finger == e.id) {
            self.held = None;
            if !h.moved && e.phase == Touch::Up {
                // a tap: it stays up, its points marked, for a tap on where it goes
                // (it sits up where it was, over its pile)
                let at = self.slot(self.game.side, h.from, 0);
                self.chosen = Some(Held { at, ..h });
                self.dirty = true;
                return;
            }
            match self.drop_step(h.from, h.at) {
                Some(s) if e.phase == Touch::Up && self.make_step(s, Some((h.id, h.at))) => {
                    ctx.feel(toy_kit::chrome::Haptic::Tick);
                }
                _ => self.put_back(h),
            }
            return;
        }
        if let Some(th) = self.throwing.filter(|t| t.finger == e.id) {
            self.throwing = None;
            if e.phase != Touch::Up
                || !matches!(self.show, Show::Wait { .. })
                || self.game.phase != Phase::Roll
            {
                return;
            }
            let k = th.n.min(4);
            let (a, ta) = th.samples[4 - k];
            let dt = (e.t - ta).max(1e-3);
            let mut vel = [(p[0] - a[0]) / dt, (p[1] - a[1]) / dt];
            let speed = vel[0].hypot(vel[1]);
            let into = if self.game.side == 0 { -1.0 } else { 1.0 };
            if speed < 220.0 {
                // a tap: an easy throw across the thrower's own field
                vel = [-into * (260.0 + self.rand() * 260.0), into * 420.0];
            } else {
                let s = speed.clamp(400.0, 1300.0) / speed;
                vel = [vel[0] * s, vel[1] * s];
                if vel[1] * into < 0.0 {
                    vel[1] = -vel[1];
                }
            }
            self.throw_dice(vel);
            ctx.feel(toy_kit::chrome::Haptic::Soft);
        }
    }
}
