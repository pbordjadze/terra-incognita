//! Playing together (toy-kit `together`): each friend runs a stage in turn, on their own phone.
//!
//! The keeper (the lowest seat here) decides what happens: when the call is heard, when the words are
//! given and how many are changed, when the stage is run, the arrival, the next round. Each runner's own
//! phone moves its runner and says where it is. What crosses the line, as small JSON:
//! - `{"k":"r",..}` from a phone whose runner is on the page (giving or about to take the words), a few
//!   times a second and whenever its finger changes: the round, the stage, where it is, how fast, its breath.
//! - `{"k":"c",..}` a conch blown, by whoever blew it (heard and drawn on every phone; the keeper decides
//!   whether it was the call).
//! - `{"k":"s","i":..,"on":..}` a switch turned: every phone plays by the same rules (the keeper's).
//! - `{"k":"w",..}` from the keeper, four times a second and at once after anything it decides: the
//!   round, its seed, the stage, the phase, the hour, the call, the changed words, the tally, the switches,
//!   and the two runners on the page (with the one who has just given his words). Everyone follows it, a
//!   runner's own phone keeping its runner's place unless it is far out.
//!
//! Everything received is checked (finite, in range, short) and anything else dropped: junk, duplicates and
//! a phone's own messages sent back mangled do nothing worse than a late runner.

use crate::relay::{Phase, Relay, Runner, CORDS, TALLY};
use crate::road::{Stage, LEN, STAGES};
use serde::{Deserialize, Serialize};
use toy_kit::together::{Line, News, MOST_TEXT};

/// How often the keeper says the world, and a runner where it is (s).
const WORLD_EVERY: f64 = 0.25;
const RUN_EVERY: f64 = 0.2;
/// The one-way delay assumed for the hour (s).
const LAG: f32 = 0.1;

/// A runner as sent: its seat (-1 the road's), place, speed, breath, stride, swing, stumble, out.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct Slot {
    pub s: i8,
    pub x: f32,
    pub v: f32,
    pub b: f32,
    pub st: f32,
    pub w: f32,
    pub u: f32,
    pub o: bool,
}

impl Slot {
    fn of(r: &Runner) -> Slot {
        Slot {
            s: r.seat.map_or(-1, |s| s as i8),
            x: r.x,
            v: r.v,
            b: r.breath,
            st: r.stride,
            w: r.sway,
            u: r.stumble,
            o: r.out,
        }
    }

    fn ok(&self) -> bool {
        let fine = |v: f32, lo: f32, hi: f32| v.is_finite() && (lo..=hi).contains(&v);
        (-1..8).contains(&self.s)
            && fine(self.x, -3.0 * LEN, 3.0 * LEN)
            && fine(self.v, -1.0, 5.0)
            && fine(self.b, 0.0, 1.0)
            && fine(self.st, -1.0, 2.0)
            && fine(self.w, 0.0, 2.0)
            && fine(self.u, 0.0, 3.0)
    }

    fn seat(&self) -> Option<u8> {
        (self.s >= 0).then_some(self.s as u8)
    }

    /// Takes this onto a runner: the seat always, the motion eased (or at once when far).
    fn onto(&self, r: &mut Runner, motion: bool) {
        r.seat = self.seat();
        if !motion {
            return;
        }
        if (r.x - self.x).abs() > 1.2 {
            r.x = self.x;
        } else {
            r.x += (self.x - r.x) * 0.35;
        }
        r.v = self.v;
        r.breath = self.b;
        r.stride = self.st.rem_euclid(1.0);
        r.sway = self.w;
        r.stumble = self.u;
        r.out = self.o;
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "k")]
pub enum Msg {
    #[serde(rename = "r")]
    Run { r: u32, s: u8, h: bool, me: Slot },
    #[serde(rename = "c")]
    Conch { r: u32, s: u8, x: f32 },
    #[serde(rename = "s")]
    Switch { i: u8, on: bool },
    #[serde(rename = "w")]
    World {
        q: u32,
        r: u32,
        sd: u32,
        s: u8,
        /// 0 run, 1 words given running, 2 given standing, 3 arrived; and seconds into it.
        ph: u8,
        pt: f32,
        d: f32,
        c: bool,
        ch: u8,
        ta: Vec<u8>,
        on: u8,
        g: Slot,
        v: Slot,
        rs: Option<Slot>,
    },
}

