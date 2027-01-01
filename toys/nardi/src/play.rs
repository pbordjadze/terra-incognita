//! The table's flow: who throws, the dice in the air, the checkers stepping, the toy thinking in slices
//! between frames, the end (the checkers gathered, the box slammed shut and opened on a new game), the
//! switches, and the game kept and given back.

use crate::dice::{self, Knock};
use crate::engine::{Strength, Think};
use crate::game::{index, other, Game, Phase, Rules, Step, Variant, BAR, OFF};
use crate::men::{side_of, Men};
use crate::sound::Hit;
use crate::{Flight, Nardi, Show};
use toy_kit::Ctx;

/// The rules a reader can switch off, as the sheet names them.
pub const SWITCHES: [&str; 5] = [
    "Short nardi (or long)",
    "Doubles four times",
    "Hit a lone checker",
    "No wall of six",
    "Use both dice",
];

/// The toy's thinking: about this much work a frame (about 2 ms on a phone; `engine` tests time it).
const THINK_UNITS: u32 = 2400;
/// and never more than this long when the platform has a clock for it (s)
const THINK_SECONDS: f64 = 0.0025;

/// A step of the toy's every so often (s); faster when it plays itself.
const STEP_GAP: f64 = 0.5;

/// Whether a sheet point lies inside a rect (left, top, right, bottom).
fn within(p: [f64; 2], r: [f64; 4]) -> bool {
    p[0] >= r[0] && p[0] <= r[2] && p[1] >= r[1] && p[1] <= r[3]
}

impl Nardi {
    pub(crate) fn die_size(&self) -> f64 {
        self.table.cw * 0.9
    }

    /// Whether the toy plays `side` now.
    pub(crate) fn toy_plays(&self, side: u8) -> bool {
        !self.humans[side as usize]
    }

    /// Where a checker landing on `side`'s `to` would go, `extra` more already on their way there.
    pub(crate) fn slot(&self, side: u8, to: u8, extra: usize) -> [f64; 2] {
        let v = self.game.rules.variant;
        match to {
            BAR => self
                .table
                .on_bar(side, self.men.bar[side as usize].len() + extra),
            OFF => self
                .table
                .on_off(side, self.men.off[side as usize].len() + extra),
            p => {
                let i = index(v, side, p);
                let n = self.men.pts[i].len() + extra;
                self.table.on_point(i, n, n + 1)
            }
        }
    }

    /// Where the top checker of `side`'s `from` is now.
    pub(crate) fn top(&self, side: u8, from: u8) -> [f64; 2] {
        let v = self.game.rules.variant;
        match from {
            BAR => self
                .table
                .on_bar(side, self.men.bar[side as usize].len().saturating_sub(1)),
            OFF => self
                .table
                .on_off(side, self.men.off[side as usize].len().saturating_sub(1)),
            p => {
                let i = index(v, side, p);
                let n = self.men.pts[i].len().max(1);
                self.table.on_point(i, n - 1, n)
            }
        }
    }

    /// The flight's landing place now (the checkers ahead of it to the same stack counted).
    pub(crate) fn landing(&self, k: usize) -> [f64; 2] {
        let f = self.flights[k];
        let ahead = self.flights[..k]
            .iter()
            .filter(|g| g.side == f.side && g.to == f.to)
            .count();
        self.slot(f.side, f.to, ahead)
    }

    /// The dice go back to where the side to move throws from, at rest.
    pub(crate) fn rehome(&mut self) {
        let s = self.game.side;
        for k in 0..2 {
            let d = &mut self.dice[k];
            if !d.moving {
                d.at = self.table.dice_rest(s, k);
            }
        }
        self.dirty = true;
    }

