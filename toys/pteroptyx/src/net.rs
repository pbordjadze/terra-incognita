//! Playing together (toy-kit `together`): each friend a firefly on the same river, on their own phone.
//!
//! Every phone runs the whole river itself, so it goes on alone the moment a friend drops. What crosses the
//! line, as small JSON:
//! - `{"k":"t","x":..,"y":..,"at":..}` a tap: where a friend's firefly flew and flashed, and when, on the
//!   shared clock. The river it reaches is nudged as it would have been then (`River::pulse`'s `late`), so a
//!   flash a third of a second late still lands on the right beat.
//! - `{"k":"c","s":..}` from everyone but the keeper, twice a second: the sender's own clock, which the keeper
//!   echoes back so each phone learns the round trip and sets its shared clock to the keeper's.
//! - `{"k":"w",..}` from the keeper, a few times a second: the night, its seed and age, the stars won, whether
//!   every rule is on, each patch of crown's phase on the keeper's river, and the echoes. The others follow
//!   it gently: a far-off night is laid out again, the age and the patches pulled toward the keeper's.
//!
//! Everything received is checked (finite, in range, short) and anything else dropped: junk, duplicates and
//! a friend's own messages sent back mangled do nothing worse than a stray tap.

use crate::players::GO_S;
use crate::river::{wrap, River, PATCHES_A_TREE};
use serde::{Deserialize, Serialize};
use toy_kit::together::{Line, News};

/// How often the keeper shares the world, and the others their clocks (s).
const WORLD_EVERY: f64 = 0.4;
const CLOCK_EVERY: f64 = 0.5;
/// How hard the keeper's patches pull a phone's own each time (of the way).
const AGREE: f32 = 0.3;
/// Round trips kept to set the shared clock by (the quickest is the truest).
const SAMPLES: usize = 8;
/// The most friends drawn (seats past it are ignored).
pub const MOST_FRIENDS: usize = 7;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "k")]
pub enum Msg {
    #[serde(rename = "t")]
    Tap { x: f32, y: f32, at: f64 },
    #[serde(rename = "c")]
    Clock { s: f64 },
    #[serde(rename = "w")]
    World {
        s: f64,
        night: u32,
        seed: u32,
        age: f32,
        stars: u32,
        on: bool,
        /// Each patch's phase in thousandths, or -1 where its fireflies don't agree.
        ph: Vec<i16>,
        /// Echoes: seat, their clock as sent, how long the keeper held it.
        ec: Vec<(u8, f64, f64)>,
    },
}

/// A friend's firefly as this phone draws it.
#[derive(Clone, Debug)]
pub struct Friend {
    pub seat: u8,
    pub p: [f32; 2],
    pub from: [f32; 2],
    /// Seconds since it last flashed, and since it last flew.
    pub lit: f32,
    pub flew: f32,
    /// Seconds since it came (it flies in), and since it went, once it has (it flies off).
    pub here: f32,
    pub gone: Option<f32>,
}

impl Friend {
    fn new(seat: u8) -> Friend {
        // from the river's edge, low over the water
        let x = if seat.is_multiple_of(2) { -0.08 } else { 1.08 };
        Friend {
            seat,
            p: [0.5, 0.45],
            from: [x, 0.7],
            lit: 9.0,
            flew: 0.0,
            here: 0.0,
            gone: None,
        }
    }
}

/// What the toy should do after hearing the line this frame.
#[derive(Default, Debug)]
pub struct Heard {
    /// Friends' taps: where, and which seat (for the sound).
    pub taps: Vec<([f32; 2], u8)>,
    /// A friend came, or went.
    pub came: bool,
    pub went: bool,
}

#[derive(Default)]
pub struct Net {
    /// The shared clock is the toy's own `t` plus this.
    pub off: f64,
    aim: f64,
    synced: bool,
    samples: Vec<(f64, f64)>,
    /// The keeper's: each seat's last clock and when it came.
    heard: [Option<(f64, f64)>; 8],
    pub friends: Vec<Friend>,
    next_clock: f64,
    next_world: f64,
}

fn ok(x: f64) -> bool {
    x.is_finite() && x.abs() < 1e9
}

impl Net {
    /// The shared clock at the toy's `t`.
    pub fn now(&self, t: f64) -> f64 {
        t + self.off
    }

