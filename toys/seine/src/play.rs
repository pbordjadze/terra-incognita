//! One phone's side of the haul, apart from its picture and sound: its game, its own pulls, the friends'
//! pulls as they arrive, and the line to them (`toy_kit::together::Line`), moved one frame on by `step`.
//! The toy's `update` calls it, and so do the tests that put two phones on one relay (`tests/together.rs`),
//! so what they prove is what plays.
//!
//! Everything shared runs on one clock, the keeper's (alone, or the lowest seat here): `now` is this phone's
//! time plus an offset, which a follower takes from the keeper's words. The game steps on that clock's
//! fixed grid (`game::STEP`) on every phone; the keeper alone counts the beats, sends what it counted ahead
//! of when it is seen, and its whole game a few times a second, which a follower takes and runs on to its
//! own now. Who holds the ropes and every pull's mark are in the keeper's game, so both phones show the
//! same figures doing the same things in the same frames.

use crate::game::{self, Game, Mark, Phase, Pull, Pulls, Rules, SEATS, STEP};
use crate::net::Msg;
use toy_kit::together::{Line, News, State};

/// How often the keeper sends the haul (s, shared clock).
const STATE_EVERY: f64 = 0.25;
/// What a follower adds to the keeper's clock for the time its message took (s, a guess at the line's lag).
const LAG: f64 = 0.1;
/// The most steps run in one frame (a phone asleep for long starts again from now).
const MOST_STEPS: usize = 240;

/// What happened this update, for the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    /// a player took a place on the ropes, or gave it back (a seat)
    Came(u8),
    Went(u8),
    /// we are in a room now, or alone again
    Joined,
    Alone,
    /// a pull: whose, what it was worth (None: hauled when there was nothing to haul) and whether it was ours
    Pull {
        seat: u8,
        pull: Option<Pull>,
        mine: bool,
    },
    /// the haul moved on to this phase
    Phase(Phase),
}

pub struct Play {
    pub game: Game,
    pub rules: Rules,
    pulls: Pulls,
    /// my seat (0 alone) and the seats hauling (mine too)
    pub me: u8,
    pub here: Vec<u8>,
    /// the beat I last pulled for (a second in one beat is slack)
    my_beat: Option<(u32, i32)>,
    /// the shared clock less this phone's (s)
    off: f64,
    synced: bool,
    /// the quickest answer to my asking the time lately (s, there and back), and when I last asked
    best_rtt: f64,
    asked: f64,
    started: bool,
    state_sent: f64,
    /// marks shown at once (my own, and friends' as their pulls arrive), kept until the keeper's game has
    /// them
    mine: Vec<Mark>,
    /// what was shown last frame: who held the ropes, the phase and net
    was: ([bool; SEATS], Phase, u32),
    /// this phone has just left the room (its friends are left on their beach, not seen leaving it)
    left: bool,
    pub evs: Vec<Ev>,
}

impl Default for Play {
    fn default() -> Play {
        Play::new()
    }
}

impl Play {
    pub fn new() -> Play {
        let game = Game::opening();
        let was = (game.w.map(|s| s.on), game.ph, game.n);
        Play {
            game,
            rules: Rules::default(),
            pulls: Pulls::default(),
            me: 0,
            here: vec![0],
            my_beat: None,
            off: 0.0,
            synced: false,
            best_rtt: f64::INFINITY,
            asked: -10.0,
            started: false,
            state_sent: -10.0,
            mine: Vec::with_capacity(4),
            was,
            left: false,
            evs: Vec::with_capacity(16),
        }
    }

    /// The shared clock now, from this phone's `t`.
    pub fn now(&self, t: f64) -> f64 {
        t + self.off
    }

    /// A finger hauls at this phone's time `t`: my pull, judged by the shared clock, counted here (keeper)
    /// or sent to the keeper; its mark shown at once.
    pub fn pull(&mut self, line: &mut Line, t: f64) -> Option<Pull> {
        let now = self.now(t);
        let g = &self.game;
        let pull = (g.ph == Phase::Haul).then(|| {
            let (k, off) = game::nearest(g.c);
            let again = self.my_beat == Some((g.n, k));
            self.my_beat = Some((g.n, k));
            let p = if again { Pull::Slack } else { game::judge(off) };
            (k, p)
        });
        let q = pull.map_or(3, |(_, p)| p.code());
        if let Some((k, p)) = pull {
            if line.keeper() {
                self.pulls.add(k, self.me, p.worth());
            }
        }
        if line.with_friends() {
            line.send(
                Msg::Pull {
                    n: self.game.n,
                    b: pull.map_or(0, |(k, _)| k.max(0)),
                    q,
                    t: now,
                }
                .text(),
            );
        }
        self.game.mark(self.me, q, now);
        if line.keeper() {
            // the friends see it as soon as the line can carry it
            self.state_sent = -10.0;
        } else {
            self.keep_mark(Mark {
                s: self.me,
                q,
                t: now,
            });
        }
        let pull = pull.map(|(_, p)| p);
        self.evs.push(Ev::Pull {
            seat: self.me,
            pull,
            mine: true,
        });
        pull
    }

