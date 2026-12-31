//! A beetle and its ball, and what a beetle does in a step: shape, dance, roll, run, wrestle, lie dazed.

use crate::game::{
    angle_to, dir, dist, turn, Game, Wrestle, ASTRAY, BALL_R, DANCE_S, DAZE_S, HAZY, LOST, OUTWARD,
    PILE_R, ROLL, RUN, TAP_PUSH, TURN, WRESTLE_S,
};

/// A ball of dung.
#[derive(Clone, Copy, Debug)]
pub struct Ball {
    pub p: [f64; 2],
    pub r: f64,
    /// The beetle rolling it (None: loose).
    pub roller: Option<usize>,
    /// A loose ball's roll (points a second).
    pub v: [f64; 2],
    /// How far it has turned (radians), and the way it last rolled.
    pub spin: f64,
    pub way: f64,
    /// It reached its edge and is going down the burrow.
    pub home: bool,
}

impl Ball {
    pub fn new(p: [f64; 2], r: f64, roller: Option<usize>) -> Ball {
        Ball {
            p,
            r,
            roller,
            v: [0.0, 0.0],
            spin: 0.0,
            way: 0.0,
            home: false,
        }
    }

    /// Kept on the screen (a ball that meets the side rolls along it).
    pub fn clamp(&mut self, w: f64, h: f64) -> bool {
        let m = self.r + 2.0;
        let q = [
            self.p[0].clamp(m, (w - m).max(m)),
            self.p[1].clamp(m, (h - m).max(m)),
        ];
        let hit = q != self.p;
        self.p = q;
        hit
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    /// At the pile, patting a ball into shape.
    Shaping,
    /// On top of its ball, turning, taking a bearing.
    Dancing { left: f64 },
    /// Rolling its ball backwards.
    Rolling,
    /// No ball: running for one.
    Running,
    /// Wrestling for a ball.
    Wrestling,
    /// Thrown off: lying dazed.
    Stunned { left: f64 },
    /// Its ball is home.
    Home,
}

#[derive(Clone, Copy, Debug)]
pub struct Beetle {
    /// Its body's middle (points), the way its head points, its legs' phase, its dance's turn.
    pub p: [f64; 2],
    pub facing: f64,
    pub gait: f64,
    pub spin: f64,
    /// The way it means to go, the way it drifts from it (its compass's error) and the way it goes.
    pub bearing: f64,
    pub err: f64,
    pub heading: f64,
    pub ball: Option<usize>,
    pub doing: Doing,
    /// Where its player's finger is (None: let it roll by the stars).
    pub finger: Option<[f64; 2]>,
    /// A person plays it (else the veld plays it), and seconds since their last touch.
    pub human: bool,
    pub idle: f64,
    /// Its player's finger lifted: seconds it still rolls on by itself, before it stops and dances on its
    /// ball, waiting for them.
    pub coast: f64,
    /// Where the veld's own player is heading it, and when it next looks again.
    pub aim: Option<[f64; 2]>,
    pub think: f64,
    /// The veld's player's next tap in a wrestle (seconds).
    pub next_tap: f64,
    /// The veld's player goes for the other's ball this round whenever it is near.
    pub raider: bool,
    /// It has left its own ball to steal the other's.
    pub raid: bool,
    /// Raids the veld's player has left this round.
    pub raids: u8,
    /// Playing gently, the veld's player's last dance took no bearing for home: it rolls the way it
    /// happened to face until it next dances.
    pub astray: bool,
}

impl Default for Beetle {
    fn default() -> Beetle {
        Beetle {
            p: [0.0, 0.0],
            facing: 0.0,
            gait: 0.0,
            spin: 0.0,
            bearing: 0.0,
            err: 0.0,
            heading: 0.0,
            ball: None,
            doing: Doing::Running,
            finger: None,
            human: false,
            idle: 0.0,
            coast: 0.0,
            aim: None,
            think: 0.0,
            next_tap: 0.2,
            raider: false,
            raid: false,
            raids: 1,
            astray: false,
        }
    }
}

/// A beetle is drawn a little larger than life against its ball, to be read across a phone.
pub const BODY: f64 = 1.25;

impl Beetle {
    /// Where it is drawn: its middle (shaken in a wrestle by `jig`), the way it faces and its left
    /// (points). On top of its ball (dancing, or `dancing` on after a win) it faces the way it turns.
    pub fn frame(&self, jig: f64, dancing: bool) -> ([f64; 2], [f64; 2], [f64; 2]) {
        let on_top = matches!(self.doing, Doing::Dancing { .. }) || dancing;
        let face = if on_top { self.spin } else { self.facing };
        let a = dir(face);
        let n = [-a[1], a[0]];
        ([self.p[0] + n[0] * jig, self.p[1] + n[1] * jig], a, n)
    }