    /// The toy plays itself a few turns before the first frame, so it opens mid-game, the dice in the air.
    pub(crate) fn run_ahead(&mut self) {
        let w = self.die();
        let mut b = self.die();
        if b == w {
            b = w % 6 + 1;
        }
        self.game.opening(w, b);
        for _ in 0..7 {
            if self.game.phase == Phase::Roll {
                let d = [self.die(), self.die()];
                self.game.roll(d);
            }
            if self.game.phase != Phase::Moving {
                break;
            }
            let t = self.game.turn.clone().unwrap_or_else(|| unreachable!());
            let s = self.game.side;
            let mut th = Think::new(
                &self.game.pos,
                self.game.rules,
                s,
                t.dice,
                !self.game.played[s as usize],
                !self.game.played[other(s) as usize],
                Strength::Player,
                self.rng,
            );
            let play = th.step(u32::MAX).unwrap_or_else(|| unreachable!());
            for st in play.steps {
                self.game.step(st);
            }
            if !self.game.end_turn() {
                break;
            }
        }
        if !matches!(self.game.phase, Phase::Roll) {
            // (a game that ended in its first turns: begin again)
            self.game = Game::new(self.rules);
            self.men = Men::from_position(&self.game.pos);
            self.show = Show::Opening {
                at: 0.0,
                thrown: false,
            };
            return;
        }
        self.men = Men::from_position(&self.game.pos);
        self.rehome();
        // the side to move has just thrown
        let up = if self.game.side == 0 { -1.0 } else { 1.0 };
        self.throw_dice([-up * 420.0, up * 380.0]);
        for d in &mut self.dice {
            d.at[0] -= up * self.table.cw * 0.8;
            d.at[1] += up * self.table.cw * 0.5;
            d.z = 16.0;
        }
    }

    /// Throws the dice for the side to move, with the hand's velocity (sheet pt/s).
    pub(crate) fn throw_dice(&mut self, vel: [f64; 2]) {
        if self.game.phase != Phase::Roll {
            return;
        }
        let d = [self.die(), self.die()];
        // the switches first: the turn's dice and what it must play are counted under them
        self.rules_now();
        if !self.game.roll(d) {
            return;
        }
        for k in 0..2 {
            let jx = (self.rand() - 0.5) * 160.0;
            let jy = (self.rand() - 0.5) * 120.0;
            let spin = (self.rand() - 0.5) * 22.0;
            self.dice[k].throw([vel[0] + jx, vel[1] + jy], d[k], spin);
        }
        self.show = Show::Rolling;
        self.think = None;
        self.plan.clear();
        self.dirty = true;
        self.start_thinking();
    }

    /// The rules as the switches stand, for the turn now begun (a variant waits for a new game).
    fn rules_now(&mut self) {
        let v = self.game.rules.variant;
        self.game.rules = Rules {
            variant: v,
            ..self.rules
        };
    }

    pub(crate) fn start_thinking(&mut self) {
        let s = self.game.side;
        if !self.toy_plays(s) || self.game.phase != Phase::Moving {
            return;
        }
        let Some(t) = self.game.turn.clone() else {
            return;
        };
        let seed = self.rng;
        // playing itself it plays as a player; against a person, as hard as the cups say
        let strength = if self.humans.iter().any(|&h| h) {
            self.strength
        } else {
            Strength::Player
        };
        self.think = Some(Think::new(
            &self.game.pos,
            self.game.rules,
            s,
            t.dice,
            !self.game.played[s as usize],
            !self.game.played[other(s) as usize],
            strength,
            seed,
        ));
        self.next_step = self.t + 0.25;
    }

    /// Some of the toy's thinking, never more than a slice of the frame.
    fn think_some(&mut self) {
        let Some(th) = self.think.as_mut() else {
            return;
        };
        let start = toy_kit::work_clock();
        let mut done = None;
        let mut units = 0;
        while units < THINK_UNITS {
            if let Some(p) = th.step(300) {
                done = Some(p);
                break;
            }
            units += 300;
            if let (Some(s), Some(n)) = (start, toy_kit::work_clock()) {
                if n - s > THINK_SECONDS {
                    break;
                }
            }
        }
        if let (Some(s), Some(n)) = (start, toy_kit::work_clock()) {
            self.think_ms = (n - s) * 1000.0;
        }
        if let Some(p) = done {
            self.plan = p.steps;
            self.plan.reverse();
            self.think = None;
        }
    }