/// What the toy should show and play after hearing the line this frame.
#[derive(Default, Debug)]
pub struct Heard {
    /// Conchs blown elsewhere: the blower's seat (None: the road's), whether the keeper heard it as the call.
    pub conchs: Vec<Option<u8>>,
    /// Seats that came, and that went (with where their runner was, if on the page).
    pub came: Vec<u8>,
    pub went: Vec<(u8, Option<f32>)>,
    /// The keeper says the words were given (with how many changed), the stage run, the message in.
    pub pass: Option<u8>,
    pub passed: bool,
    pub arrive: bool,
    pub round: bool,
}

#[derive(Default)]
pub struct Net {
    next_world: f64,
    next_run: f64,
    last_hold: bool,
    /// The keeper's: the last event's seq it has sent (a world goes at once after each). A follower's: the
    /// last world it took (none yet: the first world is taken as it is, without its news).
    seen: Option<u32>,
    was_keeper: bool,
}

impl Net {
    /// One frame: who came and went, what they sent, and what this phone sends.
    pub fn tick(&mut self, line: &mut Line, relay: &mut Relay, t: f64, hold: bool) -> Heard {
        let mut heard = Heard::default();
        let me = line.me().unwrap_or(0);
        // (those already in a room just joined are there, not arriving: their news comes with the joining)
        let mut joined = false;
        for n in line.take_news() {
            match n {
                News::Came(s) if s < 8 && !joined => heard.came.push(s),
                News::Went(s) if s < 8 => {
                    let x = [
                        Some(&relay.giver),
                        Some(&relay.receiver),
                        relay.resting.as_ref(),
                    ]
                    .into_iter()
                    .flatten()
                    .find(|r| r.seat == Some(s))
                    .map(|r| r.x);
                    heard.went.push((s, x));
                }
                News::Joined(s) => {
                    self.seen = None;
                    joined = true;
                    heard.came.push(s);
                }
                News::Parted => {
                    for s in relay.here.clone() {
                        if s != relay.me {
                            heard.went.push((s, None));
                        }
                    }
                    self.seen = None;
                }
                _ => {}
            }
        }
        let here: Vec<u8> = if line.with_friends() {
            line.here().to_vec()
        } else {
            vec![me]
        };
        let (came, _) = relay.roster(me, &here);
        let _ = came;
        let keeper = line.keeper() || !line.with_friends();
        if keeper && !self.was_keeper {
            // the keeper left and this phone keeps the world now: it goes on from what it last heard
            self.seen = None;
        }
        self.was_keeper = keeper;
        let keeper_seat = line.here().first().copied();
        for m in line.take() {
            if Some(m.from) == line.me() || m.text.len() > MOST_TEXT {
                continue;
            }
            let Ok(msg) = serde_json::from_str::<Msg>(&m.text) else {
                continue;
            };
            let from_keeper = keeper_seat == Some(m.from) && !keeper;
            self.hear(msg, m.from, from_keeper, keeper, relay, &mut heard);
        }
        self.send(line, relay, t, hold, keeper);
        heard
    }

