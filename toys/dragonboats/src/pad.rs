//! A phone round the big screen: one bench of a boat, pulled with a finger. Put a finger down and the blade
//! goes in (the catch); pull it down the glass and the stroke goes through the water; lift it and the
//! paddle comes forward again. The phone judges its own catch against its boat's drum, on the screen's
//! clock as the phone reckons it (its pings), so the line's lag doesn't count against the paddler; it
//! sounds and buzzes the catch at once and sends the stroke to the screen.
//!
//! While the screen is away (its line dropped, a reload) the phone keeps its drum going from the last it
//! heard and lets you paddle, and says it is waiting; the screen comes back as the screen and the phone
//! carries on.

use crate::race::{quality, Bench};
use crate::room::{num, World};

/// How the phone's clock stands to the screen's: the screen's = the phone's + `offset`, from the ping with
/// the shortest round trip of the last few (that one's halves were the most even).
#[derive(Clone, Debug, Default)]
pub struct Clock {
    pub offset: Option<f64>,
    best: Vec<(f64, f64)>,
}

impl Clock {
    /// A ping sent at `c` (phone) came back at `now`, the screen having heard it at `at` (screen).
    pub fn heard(&mut self, c: f64, at: f64, now: f64) {
        let rtt = now - c;
        if !(0.0..5.0).contains(&rtt) {
            return;
        }
        let off = at - (c + rtt / 2.0);
        // a screen that came back with a new clock: start again
        if let Some(o) = self.offset {
            if (o - off).abs() > 0.6 + rtt {
                self.best.clear();
            }
        }
        if self.best.iter().any(|(_, o)| (o - off).abs() < 1e-6) {
            return;
        }
        self.best.push((rtt, off));
        if self.best.len() > 8 {
            self.best.remove(0);
        }
        self.offset = self
            .best
            .iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|b| b.1);
    }
}

/// A finger on the glass: where it came down and how far it has pulled.
#[derive(Clone, Copy, Debug)]
pub struct Finger {
    pub id: u64,
    pub y0: f64,
    pub at: f64,
    pub pull: f64,
    pub sent: bool,
    pub off: f64,
    /// lifted: the stroke goes as it is
    pub lifted: bool,
}

/// What the phone does now, for its view and its sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Said {
    /// a catch, with its timing (1 on the beat; below 0 a check) and offset (s, + late)
    Catch { quality: f32, off: f64 },
    /// the stroke went through (its length)
    Through { len: f64 },
    /// the drum's beat for this boat (no sound of its own: the screen plays the drum)
    Beat,
    /// the race is over: whether this phone's boat won
    Done { won: bool },
    /// the winners' drum roll in the hand, a beat of it
    Roll,
}

/// The phone's side.
#[derive(Clone, Debug, Default)]
pub struct Pad {
    pub clock: Clock,
    /// the last world heard, and when (phone)
    pub world: Option<World>,
    pub heard_at: f64,
    /// this phone's boat and bench, and its mark, as the screen last said
    pub part: Option<(usize, usize)>,
    pub mark: Option<u8>,
    /// my boat's drum: its next beat (screen clock), number and interval, as last heard and run on
    pub next: f64,
    pub n: i64,
    pub interval: f64,
    pub racing: bool,
    pub finger: Option<Finger>,
    /// this bench's paddler, for the picture
    pub bench: Bench,
    pub stroke: i64,
    pub pinged: f64,
    /// the last catch: its timing and offset, and when (phone)
    pub last: Option<(f32, f64, f64)>,
    pub said: Vec<Said>,
    /// good strokes in a row (the words go once a few are in)
    pub good: u32,
    /// the beats this phone has shown, so the view can strike them
    pub beat_at: f64,
    /// the race's end as this phone heard it: whether its boat won, when (phone), and the roll's beats felt
    pub done: Option<(bool, f64, u8)>,
}

/// The winners' roll in the hand: its beats after the win (s).
pub const ROLL: [f64; 4] = [0.0, 0.22, 0.44, 0.75];

/// How long a pull is a full stroke, as a share of the glass's height.
pub const FULL_PULL: f64 = 0.32;

impl Pad {
    /// The screen's clock now, if the phone knows it.
    pub fn screen_now(&self, now: f64) -> Option<f64> {
        self.clock.offset.map(|o| now + o)
    }

    /// Whether the screen has been heard lately.
    pub fn connected(&self, now: f64) -> bool {
        self.world.is_some() && now - self.heard_at < 2.5
    }