    /// How far a wrestle shakes it from side to side (points).
    pub fn jig(&self, u: f64) -> f64 {
        if self.doing == Doing::Wrestling {
            (self.gait * 3.1).sin() * 1.2 * u
        } else {
            0.0
        }
    }

    /// Its six legs, each hip, knee and foot (points), stepping in a tripod gait.
    pub fn legs(&self, u: f64, jig: f64, dancing: bool) -> [[[f64; 2]; 3]; 6] {
        let (c, a, n) = self.frame(jig, dancing);
        let u = u * BODY;
        let at = |f: f64, s: f64| {
            [
                c[0] + a[0] * f * u + n[0] * s * u,
                c[1] + a[1] * f * u + n[1] * s * u,
            ]
        };
        let mut out = [[[0.0; 2]; 3]; 6];
        for (si, side) in [-1.0f64, 1.0].into_iter().enumerate() {
            for (j, (fx, reach)) in [(3.2, 1.0), (0.6, 0.0), (-1.8, -1.0)].iter().enumerate() {
                let half = if side > 0.0 {
                    std::f64::consts::PI
                } else {
                    0.0
                };
                let step = (self.gait + j as f64 * 2.1 + half).sin();
                out[si * 3 + j] = [
                    at(*fx, side * 2.6),
                    at(fx + reach * 3.0 + step * 1.4, side * 6.6),
                    at(fx + reach * 6.5 + step * 2.2, side * (8.5 - reach.abs())),
                ];
            }
        }
        out
    }

    /// Behind its ball as it rolls it: hind legs up on the ball, head down, facing back the way it pushes.
    pub fn place_behind(&mut self, b: &Ball, u: f64) {
        let d = dir(self.heading);
        let back = b.r + 8.0 * u;
        self.p = [b.p[0] - d[0] * back, b.p[1] - d[1] * back];
        self.facing = self.heading + std::f64::consts::PI;
    }

    /// Where it steers: its player's finger, else the veld's player's aim.
    pub fn target(&self) -> Option<[f64; 2]> {
        // (on a raid it runs for the other's ball, whoever steers)
        if self.human && !self.raid {
            self.finger
        } else {
            self.aim
        }
    }
}

impl Game {
    pub fn step_beetle(&mut self, i: usize, dt: f64) {
        self.think(i, dt);
        match self.beetles[i].doing {
            Doing::Shaping => self.beetles[i].gait += dt * 6.0,
            Doing::Dancing { left } => self.dancing(i, left, dt),
            Doing::Rolling => self.rolling(i, dt),
            Doing::Running => self.running(i, dt),
            Doing::Wrestling => self.beetles[i].gait += dt * 14.0,
            Doing::Stunned { left } => {
                let b = &mut self.beetles[i];
                b.spin += dt * 2.0;
                b.doing = if left > dt {
                    Doing::Stunned { left: left - dt }
                } else {
                    Doing::Running
                };
            }
            Doing::Home => {}
        }
    }