    /// One frame: who came and went, what they sent, and what this phone sends.
    pub fn tick(&mut self, line: &mut Line, river: &mut River, t: f64, dt: f32) -> Heard {
        let mut heard = Heard::default();
        self.news(line, &mut heard);
        let me = line.me();
        let keeper_seat = line.here().first().copied();
        for m in line.take() {
            if Some(m.from) == me || m.text.len() > toy_kit::together::MOST_TEXT {
                continue;
            }
            let Ok(msg) = serde_json::from_str::<Msg>(&m.text) else {
                continue;
            };
            self.hear(
                msg,
                m.from,
                keeper_seat == Some(m.from),
                me,
                river,
                t,
                &mut heard,
            );
        }
        self.slew(dt as f64, line.keeper());
        self.send(line, river, t);
        for f in self.friends.iter_mut() {
            f.lit += dt;
            f.flew += dt;
            f.here += dt;
            if let Some(g) = f.gone.as_mut() {
                *g += dt;
            }
        }
        self.friends.retain(|f| f.gone.is_none_or(|g| g < GO_S));
        heard
    }

    fn news(&mut self, line: &mut Line, heard: &mut Heard) {
        for n in line.take_news() {
            match n {
                News::Came(s) => {
                    if (s as usize) < 8
                        && self.friends.iter().all(|f| f.seat != s || f.gone.is_some())
                    {
                        self.friends.retain(|f| f.seat != s);
                        if self.friends.len() < MOST_FRIENDS {
                            self.friends.push(Friend::new(s));
                            heard.came = true;
                        }
                    }
                }
                News::Went(s) => {
                    for f in self
                        .friends
                        .iter_mut()
                        .filter(|f| f.seat == s && f.gone.is_none())
                    {
                        f.gone = Some(0.0);
                        heard.went = true;
                    }
                    if let Some(h) = self.heard.get_mut(s as usize) {
                        *h = None;
                    }
                }
                News::Parted => {
                    for f in self.friends.iter_mut().filter(|f| f.gone.is_none()) {
                        f.gone = Some(0.0);
                        heard.went = true;
                    }
                    self.heard = [None; 8];
                }
                News::Joined(_) => {
                    // a new room: its keeper's clock is learned afresh
                    self.synced = false;
                    self.samples.clear();
                }
            }
        }
    }

    fn friend(&mut self, seat: u8) -> Option<&mut Friend> {
        if !self
            .friends
            .iter()
            .any(|f| f.seat == seat && f.gone.is_none())
        {
            if (seat as usize) >= 8 || self.friends.len() >= MOST_FRIENDS {
                return None;
            }
            self.friends.retain(|f| f.seat != seat);
            self.friends.push(Friend::new(seat));
        }
        self.friends
            .iter_mut()
            .find(|f| f.seat == seat && f.gone.is_none())
    }

    #[allow(clippy::too_many_arguments)] // one message's whole context: who, whether the keeper, and the river it reaches
    fn hear(
        &mut self,
        msg: Msg,
        from: u8,
        from_keeper: bool,
        me: Option<u8>,
        river: &mut River,
        t: f64,
        heard: &mut Heard,
    ) {
        match msg {
            Msg::Tap { x, y, at } => {
                if !(x.is_finite() && y.is_finite() && ok(at)) {
                    return;
                }
                let p = [x.clamp(-0.1, 1.1), y.clamp(0.0, 1.0)];
                let late = if self.synced {
                    (self.now(t) - at).clamp(0.0, 1.0) as f32
                } else {
                    0.1
                };
                if let Some(f) = self.friend(from) {
                    f.from = f.p;
                    f.p = p;
                    f.lit = 0.0;
                    f.flew = 0.0;
                }
                river.pulse(p, late);
                heard.taps.push((p, from));
            }
            Msg::Clock { s } => {
                if ok(s) {
                    if let Some(h) = self.heard.get_mut(from as usize) {
                        *h = Some((s, t));
                    }
                }
            }
            Msg::World { .. } if from_keeper => self.world(msg, me, river, t),
            Msg::World { .. } => {}
        }
    }

    fn world(&mut self, msg: Msg, me: Option<u8>, river: &mut River, t: f64) {
        let Msg::World {
            s,
            night,
            seed,
            age,
            stars,
            on,
            ph,
            ec,
        } = msg
        else {
            return;
        };
        if !ok(s) || !age.is_finite() || night > 100_000 || ph.len() > 64 || ec.len() > 8 {
            return;
        }
        self.sample(s, &ec, me, t);
        let now = self.now(t);
        let age_now = (age as f64 + (now - s).clamp(-1.0, 2.0)) as f32;
        adopt_night(river, night, seed, age_now, stars);
        if on && river.on.iter().all(|o| *o) {
            let ahead = (now - s).clamp(0.0, 2.0) as f32;
            adopt_patches(river, &ph, ahead);
        }
    }

