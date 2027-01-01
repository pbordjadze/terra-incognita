//! What the reader thought of each toy, and how they came back to it (Nov 30 2026: little reaction buttons in
//! the app, the signal for deciding which toys stay). Each toy keeps its reaction (loved or meh, and laggy,
//! set in the frame's control while it is open), how often it was opened, how long the app was in front
//! while it was, and the days it was opened on. All of it is kept in Terra's save on the device.
//!
//! Each time in a toy that ends (left, or the app put away) is also a `Visit`, which the frame may send on
//! (`toy_kit::chrome::Out::Visit`): no id of anyone or any device, only the toy, the seconds, whether it was
//! opened on an earlier day too, and the reaction. Visits are not saved (a save is written before the frame
//! takes them, and would send them twice after a relaunch): a frame takes them in the frame they end, and
//! right after it pauses the app.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use toy_kit::chrome::Visit;
use toy_kit::Reaction;

/// The most visits kept waiting for the frame (a frame that never takes them doesn't grow).
const WAITING: usize = 64;
/// The most days remembered for a toy.
const DAYS: usize = 60;
/// A time in a toy longer than this counts as this much (a phone left on a table).
const LONGEST: f64 = 30.0 * 60.0;
/// A time in a toy shorter than this is no visit (a toy opened by mistake, or a glance back from a
/// notification): counted in the tally, not sent.
const SHORTEST: f64 = 2.0;
/// The most a gap between two frames counts (the clock's, not the frame's dt, which the kit holds to a tenth of a
/// second: a toy at 5 frames a second would count half its time, and the laggy toys would weigh least).
const GAP: f64 = 5.0;

/// One toy's tally.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tally {
    #[serde(default)]
    pub reaction: Reaction,
    #[serde(default)]
    pub opens: u32,
    #[serde(default)]
    pub seconds: f64,
    /// Days it was opened on (days since 1970, by the clock's UTC day), the latest last.
    #[serde(default)]
    pub days: Vec<u32>,
}

/// Every toy's tally, and the time in a toy now.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Tallies {
    #[serde(default)]
    pub toys: BTreeMap<String, Tally>,
    #[serde(skip)]
    pub waiting: Vec<Visit>,
    /// The toy open now, its seconds so far, whether it was opened on an earlier day too, and the clock's
    /// time at the last step (not saved: a time in a toy ends when the app goes away).
    #[serde(skip)]
    now: Option<(String, f64, bool, f64)>,
    /// How the time in the toy now ends, if not by the way back (a pinch out), and the milliseconds the reader
    /// waited for it to open.
    #[serde(skip)]
    pub left: Option<toy_kit::play::Left>,
    #[serde(skip)]
    wait_ms: Option<u32>,
    /// The clock when the way back began, while the toy shrinks away: the visit it ended waits for its
    /// `close_ms` (`closed`).
    #[serde(skip)]
    closing: Option<f64>,
    /// The cards, the times in front and the toys that could not open (`notes.rs`).
    #[serde(skip)]
    pub notes: crate::notes::Notes,
    #[serde(skip)]
    sending: bool,
}

/// Today, as days since 1970 (UTC).
pub fn today() -> u32 {
    (toy_kit::wall_clock() / 86_400.0).max(0.0) as u32
}

impl Tallies {
    /// A toy was opened (settled inside) on `day`, at `clock` (seconds, the wall clock).
    pub fn open(&mut self, toy: &str, day: u32, clock: f64) {
        self.end();
        let t = self.toys.entry(toy.to_string()).or_default();
        let returning = t.days.iter().any(|&d| d < day);
        t.opens += 1;
        if t.days.last() != Some(&day) {
            t.days.push(day);
            if t.days.len() > DAYS {
                t.days.remove(0);
            }
        }
        self.now = Some((toy.to_string(), 0.0, returning, clock));
        self.wait_ms = self.notes.settled(clock);
    }

    /// Still in the toy open now at `clock`.
    pub fn step(&mut self, clock: f64) {
        if let Some((_, s, _, last)) = self.now.as_mut() {
            *s += (clock - *last).clamp(0.0, GAP);
            *last = clock;
        }
    }

    /// The time in the toy open now ended (left, or the app put away): a visit for the frame.
    pub fn end(&mut self) {
        let left = self.left.take().unwrap_or(toy_kit::play::Left::Back);
        let wait_ms = self.wait_ms.take();
        let Some((toy, s, returning, _)) = self.now.take() else {
            return;
        };
        let s = s.min(LONGEST);
        let t = self.toys.entry(toy.clone()).or_default();
        t.seconds += s;
        if s < SHORTEST {
            return;
        }
        let visit = Visit {
            toy,
            seconds: s.round() as u32,
            returning,
            reaction: t.reaction,
            left: Some(left),
            wait_ms,
            close_ms: None,
            screen: None,
            play: Default::default(),
        };
        self.waiting.push(visit);
        if self.waiting.len() > WAITING {
            self.waiting.remove(0);
        }
    }

    /// The toy open now, if a time in one is going (it ends when the app goes away, and goes on at the next
    /// frame inside: `resume`).
    pub fn open_now(&self) -> Option<&str> {
        self.now.as_ref().map(|(t, ..)| t.as_str())
    }

    /// The reaction to `toy`.
    pub fn reaction(&self, toy: &str) -> Reaction {
        self.toys.get(toy).map(|t| t.reaction).unwrap_or_default()
    }