    fn dancing(&mut self, i: usize, left: f64, dt: f64) {
        let ball = self.beetles[i]
            .ball
            .and_then(|k| self.balls.get(k))
            .copied();
        let b = &mut self.beetles[i];
        b.spin += dt * 9.0;
        b.gait += dt * 12.0;
        if let Some(ball) = ball {
            // up on top of the ball
            b.p = ball.p;
        }
        if left > dt {
            b.doing = Doing::Dancing { left: left - dt };
            return;
        }
        if b.human && b.finger.is_none() && b.coast <= 0.0 && ball.is_some() {
            // its player has let go: it dances on, waiting for them
            b.doing = Doing::Dancing { left: DANCE_S };
            return;
        }
        // the dance's reading of the sky: true under the Milky Way, a guess under cloud
        let readable = self.sky_readable();
        let e = self.gauss();
        let b = &mut self.beetles[i];
        b.err = if readable { e * 0.06 } else { e * 0.8 };
        b.err = turn(0.0, b.err);
        let from = ball.map(|x| x.p).unwrap_or(b.p);
        // the veld's player takes its bearing for home; a player's beetle rolling on by itself keeps the
        // bearing it was steered to
        let human = b.human;
        let to = b
            .target()
            .or_else(|| ball.filter(|_| !human).map(|_| self.home_of(i, from)));
        if let Some(t) = to {
            self.beetles[i].bearing = angle_to(from, t);
        }
        // playing gently, the veld's player's dance as often as not takes a bearing any way from the pile
        self.beetles[i].astray = false;
        if self.weak && !human && ball.is_some() && self.rand() < ASTRAY {
            let out = angle_to(self.middle(), from) + (self.rand() - 0.5) * 2.0 * OUTWARD;
            let b = &mut self.beetles[i];
            b.astray = true;
            b.aim = None;
            b.bearing = out;
        }
        let b = &mut self.beetles[i];
        b.heading = b.bearing + b.err;
        self.bearings[i] = crate::game::Bearing {
            p: ball.map(|x| x.p).unwrap_or(b.p),
            angle: b.heading,
            age: 0.0,
        };
        let b = &mut self.beetles[i];
        b.doing = if ball.is_some() {
            Doing::Rolling
        } else {
            Doing::Running
        };
        if let Some(ball) = ball {
            b.place_behind(&ball, self.u);
        }
    }

    /// This step's turn: the compass's drift knocks the heading about, and the beetle turns it back toward
    /// where it is steered, or, left alone, toward the bearing it took in its dance. It can hold a line only
    /// while it sees the Milky Way and has danced to take its bearing from it: otherwise it turns slowly
    /// and, left alone, not back at all, and wanders.
    fn steer(&mut self, i: usize, from: [f64; 2], dt: f64) {
        let drift = self.drift() * dt.sqrt() * self.gauss();
        let holds = self.holds();
        let near = 14.0 * self.u;
        let m = self.middle();
        let clamp = self.beetles[i].ball.is_some() && self.outward(i, from);
        let b = &mut self.beetles[i];
        b.heading = turn(0.0, b.heading + drift);
        let rate = if holds { TURN } else { TURN * HAZY };
        match b.target() {
            Some(t) if dist(from, t) > near => {
                b.bearing = angle_to(from, t);
                if clamp {
                    // a ball is rolled away from the pile, never back to it: steered back toward it, the
                    // beetle turns only as far as across
                    let out = angle_to(m, from);
                    let off = turn(out, b.bearing).clamp(-OUTWARD, OUTWARD);
                    b.bearing = out + off;
                }
                b.heading += turn(b.heading, b.bearing).clamp(-rate * dt, rate * dt);
            }
            Some(_) => {}
            None if holds => b.heading += turn(b.heading, b.bearing).clamp(-rate * dt, rate * dt),
            None => {}
        }
        b.err = turn(b.bearing, b.heading);
    }