    /// The round trip, from the keeper's echo of this phone's clock, and the shared clock it gives.
    fn sample(&mut self, s: f64, ec: &[(u8, f64, f64)], me: Option<u8>, t: f64) {
        let Some(&(_, sent, held)) = ec.iter().find(|e| Some(e.0) == me) else {
            if !self.synced {
                self.off = s + 0.05 - t;
                self.aim = self.off;
            }
            return;
        };
        let rtt = t - sent - held;
        if !(ok(sent) && held.is_finite() && (0.0..3.0).contains(&rtt)) {
            return;
        }
        if self.samples.len() >= SAMPLES {
            self.samples.remove(0);
        }
        self.samples.push((rtt, s + rtt / 2.0 - t));
        if let Some(best) = self.samples.iter().min_by(|a, b| a.0.total_cmp(&b.0)) {
            self.aim = best.1;
            if !self.synced {
                self.off = self.aim;
            }
            self.synced = true;
        }
    }

    /// The shared clock eases toward what the round trips say (a jump only when far out).
    fn slew(&mut self, dt: f64, keeper: bool) {
        if keeper {
            self.aim = self.off;
            return;
        }
        let d = self.aim - self.off;
        if d.abs() > 0.5 {
            self.off = self.aim;
        } else {
            self.off += d.clamp(-0.1 * dt, 0.1 * dt);
        }
    }

    fn send(&mut self, line: &mut Line, river: &River, t: f64) {
        if !line.with_friends() {
            return;
        }
        if t < self.next_clock - 5.0 || t < self.next_world - 5.0 {
            // the toy's clock went back (a restore): start the cadence again
            self.next_clock = t;
            self.next_world = t;
        }
        if line.keeper() {
            if t >= self.next_world {
                self.next_world = t + WORLD_EVERY;
                let msg = self.world_msg(river, t);
                if let Ok(s) = serde_json::to_string(&msg) {
                    line.send(s);
                }
            }
        } else if t >= self.next_clock {
            self.next_clock = t + CLOCK_EVERY;
            if let Ok(s) = serde_json::to_string(&Msg::Clock { s: t }) {
                line.send(s);
            }
        }
    }

    fn world_msg(&self, river: &River, t: f64) -> Msg {
        let ph = river
            .patches()
            .iter()
            .map(|(p, r)| {
                if *r > 0.6 {
                    ((p * 1000.0) as i16).clamp(0, 999)
                } else {
                    -1
                }
            })
            .collect();
        let ec = self
            .heard
            .iter()
            .enumerate()
            .filter_map(|(seat, h)| h.map(|(s, at)| (seat as u8, s, (t - at).max(0.0))))
            .collect();
        Msg::World {
            s: self.now(t),
            night: river.night,
            seed: river.seed as u32,
            age: river.age,
            stars: river.stars,
            on: river.on.iter().all(|o| *o),
            ph,
            ec,
        }
    }

    /// A tap of this phone's own, for the others.
    pub fn tap(&self, line: &mut Line, p: [f32; 2], t: f64) {
        if line.with_friends() {
            let msg = Msg::Tap {
                x: p[0],
                y: p[1],
                at: self.now(t),
            };
            if let Ok(s) = serde_json::to_string(&msg) {
                line.send(s);
            }
        }
    }
}

/// The keeper's night: laid out again if it is another, its age followed, its stars taken.
fn adopt_night(river: &mut River, night: u32, seed: u32, age_now: f32, stars: u32) {
    if night != river.night || seed as u64 != river.seed {
        river.lay_out(night, seed as u64);
        river.age = age_now.max(0.0);
    } else if (river.age - age_now).abs() > 0.25 {
        river.age = age_now.max(0.0);
    }
    if stars > river.stars && stars < 100_000 {
        river.stars = stars;
        river.just_won = true;
        if river.won_at.is_none() {
            river.won_at = Some(river.age);
        }
    }
}

/// Each patch of crown pulled toward the keeper's, as it stands `ahead` seconds after the keeper said.
fn adopt_patches(river: &mut River, ph: &[i16], ahead: f32) {
    let aim: Vec<(usize, f32)> = ph
        .iter()
        .enumerate()
        .filter(|(_, p)| (0..1000).contains(*p))
        .filter_map(|(i, p)| {
            let tree = river.trees.get(i / PATCHES_A_TREE)?;
            Some((i, wrap(*p as f32 / 1000.0 + tree.rate * ahead)))
        })
        .collect();
    river.agree(&aim, AGREE);
}

#[cfg(test)]
#[path = "net_tests.rs"]
mod tests;