    /// One message from the screen.
    pub fn hear(&mut self, text: &str, me: Option<u8>, now: f64) {
        let Ok(w) = serde_json::from_str::<World>(text) else {
            return;
        };
        if !w.t.is_finite() || w.d.len() != 2 || w.x.len() != 2 {
            return;
        }
        self.heard_at = now;
        let mine = me.and_then(|m| w.s.get(&m.to_string()));
        if let Some(v) = mine {
            let boat = num(v.first().copied(), 0.0, 1.0).map(|b| b as usize);
            let bench = num(v.get(1).copied(), 0.0, 9.0).map(|b| b as usize);
            self.part = boat.zip(bench);
            if let Some(m) = num(v.get(2).copied(), 0.0, (crate::marks::MARKS - 1) as f64) {
                self.mark = Some(m as u8);
            }
            if let (Some(c), Some(at)) = (
                num(v.get(3).copied(), -1e9, 1e9),
                num(v.get(4).copied(), -1e9, 1e9),
            ) {
                if c >= 0.0 && at >= 0.0 {
                    self.clock.heard(c, at, now);
                }
            }
        }
        if let Some((boat, _)) = self.part {
            let d = w.d[boat];
            if let (Some(next), Some(n), Some(iv)) = (
                num(Some(d[0]), -1e9, 1e9),
                num(Some(d[1]), 0.0, 1e9),
                num(Some(d[2]), 0.2, 2.5),
            ) {
                self.next = next;
                self.n = n as i64;
                self.interval = iv;
            }
        }
        self.racing = w.ph == "r";
        if w.ph != "d" {
            self.done = None;
        } else if self.done.is_none() {
            if let (Some((boat, _)), Some(win)) = (self.part, w.win.filter(|b| *b <= 1)) {
                let won = usize::from(win) == boat;
                self.done = Some((won, now, 0));
                self.said.push(Said::Done { won });
            }
        }
        self.world = Some(w);
    }

    /// The drum's beat nearest the screen time `ts`: its number and time.
    pub fn beat_near(&self, ts: f64) -> (i64, f64) {
        let iv = self.interval.max(0.2);
        let k = ((ts - self.next) / iv).round();
        (self.n + k as i64, self.next + k * iv)
    }

    /// The step: run the drum on between messages; a ping now and then; the stroke sent when pulled.
    pub fn step(&mut self, now: f64, h: f64, out: &mut Vec<String>) {
        if now - self.pinged > 1.5 || (self.clock.offset.is_none() && now - self.pinged > 0.4) {
            self.pinged = now;
            out.push(format!("{{\"k\":\"p\",\"c\":{:.4}}}", now));
        }
        if let Some(ts) = self.screen_now(now) {
            let iv = self.interval.max(0.2);
            if self.racing && self.next < ts - 0.5 * iv {
                // (the beats missed, in one step: a wild clock from the screen can't hold the frame)
                let k = ((ts - self.next) / iv - 0.5).ceil().clamp(1.0, 1e12);
                self.next += k * iv;
                self.n = self.n.saturating_add(k as i64);
            }
            if self.racing && ts >= self.next && self.beat_at < self.next {
                self.beat_at = self.next;
                self.said.push(Said::Beat);
            }
        }
        if let Some((true, at, felt)) = self.done.as_mut().map(|d| (d.0, d.1, &mut d.2)) {
            while (*felt as usize) < ROLL.len() && now - at >= ROLL[*felt as usize] {
                *felt += 1;
                self.said.push(Said::Roll);
            }
        }
        let Some(f) = self.finger else {
            return;
        };
        let len = (f.pull / (FULL_PULL * h)).clamp(0.0, 1.0);
        if !f.sent && (len >= 0.95 || now - f.at > 0.45 || f.lifted) {
            if let Some(g) = self.finger.as_mut() {
                g.sent = true;
            }
            self.stroke += 1;
            let (n, _) = match self.clock.offset {
                Some(o) => self.beat_near(f.at + o),
                None => (self.n, 0.0),
            };
            out.push(format!(
                "{{\"k\":\"s\",\"n\":{},\"o\":{:.3},\"l\":{:.2},\"i\":{}}}",
                n,
                f.off,
                len.max(0.25),
                self.stroke
            ));
            self.bench.len = len.max(0.25) as f32;
            self.said.push(Said::Through { len });
        }
    }

    /// A finger came down: the catch.
    pub fn down(&mut self, id: u64, y: f64, now: f64, checks: bool) {
        if self.finger.is_some() {
            return;
        }
        // (a fifth of a beat's bias for the room's sound, which reaches the ear after the screen draws)
        let off = match self.screen_now(now) {
            Some(ts) if self.racing => {
                let (_, bt) = self.beat_near(ts);
                ts - bt - 0.04
            }
            _ => 0.0,
        };
        let q = if self.racing {
            quality(off, checks)
        } else {
            1.0
        };
        self.finger = Some(Finger {
            id,
            y0: y,
            at: now,
            pull: 0.0,
            sent: false,
            off,
            lifted: false,
        });
        self.bench.caught = now;
        self.bench.quality = q;
        self.bench.len = 0.3;
        self.last = Some((q, off, now));
        self.good = if q > 0.8 { self.good + 1 } else { 0 };
        self.said.push(Said::Catch { quality: q, off });
    }

    pub fn moved(&mut self, id: u64, y: f64) {
        if let Some(f) = self.finger.as_mut().filter(|f| f.id == id) {
            f.pull = f.pull.max(y - f.y0);
        }
    }

    pub fn up(&mut self, id: u64, now: f64, h: f64, out: &mut Vec<String>) {
        if self.finger.is_some_and(|f| f.id == id) {
            // (a quick tap still sends its stroke, a short one)
            if let Some(f) = self.finger.as_mut() {
                f.lifted = true;
            }
            self.step(now, h, out);
            self.finger = None;
        }
    }
}