    /// Makes a step: the game moves, and the checker takes flight (from a finger at `held`, or off its pile).
    pub(crate) fn make_step(&mut self, s: Step, held: Option<(u8, [f64; 2])>) -> bool {
        let side = self.game.side;
        let v = self.game.rules.variant;
        if !self.game.legal().contains(&s) {
            return false;
        }
        let (id, from) = match held {
            Some(h) => h,
            None => {
                let at = self.top(side, s.from);
                match self.men.take(v, side, s.from) {
                    Some(id) => (id, at),
                    None => return false,
                }
            }
        };
        if s.hit {
            let at = self.top(side, s.to);
            if let Some(blot) = self.men.take_any(v, side, s.to) {
                self.flights.push(Flight {
                    id: blot,
                    from: at,
                    side: side_of(blot),
                    to: BAR,
                    t0: self.t + 0.18,
                    dur: 0.42,
                    hop: true,
                });
                self.sound.hit(Hit::Doli {
                    low: true,
                    vel: 0.9,
                });
            }
        }
        self.game.step(s);
        self.flights.push(Flight {
            id,
            from,
            side,
            to: s.to,
            t0: self.t,
            dur: if held.is_some() { 0.12 } else { 0.34 },
            hop: held.is_none(),
        });
        self.mark_used();
        self.dirty = true;
        true
    }

    /// The dice played so far drawn spent.
    pub(crate) fn mark_used(&mut self) {
        let Some(t) = &self.game.turn else {
            for d in &mut self.dice {
                d.used = true;
            }
            return;
        };
        let n = t.steps.len();
        if t.dice[0] == t.dice[1] {
            let all = n + t.left.len();
            self.dice[0].used = n * 2 >= all.max(1);
            self.dice[1].used = t.left.is_empty();
        } else {
            for k in 0..2 {
                self.dice[k].used = t.steps.iter().any(|s| s.die == t.dice[k]);
            }
        }
    }

    fn land(&mut self) {
        let mut k = 0;
        while k < self.flights.len() {
            let f = self.flights[k];
            if self.t >= f.t0 + f.dur {
                let at = self.landing(k);
                let v = self.game.rules.variant;
                let pile = match f.to {
                    BAR => self.men.bar[f.side as usize].len(),
                    OFF => self.men.off[f.side as usize].len(),
                    p => self.men.pts[index(v, f.side, p)].len(),
                };
                self.men.put(v, f.side, f.to, f.id);
                self.flights.remove(k);
                let pan = (at[0] / self.table.sheet[0] * 2.0 - 1.0) as f32;
                self.sound.hit(Hit::Clack {
                    vel: if f.hop { 0.8 } else { 0.65 },
                    pan,
                    pile: pile.min(9) as u8,
                });
                self.dirty = true;
            } else {
                k += 1;
            }
        }
    }

    fn hear_knocks(&mut self) {
        let w = self.table.sheet[0].max(1.0) as f32;
        for k in self.knocks.drain(..) {
            let (kind, speed, x) = match k {
                Knock::Floor { speed, x } => (0, speed, x),
                Knock::Wall { speed, x } => (1, speed, x),
                Knock::Die { speed, x } => (2, speed, x),
            };
            self.sound.hit(Hit::Knock {
                kind,
                vel: (speed / 900.0).clamp(0.05, 1.0),
                pan: x / w * 2.0 - 1.0,
            });
        }
    }