    fn rolling(&mut self, i: usize, dt: f64) {
        let Some(k) = self.beetles[i].ball else {
            self.beetles[i].doing = Doing::Running;
            return;
        };
        let from = self.balls[k].p;
        if self.raiding(i, k) {
            return;
        }
        let b = &mut self.beetles[i];
        if b.human && b.finger.is_none() {
            b.coast -= dt;
            if b.coast <= 0.0 {
                // let go long enough: it stops on its ball to dance, and waits
                b.doing = Doing::Dancing { left: DANCE_S };
                self.heard.dance[i] += 1;
                return;
            }
        }
        self.steer(i, from, dt);
        let h = self.beetles[i].heading;
        let d = dir(h);
        let step = ROLL * self.u * dt;
        let (w, hh) = (self.size[0], self.size[1]);
        let ball = &mut self.balls[k];
        ball.p = [ball.p[0] + d[0] * step, ball.p[1] + d[1] * step];
        let hit = ball.clamp(w, hh);
        ball.spin += step / ball.r.max(1e-3);
        ball.way = h;
        let ball = *ball;
        if self.trails.len() < crate::game::TRAILS {
            self.trails.push((from, ball.p, ball.r * 0.24));
        }
        self.record(i, ball.p);
        let b = &mut self.beetles[i];
        b.gait += dt * 10.0;
        b.place_behind(&ball, self.u);
        // lost its line (it sees it has drifted far, which it can only under the stars, or the ball met the
        // screen's side): it stops to dance
        let sees = self.sky_readable();
        let b = &mut self.beetles[i];
        if hit || (sees && b.target().is_none() && b.err.abs() > LOST) {
            if hit {
                // it turns along the side it met
                b.err = 0.0;
                let w = [ball.p[0] - from[0], ball.p[1] - from[1]];
                if w[0].hypot(w[1]) > 1e-6 {
                    b.bearing = w[1].atan2(w[0]);
                } else {
                    b.bearing += std::f64::consts::PI;
                }
            }
            if self.on[crate::game::DANCE] {
                self.start_dance(i);
            }
        }
    }

    /// Steered onto the other's ball (a finger on it, or the veld's player's raid), a beetle leaves its own
    /// ball where it is and runs to steal the other's. True if it left.
    fn raiding(&mut self, i: usize, k: usize) -> bool {
        let r = 1 - i;
        if !self.on[crate::game::STEAL] || self.cooldown > 0.0 {
            return false;
        }
        let Some(rk) = self.beetles[r].ball else {
            return false;
        };
        let Some(rb) = self.balls.get(rk).copied() else {
            return false;
        };
        let b = &self.beetles[i];
        let on_it = match (b.human, b.target()) {
            (true, Some(t)) => dist(t, rb.p) < rb.r + 30.0 * self.u,
            (false, _) => b.raid,
            _ => false,
        };
        if !on_it {
            return false;
        }
        self.balls[k].roller = None;
        let b = &mut self.beetles[i];
        b.ball = None;
        b.raid = true;
        b.doing = Doing::Running;
        b.bearing = angle_to(b.p, rb.p);
        b.heading = b.bearing;
        self.heard.took += 1;
        true
    }