    fn hear(
        &mut self,
        msg: Msg,
        from: u8,
        from_keeper: bool,
        keeper: bool,
        relay: &mut Relay,
        heard: &mut Heard,
    ) {
        match msg {
            Msg::Run { r, s, h, me } => {
                if r != relay.round
                    || s as usize != relay.stage_i
                    || !me.ok()
                    || me.seat() != Some(from)
                {
                    return;
                }
                for run in [&mut relay.giver, &mut relay.receiver] {
                    if run.seat == Some(from) {
                        me.onto(run, true);
                        run.hold = h;
                    }
                }
            }
            Msg::Conch { r, s, x } => {
                if r != relay.round || s as usize != relay.stage_i || !x.is_finite() {
                    return;
                }
                heard.conchs.push(Some(from));
                if keeper {
                    relay.conch(Some(from), x);
                }
            }
            Msg::Switch { i, on } => {
                if let Some(o) = relay.on.get_mut(i as usize) {
                    *o = on;
                }
            }
            Msg::World { .. } if from_keeper => self.world(msg, relay, heard),
            Msg::World { .. } => {}
        }
    }

    fn world(&mut self, msg: Msg, relay: &mut Relay, heard: &mut Heard) {
        if !valid(&msg) {
            return;
        }
        let Msg::World {
            q,
            r,
            sd,
            s,
            ph,
            pt,
            d,
            c,
            ch,
            ta,
            on,
            g,
            v,
            rs,
        } = msg
        else {
            return;
        };
        let first = self.seen.is_none();
        self.seen = Some(q);
        let me = relay.me;
        let mine_was = relay.mine().map(|m| m.x);
        let stage_was = (relay.round, relay.stage_i);
        if r != relay.round || sd != relay.seed {
            let (tally, here) = (relay.tally.clone(), relay.here.clone());
            *relay = Relay::new(r, sd);
            relay.tally = tally;
            relay.here = here;
            relay.me = me;
            if !first {
                heard.round = true;
            }
        }
        if s as usize != relay.stage_i {
            relay.stage_i = s as usize;
            relay.stage = Stage::new(sd as u64, relay.stage_i, relay.north);
            if !first && stage_was.0 == r && s as usize == stage_was.1 + 1 {
                heard.passed = true;
            }
        }
        let phase = match ph {
            1 => Phase::Pass {
                t: pt + LAG,
                standing: false,
            },
            2 => Phase::Pass {
                t: pt + LAG,
                standing: true,
            },
            3 => Phase::Arrive { t: pt + LAG },
            _ => Phase::Run,
        };
        if !first {
            match (relay.phase, phase) {
                (Phase::Run, Phase::Pass { .. }) => heard.pass = Some(ch.count_ones() as u8),
                (Phase::Run | Phase::Pass { .. }, Phase::Arrive { .. }) => heard.arrive = true,
                _ => {}
            }
        }
        relay.phase = phase;
        let day = d + LAG;
        if (relay.day - day).abs() > 0.5 {
            relay.day = day;
        } else {
            relay.day += (day - relay.day) * 0.2;
        }
        relay.called = c;
        for (i, w) in relay.changed.iter_mut().enumerate().take(CORDS) {
            *w = ch & (1 << i) != 0;
        }
        relay.tally = ta.iter().map(|t| t & 3).collect();
        for (i, o) in relay.on.iter_mut().enumerate() {
            *o = on & (1 << i) != 0;
        }
        relay.seq = q;
        runners(relay, g, v, rs, me, mine_was, stage_was);
    }

    fn send(&mut self, line: &mut Line, relay: &Relay, t: f64, hold: bool, keeper: bool) {
        if !line.with_friends() {
            return;
        }
        if t < self.next_world - 5.0 || t < self.next_run - 5.0 {
            // the clock went back (a restore): start the cadence again
            self.next_world = t;
            self.next_run = t;
        }
        if keeper {
            if t >= self.next_world || self.seen != Some(relay.seq) {
                self.next_world = t + WORLD_EVERY;
                self.seen = Some(relay.seq);
                let msg = world_of(relay);
                if let Ok(s) = serde_json::to_string(&msg) {
                    line.send(s);
                }
            }
            return;
        }
        let Some(mine) = relay.mine().filter(|_| self.seen.is_some()) else {
            return;
        };
        if t >= self.next_run || hold != self.last_hold {
            self.next_run = t + RUN_EVERY;
            self.last_hold = hold;
            let msg = Msg::Run {
                r: relay.round,
                s: relay.stage_i as u8,
                h: hold,
                me: Slot::of(mine),
            };
            if let Ok(s) = serde_json::to_string(&msg) {
                line.send(s);
            }
        }
    }