    /// A switch turned on this phone: the room's rules, kept by the keeper.
    pub fn set_rules(&mut self, line: &mut Line, r: Rules) {
        self.rules = r;
        self.game.rt = r.in_time;
        self.game.re = r.even;
        if line.with_friends() && !line.keeper() {
            line.send(
                Msg::Rules {
                    t: r.in_time,
                    e: r.even,
                }
                .text(),
            );
        }
    }

    /// The seats hauling, from the line (alone: just mine).
    fn seats(&mut self, line: &Line) {
        self.me = line.me().unwrap_or(self.me).min(SEATS as u8 - 1);
        self.here.clear();
        if line.with_friends() {
            self.here.extend(
                line.here()
                    .iter()
                    .copied()
                    .filter(|s| usize::from(*s) < SEATS),
            );
        }
        if !self.here.contains(&self.me) {
            self.here.push(self.me);
        }
    }

    fn news(&mut self, line: &mut Line) {
        for n in line.take_news() {
            match n {
                News::Joined(_) => {
                    self.synced = false;
                    self.best_rtt = f64::INFINITY;
                    self.evs.push(Ev::Joined);
                }
                News::Parted => {
                    // a leave asked here, not a line lost (which tries the room again)
                    self.left = line.state() == State::Alone;
                    self.evs.push(Ev::Alone);
                }
                News::Came(_) | News::Went(_) => {}
            }
        }
    }

    fn inbox(&mut self, line: &mut Line, t: f64) {
        let keeper_seat = line.here().first().copied();
        for m in line.take() {
            let Some(msg) = Msg::read(&m.text) else {
                continue;
            };
            match msg {
                Msg::State { g } => {
                    if Some(m.from) == keeper_seat && m.from != self.me && !line.keeper() {
                        self.adopt(g, t);
                    }
                }
                Msg::Ask { s, t: asked } => {
                    if line.keeper() && s == m.from {
                        let k = self.now(t);
                        line.send(Msg::Echo { s, t: asked, c: k }.text());
                    }
                }
                Msg::Echo { s, t: asked, c: k } => {
                    if s == self.me && Some(m.from) == keeper_seat && !line.keeper() {
                        self.echoed(asked, k, t);
                    }
                }
                Msg::Rules { t: on, e } => {
                    if line.keeper() {
                        self.rules = Rules {
                            in_time: on,
                            even: e,
                        };
                    }
                }
                Msg::Pull { n, b, q, t: at } => self.heard(line, m.from, (n, b, q, at), t),
            }
        }
    }

    /// A friend's pull as it arrives: counted by the keeper, its mark shown at once, its voice heard.
    fn heard(&mut self, line: &Line, from: u8, (n, b, q, at): (u32, i32, u8, f64), t: f64) {
        if usize::from(from) >= SEATS || from == self.me {
            return;
        }
        let now = self.now(t);
        let pull = Pull::of(q).filter(|_| n == self.game.n);
        if line.keeper() {
            if let Some(p) = pull {
                if b > self.game.b && self.game.ph == Phase::Haul {
                    self.pulls.add(b, from, p.worth());
                }
            }
        }
        let at = at.clamp(now - 0.4, now + 0.3);
        self.game.mark(from, q, at);
        if !line.keeper() {
            self.keep_mark(Mark { s: from, q, t: at });
        }
        self.evs.push(Ev::Pull {
            seat: from,
            pull,
            mine: false,
        });
    }

    /// The keeper's answer to my asking the time: its clock then was `k`, half way between my asking at
    /// `asked` and now `t`. The quickest answers say the most; a slow one only nudges.
    fn echoed(&mut self, asked: f64, k: f64, t: f64) {
        let rtt = t - asked;
        if !(0.0..3.0).contains(&rtt) {
            return;
        }
        let est = k + rtt * 0.5 - t;
        if rtt <= self.best_rtt + 0.01 {
            let first = !self.best_rtt.is_finite();
            self.best_rtt = rtt;
            // (the first answer is taken whole: the clock from the keeper's words is only a guess)
            if first || (est - self.off).abs() > 0.3 {
                self.off = est;
            } else {
                self.off += (est - self.off) * 0.5;
            }
        }
    }