    fn running(&mut self, i: usize, dt: f64) {
        let from = self.beetles[i].p;
        // a raid runs for the other's ball while there is one to steal
        let raid_on = self.beetles[i].raid
            && self.beetles[1 - i].ball.is_some()
            && matches!(
                self.beetles[1 - i].doing,
                Doing::Rolling | Doing::Dancing { .. }
            );
        if !raid_on {
            self.beetles[i].raid = false;
        }
        if raid_on {
            let rk = self.beetles[1 - i].ball.unwrap_or(0);
            if let Some(rb) = self.balls.get(rk) {
                self.beetles[i].aim = Some(rb.p);
            }
        }
        if self.beetles[i].target().is_none() {
            let t = self.fetch(i);
            self.beetles[i].bearing = angle_to(from, t);
        }
        self.steer(i, from, dt);
        let b = &mut self.beetles[i];
        let d = dir(b.heading);
        let step = RUN * self.u * dt;
        let m = 8.0 * self.u;
        b.p = [
            (b.p[0] + d[0] * step).clamp(m, (self.size[0] - m).max(m)),
            (b.p[1] + d[1] * step).clamp(m, (self.size[1] - m).max(m)),
        ];
        b.facing = b.heading;
        b.gait += dt * 16.0;
        let p = b.p;
        // a loose ball under it is its own now (not on a raid: it has just left one)
        let found = if raid_on {
            None
        } else {
            self.balls
                .iter()
                .position(|x| x.roller.is_none() && !x.home && dist(x.p, p) < x.r + 7.0 * self.u)
        };
        if let Some(k) = found {
            self.balls[k].roller = Some(i);
            self.balls[k].v = [0.0, 0.0];
            self.beetles[i].ball = Some(k);
            self.heard.took += 1;
            self.start_dance(i);
            return;
        }
        // at the pile it makes another
        if !raid_on && dist(p, self.middle()) < (PILE_R + 6.0) * self.u {
            self.new_ball(i);
            if self.beetles[i].ball.is_some() {
                self.start_dance(i);
            }
        }
    }

    /// Where a beetle with no ball runs when no one steers it: its nearest loose ball, or the pile.
    pub fn fetch(&self, i: usize) -> [f64; 2] {
        let p = self.beetles[i].p;
        self.balls
            .iter()
            .filter(|b| b.roller.is_none() && !b.home)
            .map(|b| b.p)
            .min_by(|a, b| dist(*a, p).total_cmp(&dist(*b, p)))
            .unwrap_or_else(|| self.middle())
    }

    fn free(&self, i: usize) -> bool {
        matches!(
            self.beetles[i].doing,
            Doing::Rolling | Doing::Running | Doing::Dancing { .. }
        )
    }

    /// Two beetles that meet wrestle for a ball: the one with no ball for the other's; both with balls,
    /// over whichever they met at.
    pub fn meet(&mut self) {
        if !(self.free(0) && self.free(1)) {
            return;
        }
        let u = self.u;
        let near = |a: [f64; 2], b: [f64; 2], r: f64| dist(a, b) < r;
        let (b0, b1) = (self.beetles[0], self.beetles[1]);
        let ball = |k: Option<usize>| k.and_then(|k| self.balls.get(k).map(|b| (k, *b)));
        let (k0, k1) = (ball(b0.ball), ball(b1.ball));
        let mut fought = None;
        if let Some((k, b)) = k1 {
            if near(b0.p, b.p, b.r + 10.0 * u)
                || k0.is_some_and(|(_, a)| near(a.p, b.p, a.r + b.r + 1.0 * u))
            {
                fought = Some(k);
            }
        }
        if fought.is_none() {
            if let Some((k, b)) = k0 {
                if near(b1.p, b.p, b.r + 10.0 * u) {
                    fought = Some(k);
                }
            }
        }
        if fought.is_none() && near(b0.p, b1.p, 16.0 * u) {
            fought = k0.or(k1).map(|(k, _)| k);
        }
        let Some(k) = fought else {
            return;
        };
        self.wrestle = Some(Wrestle {
            ball: k,
            push: 0.0,
            t: 0.0,
        });
        self.balls[k].v = [0.0, 0.0];
        let bp = self.balls[k].p;
        for i in 0..2 {
            let b = &mut self.beetles[i];
            b.doing = Doing::Wrestling;
            // both up on the ball fought over, one each side
            let a = angle_to(bp, b.p);
            let r = self.balls[k].r + 5.0 * u;
            b.p = [bp[0] + a.cos() * r, bp[1] + a.sin() * r];
            b.facing = a + std::f64::consts::PI;
            b.next_tap = 0.15 + 0.1 * i as f64;
        }
    }