    /// This phone's conch, for the others.
    pub fn conch(&self, line: &mut Line, relay: &Relay, x: f32) {
        send(
            line,
            &Msg::Conch {
                r: relay.round,
                s: relay.stage_i as u8,
                x,
            },
        );
    }

    /// A switch turned here, for the others.
    pub fn switch(&self, line: &mut Line, i: usize, on: bool) {
        send(line, &Msg::Switch { i: i as u8, on });
    }
}

/// Whether a keeper's world is in range everywhere.
fn valid(msg: &Msg) -> bool {
    let Msg::World {
        s,
        ph,
        pt,
        d,
        r,
        ta,
        g,
        v,
        rs,
        ..
    } = msg
    else {
        return false;
    };
    let fine =
        pt.is_finite() && (0.0..30.0).contains(pt) && d.is_finite() && (0.0..10_000.0).contains(d);
    fine && (*s as usize) < STAGES
        && *ph <= 3
        && *r <= 100_000
        && ta.len() <= TALLY
        && g.ok()
        && v.ok()
        && rs.is_none_or(|x| x.ok())
}

/// The runners from a world: the seats always; the motion of those this phone doesn't run.
fn runners(
    relay: &mut Relay,
    g: Slot,
    v: Slot,
    rs: Option<Slot>,
    me: u8,
    mine_was: Option<f32>,
    stage_was: (u32, usize),
) {
    // the runners: the seats always; the motion of those this phone doesn't run
    for (slot, run) in [(g, &mut relay.giver), (v, &mut relay.receiver)] {
        let mine = slot.seat() == Some(me);
        slot.onto(run, !mine);
        if mine {
            // a runner of mine the keeper has moved on a stage keeps his place, shifted
            if let Some(x) = mine_was {
                let shifted = if (relay.round, relay.stage_i) != stage_was {
                    x - LEN
                } else {
                    x
                };
                run.x = if (shifted - slot.x).abs() < 3.0 {
                    shifted
                } else {
                    slot.x
                };
            } else {
                run.x = slot.x;
            }
        }
    }
    relay.resting = rs.map(|x| {
        let mut run = Runner::default();
        x.onto(&mut run, true);
        run.x = x.x;
        run
    });
}

fn send(line: &mut Line, msg: &Msg) {
    if line.with_friends() {
        if let Ok(s) = serde_json::to_string(msg) {
            line.send(s);
        }
    }
}

/// The keeper's world, as sent.
pub fn world_of(relay: &Relay) -> Msg {
    let (ph, pt) = match relay.phase {
        Phase::Run => (0, 0.0),
        Phase::Pass { t, standing } => (if standing { 2 } else { 1 }, t),
        Phase::Arrive { t } => (3, t),
    };
    let ch = relay
        .changed
        .iter()
        .enumerate()
        .fold(0u8, |a, (i, c)| a | ((*c as u8) << i));
    let on = relay
        .on
        .iter()
        .enumerate()
        .fold(0u8, |a, (i, o)| a | ((*o as u8) << i));
    Msg::World {
        q: relay.seq,
        r: relay.round,
        sd: relay.seed,
        s: relay.stage_i as u8,
        ph,
        pt: pt.min(29.0),
        d: relay.day.min(9_999.0),
        c: relay.called,
        ch,
        ta: relay.tally.clone(),
        on,
        g: Slot::of(&relay.giver),
        v: Slot::of(&relay.receiver),
        rs: relay.resting.as_ref().map(Slot::of),
    }
}

#[cfg(test)]
#[path = "net_tests.rs"]
mod tests;
