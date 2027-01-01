//! What Terra notes for where the toys are weighed, besides each time in a toy (`tally.rs`; Dec 28 2026:
//! "lots of data collection ... because that will help us make this better"): each card raised (how its
//! light was found, how long it was up, whether the reader went in, how long its toy took to make), each time
//! the app was in front (its seconds, cards, toys opened, and whether it was a first launch), and each toy
//! that could not open. Like visits they carry no id of anyone or any device, and are not saved: a frame
//! takes them (`toy_kit::chrome::Out::Note`) in the frame they are made.

use toy_kit::play::{Found, Note};

/// The most notes kept waiting for the frame.
const WAITING: usize = 64;
/// Cards alone wait for this many before they go.
const GATHER: usize = 8;
/// A card up longer than this counts as this much; an app in front longer, the same (a phone on a table).
const LONGEST: f64 = 30.0 * 60.0;
const LONGEST_SESSION: f64 = 4.0 * 3600.0;

/// A card up now.
#[derive(Clone, Debug)]
struct Up {
    toy: String,
    how: Found,
    /// The wall clock when it rose, and the milliseconds its toy took to make, once ready.
    at: f64,
    warm_ms: Option<u32>,
}

/// The time in front now.
#[derive(Clone, Debug, Default)]
struct Session {
    start: Option<f64>,
    cards: u32,
    opened: u32,
    new: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Notes {
    card: Option<Up>,
    /// How the next card is found (a screen reader's button, a link; else a touch on its light).
    pub found: Found,
    /// The wall clock at the touch that asked to go in.
    asked: Option<f64>,
    session: Session,
    waiting: Vec<Note>,
}

fn ms(s: f64) -> u32 {
    (s.max(0.0) * 1000.0).min(3.6e6).round() as u32
}

impl Notes {
    fn push(&mut self, n: Note) {
        self.waiting.push(n);
        if self.waiting.len() > WAITING {
            self.waiting.remove(0);
        }
    }

    /// Each frame: the app is in front at `now` (the wall clock); `introduced`, the reader has touched it before.
    pub fn step(&mut self, now: f64, introduced: bool) {
        if self.session.start.is_none() {
            self.session = Session {
                start: Some(now),
                new: !introduced,
                ..Default::default()
            };
        }
    }

    /// `toy`'s card rose at `now` (another up gives way, unopened).
    pub fn raised(&mut self, toy: &str, now: f64) {
        self.card_gone(now);
        self.session.cards += 1;
        self.asked = None;
        self.card = Some(Up {
            toy: toy.into(),
            how: std::mem::take(&mut self.found),
            at: now,
            warm_ms: None,
        });
    }

    /// The toy on the card is made, at `now`.
    pub fn ready(&mut self, now: f64) {
        if let Some(c) = self.card.as_mut().filter(|c| c.warm_ms.is_none()) {
            c.warm_ms = Some(ms(now - c.at));
        }
    }

    /// The reader touched the card to go in, at `now` (the first touch, if it waits for its toy).
    pub fn go_in(&mut self, now: f64) {
        self.asked.get_or_insert(now);
    }

    fn card(&mut self, now: f64, opened: bool) {
        if let Some(c) = self.card.take() {
            let seconds = (now - c.at).clamp(0.0, LONGEST).round() as u32;
            self.push(Note::Card {
                toy: c.toy,
                how: c.how,
                seconds,
                opened,
                warm_ms: c.warm_ms,
            });
        }
    }

    /// The card went away (or another took its place) without the reader going in.
    pub fn card_gone(&mut self, now: f64) {
        self.card(now, false);
    }

    /// The way back was taken while the card still grew: the touch that asked to go in no longer waits.
    pub fn turned_back(&mut self) {
        self.asked = None;
    }

    /// The toy is open and settled at `now`: the milliseconds the reader waited since asking, if they did.
    pub fn settled(&mut self, now: f64) -> Option<u32> {
        self.card(now, true);
        self.session.opened += 1;
        self.asked.take().map(|a| ms(now - a))
    }

    /// `toy` could not open: `what` (`gpu`, `gpu-late`, `error`).
    pub fn trouble(&mut self, toy: &str, what: &str) {
        // (its own card goes with it; another toy's card, still up, stays)
        if self.card.as_ref().is_some_and(|c| c.toy == toy) {
            self.card = None;
            self.asked = None;
        }
        // (how it was found was this toy's: the next card is found by its light unless said)
        self.found = Found::default();
        self.push(Note::Trouble {
            toy: toy.into(),
            what: what.into(),
        });
    }

    /// The app was put away at `now`: the time in front ends, and a card up is noted as passed over (gone in
    /// after the return, the toy counts as opened then, with no card of its own).
    pub fn away(&mut self, now: f64) {
        self.card_gone(now);
        let s = std::mem::take(&mut self.session);
        if let Some(start) = s.start {
            self.push(Note::Session {
                seconds: (now - start).clamp(0.0, LONGEST_SESSION).round() as u32,
                cards: s.cards,
                opened: s.opened,
                new: s.new,
                screen: None,
                play: Default::default(),
            });
        }
    }

    /// The notes waiting, taken: cards only along with something else going (`with`: a visit), a time in
    /// front or a trouble, or once a few have gathered, so a reader trying light after light makes few sends.
    pub fn take(&mut self, with: bool) -> Vec<Note> {
        let cards = self.waiting.iter().all(|n| matches!(n, Note::Card { .. }));
        if !with && cards && self.waiting.len() < GATHER {
            return Vec::new();
        }
        std::mem::take(&mut self.waiting)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_is_noted_once_opened_or_passed_over() {
        let mut n = Notes::default();
        n.step(100.0, false);
        n.raised("bats", 100.0);
        n.ready(100.25);
        n.raised("quake", 103.0);
        n.found = Found::Reader;
        n.raised("monarchs", 104.0);
        n.go_in(105.0);
        n.ready(106.0);
        assert_eq!(n.settled(106.5), Some(1500));
        n.away(160.0);
        let all = n.take(false);
        assert_eq!(
            all[0],
            Note::Card {
                toy: "bats".into(),
                how: Found::Light,
                seconds: 3,
                opened: false,
                warm_ms: Some(250)
            }
        );
        assert!(matches!(&all[1], Note::Card { toy, warm_ms: None, .. } if toy == "quake"));
        assert!(
            matches!(&all[2], Note::Card { toy, how: Found::Reader, opened: true, warm_ms: Some(2000), .. } if toy == "monarchs")
        );
        assert!(matches!(
            all[3],
            Note::Session {
                seconds: 60,
                cards: 3,
                opened: 1,
                new: true,
                ..
            }
        ));
        assert!(n.take(false).is_empty());
        // cards alone wait for company
        n.raised("bats", 200.0);
        n.raised("quake", 201.0);
        assert!(n.take(false).is_empty());
        assert_eq!(n.take(true).len(), 1);
    }

    #[test]
    fn a_toy_that_could_not_open_is_trouble_not_a_card() {
        let mut n = Notes::default();
        n.raised("monarchs", 1.0);
        n.trouble("monarchs", "gpu-late");
        n.card_gone(9.0);
        let all = n.take(false);
        assert_eq!(all.len(), 1);
        assert_eq!(
            serde_json::to_string(&all[0]).unwrap(),
            r#"{"kind":"trouble","toy":"monarchs","what":"gpu-late"}"#
        );
    }
}