    /// The table, one frame on.
    pub(crate) fn step_table(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.matched.update(t);
        let _ = self.matched.take_events();
        let moving = self.dice.iter().any(|d| d.moving);
        if moving {
            let size = self.die_size();
            let mut r = self.rng;
            let mut pick = || {
                r ^= r << 13;
                r ^= r >> 7;
                r ^= r << 17;
                (r % 6) as u8 + 1
            };
            if matches!(self.show, Show::Opening { .. }) {
                // the opening: each side throws one die into its own field
                for (k, d) in self.dice.iter_mut().enumerate() {
                    let rect = self.table.dice_rect(k as u8);
                    dice::run(
                        std::slice::from_mut(d),
                        rect,
                        size,
                        dt,
                        &mut pick,
                        &mut self.knocks,
                    );
                }
            } else {
                let rect = self.table.dice_rect(self.game.side);
                dice::run(&mut self.dice, rect, size, dt, &mut pick, &mut self.knocks);
            }
            self.rng = r;
            self.hear_knocks();
            self.dirty = true;
        }
        self.land();
        if !self.flights.is_empty() || self.held.is_some() {
            self.dirty = true;
        }
        self.think_some();
        self.flow(ctx, t);
        let drone = match self.show {
            Show::End { .. } => 0.0,
            _ => 1.0,
        };
        self.light(dt);
        self.slide *= (-dt * 8.0).exp();
        self.sound.set(drone, self.slide as f32);
    }

    /// The lamp swings over the side to move (both while they throw for who starts; the winner at the end).
    fn light(&mut self, dt: f64) {
        let to = match (self.show, self.game.phase) {
            (Show::Opening { .. }, _) => [0.5, 0.5],
            (_, Phase::Over { winner, .. }) => [f64::from(winner == 0), f64::from(winner == 1)],
            _ => [
                f64::from(self.game.side == 0),
                f64::from(self.game.side == 1),
            ],
        };
        let k = if self.still {
            1.0
        } else {
            1.0 - (-dt * 10.0).exp()
        };
        for s in 0..2 {
            self.glow[s] += (to[s] - self.glow[s]) * k;
        }
    }

    fn flow(&mut self, ctx: &mut Ctx, t: f64) {
        match self.show {
            Show::Opening { at, thrown } => self.opening(t, at, thrown),
            Show::Wait { at } => self.waiting(t, at),
            Show::Rolling => {
                if self.dice.iter().all(|d| !d.moving) {
                    if let Some(tn) = &self.game.turn {
                        self.sound.hit(Hit::Call { dice: tn.dice });
                    }
                    self.show = Show::Play { at: t };
                    self.mark_used();
                }
            }
            Show::Play { at } => self.playing(ctx, t, at),
            Show::End { at, shut } => self.ending(ctx, t, at, shut),
        }
    }

    /// The dice slide over to the thrower, and the toy throws when it is its turn.
    fn waiting(&mut self, t: f64, at: f64) {
        let s = self.game.side;
        let rect = self.table.dice_rect(s);
        for k in 0..2 {
            let goal = self.table.dice_rest(s, k);
            let d = &mut self.dice[k];
            if !d.moving {
                // gathered up from the other tray and set down in the thrower's (never slid over the
                // hinge); slid to its place within its own
                let a = if within(d.at, rect) { 0.18 } else { 1.0 };
                d.at = [
                    d.at[0] + (goal[0] - d.at[0]) * a,
                    d.at[1] + (goal[1] - d.at[1]) * a,
                ];
                d.used = false;
                if (d.at[0] - goal[0]).abs() > 0.3 || (d.at[1] - goal[1]).abs() > 0.3 {
                    self.dirty = true;
                }
            }
        }
        if self.toy_plays(s) {
            let wait = if self.humans.iter().any(|&h| h) {
                0.7
            } else {
                0.5
            };
            if t >= at + wait && self.flights.is_empty() {
                let up = if s == 0 { -1.0 } else { 1.0 };
                let vx = -up * (260.0 + self.rand() * 380.0);
                let vy = up * (240.0 + self.rand() * 320.0);
                self.throw_dice([vx, vy]);
            }
        } else if t - self.last_touch[s as usize] > 60.0 && t - at > 60.0 {
            // a person gone from the table: the toy takes the seat again
            self.humans[s as usize] = false;
        }
    }