    /// A follower asks the keeper the time now and then (the answer sets the shared clock).
    fn ask_time(&mut self, line: &mut Line, t: f64) {
        if !line.with_friends() || line.keeper() || t - self.asked < 1.0 {
            return;
        }
        self.asked = t;
        // an old quickest answer counts for a little less each time
        self.best_rtt += 0.02;
        line.send(Msg::Ask { s: self.me, t }.text());
    }

    fn keep_mark(&mut self, m: Mark) {
        if self.mine.len() >= 8 {
            self.mine.remove(0);
        }
        self.mine.push(m);
    }

    /// The keeper's game taken: its clock taken as ours (eased when near), its game run on from when it was
    /// sent to our now, our own marks the keeper hasn't seen yet kept.
    fn adopt(&mut self, g: Game, t: f64) {
        // until the keeper has answered my asking the time, its words' own clock (a guess at the lag)
        let target = g.at + LAG - t;
        if !self.synced || (!self.best_rtt.is_finite() && (target - self.off).abs() > 0.05) {
            self.off = target;
            self.synced = true;
        } else if (target - self.off).abs() > 1.0 {
            // a new keeper on another clock
            self.off = target;
            self.best_rtt = f64::INFINITY;
        }
        let now = self.now(t);
        self.rules = Rules {
            in_time: g.rt,
            even: g.re,
        };
        self.game = g;
        self.run(None, now);
        let now = self.game.at;
        self.mine.retain(|m| now - m.t < game::MARK);
        for m in &self.mine {
            self.game.mark(m.s, m.q, m.t);
        }
        self.game.m.sort_by(|a, b| a.t.total_cmp(&b.t));
    }

    /// The game stepped on to the shared clock's `now`, a fixed step at a time: to the step nearest `now`
    /// on the clock's one grid of whole steps, so a clock a hair behind or ahead runs the same steps.
    fn run(&mut self, keep: Option<&[u8]>, now: f64) {
        let to = (now / STEP).round() as i64;
        let mut n = 0;
        while self.game.tick() < to {
            if n >= MOST_STEPS {
                self.game.at = to as f64 * STEP;
                break;
            }
            let ph = match keep {
                Some(here) => self.game.step(Some((&mut self.pulls, here)), self.rules),
                None => self.game.step(None, self.rules),
            };
            if ph.is_some() {
                self.state_sent = -10.0;
            }
            n += 1;
        }
    }

    /// One frame at this phone's time `t`.
    pub fn step(&mut self, line: &mut Line, t: f64) {
        if !self.started {
            self.started = true;
            self.game.at = (self.now(t) / STEP).round() * STEP;
        }
        self.news(line);
        self.seats(line);
        self.inbox(line, t);
        let now = self.now(t);
        if line.keeper() {
            let here = std::mem::take(&mut self.here);
            self.game.seat(&here, now, self.left);
            let due = self.game.q;
            self.run(Some(&here), now);
            if self.game.q != due && self.game.q.is_some() {
                self.state_sent = -10.0;
            }
            self.here = here;
            if self.game.w.map(|s| s.on) != self.was.0 {
                self.state_sent = -10.0;
            }
            if line.with_friends() && now - self.state_sent >= STATE_EVERY {
                line.send(
                    Msg::State {
                        g: self.game.clone(),
                    }
                    .text(),
                );
                self.state_sent = now;
            }
        } else {
            self.run(None, now);
            self.ask_time(line, t);
        }
        self.left = false;
        self.tell();
    }

    /// The comings and goings and the phases, from what the game shows now and showed last frame.
    fn tell(&mut self) {
        let on = self.game.w.map(|s| s.on);
        for s in 0..SEATS {
            if on[s] != self.was.0[s] && s as u8 != self.me {
                self.evs.push(if on[s] {
                    Ev::Came(s as u8)
                } else {
                    Ev::Went(s as u8)
                });
            }
        }
        if self.game.ph != self.was.1 || self.game.n != self.was.2 {
            self.evs.push(Ev::Phase(self.game.ph));
        }
        self.was = (on, self.game.ph, self.game.n);
    }

    /// What happened since the last call.
    pub fn take(&mut self) -> std::vec::Drain<'_, Ev> {
        self.evs.drain(..)
    }
}