    pub fn react(&mut self, toy: &str, r: Reaction) {
        self.toys.entry(toy.to_string()).or_default().reaction = r;
    }

    /// The way back began at `clock` (after `end`): the visit just ended is held until `closed`.
    pub fn closing(&mut self, clock: f64) {
        self.closing = Some(clock);
    }

    /// The Earth answers again at `clock`: the visit the way back ended goes, with how long that took.
    pub fn closed(&mut self, clock: f64) {
        let Some(c) = self.closing.take() else { return };
        if let Some(v) = self.waiting.last_mut() {
            if v.close_ms.is_none() && v.left != Some(toy_kit::play::Left::Away) {
                v.close_ms = Some(((clock - c).max(0.0) * 1000.0).round().min(60_000.0) as u32);
            }
        }
    }

    /// The app was put away at `clock`: the time in a toy ends, and the time in front.
    pub fn away(&mut self, clock: f64) {
        self.closing = None;
        self.left = Some(toy_kit::play::Left::Away);
        self.end();
        self.notes.away(clock);
    }

    /// The visits waiting, taken.
    pub fn take(&mut self) -> Vec<Visit> {
        if self.closing.is_some() {
            return Vec::new();
        }
        let v = std::mem::take(&mut self.waiting);
        self.sending = !v.is_empty();
        v
    }

    /// The notes waiting (`Notes::take`): cards go along with the visits just taken.
    pub fn take_notes(&mut self) -> Vec<toy_kit::play::Note> {
        self.notes.take(std::mem::take(&mut self.sending))
    }

    /// A time in `toy` goes on after the app came back, at `clock` (not a new opening: no open counted, no
    /// day).
    pub fn resume(&mut self, toy: &str, clock: f64) {
        if self.now.is_none() {
            let returning = self
                .toys
                .get(toy)
                .is_some_and(|t| t.days.first().is_some_and(|&d| d < today()));
            self.now = Some((toy.to_string(), 0.0, returning, clock));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use toy_kit::Feel;

    #[test]
    fn the_way_back_holds_its_visit_until_the_earth_answers() {
        let mut t = Tallies::default();
        t.open("bats", 100, 0.0);
        t.step(10.0);
        t.end();
        t.closing(10.0);
        assert!(t.take().is_empty(), "held while the toy shrinks away");
        t.closed(10.27);
        let v = t.take();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].close_ms, Some(270));
        // put away while shrinking: the visit goes, with no time to close
        t.open("bats", 100, 20.0);
        t.step(30.0);
        t.end();
        t.closing(30.0);
        t.away(30.1);
        let v = t.take();
        assert_eq!((v.len(), v[0].close_ms), (1, None));
    }

    #[test]
    fn a_visit_is_its_toy_its_time_and_its_reaction() {
        let mut t = Tallies::default();
        t.open("bats", 100, 0.0);
        t.step(4.0);
        t.step(8.0);
        t.step(10.0);
        t.react(
            "bats",
            Reaction {
                feel: Some(Feel::Love),
                laggy: false,
            },
        );
        t.step(15.4);
        t.end();
        let v = t.take();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].toy, "bats");
        assert_eq!(v[0].seconds, 15);
        assert!(!v[0].returning);
        assert_eq!(v[0].reaction.feel, Some(Feel::Love));
        assert!(t.take().is_empty());
        assert_eq!(t.toys["bats"].opens, 1);
    }

    #[test]
    fn a_return_is_an_opening_on_a_later_day() {
        let mut t = Tallies::default();
        for day in [100, 100, 101] {
            t.open("bats", day, 0.0);
            t.step(3.0);
            t.end();
        }
        let v = t.take();
        assert_eq!(
            v.iter().map(|v| v.returning).collect::<Vec<_>>(),
            [false, false, true]
        );
        assert_eq!(t.toys["bats"].days, [100, 101]);
        assert_eq!(t.toys["bats"].opens, 3);
    }

    #[test]
    fn a_glance_is_no_visit() {
        let mut t = Tallies::default();
        t.open("bats", 1, 0.0);
        t.step(1.0);
        t.end();
        assert!(t.take().is_empty());
        assert_eq!(t.toys["bats"].opens, 1);
    }

    #[test]
    fn a_phone_left_on_a_table_counts_half_an_hour() {
        let mut t = Tallies::default();
        t.open("quake", 1, 0.0);
        for i in 1..=5 * 3600 {
            t.step(i as f64);
        }
        t.end();
        assert_eq!(t.take()[0].seconds, 1800);
    }

    #[test]
    fn a_slow_toy_counts_its_whole_time_but_not_a_sleep() {
        let mut t = Tallies::default();
        t.open("hoh", 1, 0.0);
        // five frames a second for ten seconds
        for i in 1..=50 {
            t.step(i as f64 * 0.2);
        }
        // the phone slept an hour with the toy on screen
        t.step(3610.0);
        t.end();
        assert_eq!(t.take()[0].seconds, 15);
    }

    #[test]
    fn the_save_keeps_the_tally_but_not_what_waits() {
        let mut t = Tallies::default();
        t.open("frost", 3, 0.0);
        t.step(2.0);
        t.end();
        let s = serde_json::to_string(&t).unwrap();
        let back: Tallies = serde_json::from_str(&s).unwrap();
        assert_eq!(back.toys, t.toys);
        assert!(back.waiting.is_empty());
        // a save from before the tally
        let old: Tallies = serde_json::from_str("{}").unwrap();
        assert!(old.toys.is_empty());
    }
}