    /// A tap from seat `i`: a push in a wrestle (true if it was one).
    pub fn tap(&mut self, i: usize) -> bool {
        let Some(w) = self.wrestle.as_mut() else {
            return false;
        };
        w.push += if i == 0 { TAP_PUSH } else { -TAP_PUSH };
        let k = w.ball;
        self.heard.clack[i] += 1;
        // each heave hauls the ball, and both on it, a little toward the one heaving
        if let Some(b) = self.balls.get(k).copied() {
            let a = angle_to(b.p, self.beetles[i].p);
            let s = 2.2 * self.u;
            let d = [a.cos() * s, a.sin() * s];
            let (w, h) = (self.size[0], self.size[1]);
            let ball = &mut self.balls[k];
            ball.p = [ball.p[0] + d[0], ball.p[1] + d[1]];
            ball.clamp(w, h);
            ball.spin += 0.4;
            for x in self.beetles.iter_mut() {
                x.p = [x.p[0] + d[0], x.p[1] + d[1]];
                x.gait += 0.8;
            }
        }
        true
    }

    pub fn wrestling(&mut self, dt: f64) {
        for i in 0..2 {
            if self.beetles[i].human {
                continue;
            }
            self.beetles[i].next_tap -= dt;
            if self.beetles[i].next_tap <= 0.0 {
                let rate = if self.weak { 3.4 } else { 4.6 };
                self.beetles[i].next_tap = 1.0 / (rate + 2.0 * self.rand());
                self.tap(i);
            }
        }
        let Some(mut w) = self.wrestle else {
            return;
        };
        w.t += dt;
        self.wrestle = Some(w);
        if w.push.abs() < 1.0 && w.t < WRESTLE_S {
            return;
        }
        let winner = if w.push > 0.0 {
            0
        } else if w.push < 0.0 {
            1
        } else {
            // even at the end: the ball stays with whoever was rolling it
            self.balls.get(w.ball).and_then(|b| b.roller).unwrap_or(0)
        };
        self.settle(w.ball, winner);
    }

    /// The wrestle is won: the winner rolls on (with the ball fought over if it had none); the loser is
    /// thrown off and its ball knocked loose.
    fn settle(&mut self, k: usize, w: usize) {
        let l = 1 - w;
        self.wrestle = None;
        self.beetles[0].raid = false;
        self.beetles[1].raid = false;
        self.cooldown = 2.5;
        self.heard.flung += 1;
        let u = self.u;
        if self.beetles[w].ball.is_none() {
            if let Some(b) = self.balls.get_mut(k) {
                b.roller = Some(w);
            }
            self.beetles[w].ball = Some(k);
            self.beetles[l].ball = None;
        }
        if let Some(lk) = self.beetles[l].ball.take() {
            // knocked toward the middle, away from its own edge
            let up = self.seats.seat(l).edge.up();
            let a = up[1].atan2(up[0]) + (self.rand() - 0.5) * 1.4;
            let b = &mut self.balls[lk];
            b.roller = None;
            b.v = [a.cos() * 190.0 * u, a.sin() * 190.0 * u];
            self.heard.knock += 1;
        }
        let ball = self.beetles[w]
            .ball
            .and_then(|k| self.balls.get(k))
            .copied();
        let loser = &mut self.beetles[l];
        let from = ball.map(|b| b.p).unwrap_or(loser.p);
        let a = angle_to(from, loser.p);
        let r = BALL_R * u + 30.0 * u;
        loser.p = [from[0] + a.cos() * r, from[1] + a.sin() * r];
        loser.doing = Doing::Stunned { left: DAZE_S };
        loser.finger = loser.finger.filter(|_| loser.human);
        let (wd, h) = (self.size[0], self.size[1]);
        let m = 8.0 * u;
        loser.p = [
            loser.p[0].clamp(m, (wd - m).max(m)),
            loser.p[1].clamp(m, (h - m).max(m)),
        ];
        if ball.is_some() {
            self.start_dance(w);
        } else {
            self.beetles[w].doing = Doing::Running;
        }
    }
}