    fn opening(&mut self, t: f64, at: f64, thrown: bool) {
        if !thrown {
            for k in 0..2 {
                let goal = self.table.dice_rest(k as u8, k);
                let a = if within(self.dice[k].at, self.table.dice_rect(k as u8)) {
                    0.2
                } else {
                    1.0
                };
                let d = &mut self.dice[k];
                d.at = [
                    d.at[0] + (goal[0] - d.at[0]) * a,
                    d.at[1] + (goal[1] - d.at[1]) * a,
                ];
                d.used = false;
            }
            self.dirty = true;
            if t >= at {
                for k in 0..2 {
                    let v = self.die();
                    let up = if k == 0 { -1.0 } else { 1.0 };
                    let vx = -up * (200.0 + self.rand() * 300.0);
                    let vy = up * (220.0 + self.rand() * 200.0);
                    let spin = (self.rand() - 0.5) * 20.0;
                    self.dice[k].throw([vx, vy], v, spin);
                }
                self.show = Show::Opening { at, thrown: true };
            }
            return;
        }
        if self.dice.iter().any(|d| d.moving) {
            return;
        }
        let (w, b) = (self.dice[0].value, self.dice[1].value);
        self.rules_now();
        self.game.opening(w, b);
        if w == b {
            self.sound.hit(Hit::Doli {
                low: false,
                vel: 0.6,
            });
            self.show = Show::Opening {
                at: t + 0.9,
                thrown: false,
            };
            return;
        }
        self.sound.hit(Hit::Call { dice: [w, b] });
        self.show = Show::Play { at: t };
        self.start_thinking();
    }

    fn playing(&mut self, ctx: &mut Ctx, t: f64, at: f64) {
        if let Phase::Over { winner, points } = self.game.phase {
            if self.flights.is_empty() {
                self.won(ctx, t, winner, points);
            }
            return;
        }
        if !self.flights.is_empty() {
            return;
        }
        let s = self.game.side;
        let done = self.game.turn_done();
        if done && t > at + 0.45 && self.held.is_none() && self.chosen.is_none() {
            if self.game.end_turn() {
                self.think = None;
                self.plan.clear();
                self.show = Show::Wait { at: t };
            }
            return;
        }
        if self.toy_plays(s) && !done {
            if self.think.is_none() && self.plan.is_empty() {
                self.plan_on(t, at);
                return;
            }
            if t >= self.next_step {
                if let Some(st) = self.plan.pop() {
                    if !self.make_step(st, None) {
                        // (the board changed under the plan: think again)
                        self.plan.clear();
                        self.start_thinking();
                    }
                    let gap = if self.humans.iter().any(|&h| h) {
                        STEP_GAP
                    } else {
                        STEP_GAP * 0.8
                    };
                    self.next_step = t + gap;
                }
            }
        }
    }

    /// The toy's plan ran out (or failed) with the turn not done. Before a step is made it thinks over the
    /// whole throw; once some are made (the engine plans only whole throws), it ends the turn where it may
    /// ("Use both dice" off) or plays on one legal step at a time, which can always be finished.
    fn plan_on(&mut self, t: f64, at: f64) {
        let begun = self
            .game
            .turn
            .as_ref()
            .is_some_and(|tn| !tn.steps.is_empty());
        if !begun {
            self.start_thinking();
        } else if self.game.may_end() {
            if t > at + 0.45 && self.game.end_turn() {
                self.show = Show::Wait { at: t };
            }
        } else if let Some(st) = self.game.legal().into_iter().next() {
            self.plan.push(st);
        }
    }

    /// A switch turned: the variant begins a new game at once; the others hold from the next throw.
    pub(crate) fn switch(&mut self, i: usize, on: bool) {
        match i {
            0 => {
                let v = if on { Variant::Short } else { Variant::Long };
                if v != self.rules.variant {
                    self.rules.variant = v;
                    self.afresh(self.t);
                }
            }
            1 => self.rules.doubles_four = on,
            2 => self.rules.hitting = on,
            3 => self.rules.six_block = on,
            4 => self.rules.forced = on,
            _ => {}
        }
    }
}
