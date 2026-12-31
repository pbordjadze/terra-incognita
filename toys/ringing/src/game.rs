//! Rounds, sides and scores, on the kit's shared pieces (`toy_kit::rounds`). Ringing is played by the whole
//! table together (`Play::Together`): a round is a touch, and the table's score is the touches it has struck
//! well in a row, each a gilded arc of the garland round the ceiling's rose; a touch struck badly takes the
//! gold off and the match is over, and eight in a row finish the garland.
//!
//! The seats are the ropes: whoever's finger first comes down on a rope has it, in that rope's own colour,
//! for as long as the toy is open (one more seat at the match for each, `Match::join`), and each ringer's
//! own score is their good blows in this touch, marked in their colour by their rope. A touch the band rang
//! (fewer than `MIN_HAND` blows by hand, a dropped one among them) counts for nothing either way
//! (`Outcome::Draw`), and the band goes straight into the next: an idle table never holds one.

use crate::tower::N;
pub use toy_kit::rounds::{Event, Match, Outcome, Play, Rules, Stage};

/// Each rope's ringer's colour, as watercolour on card: vermilion, cobalt, viridian, cadmium yellow,
/// violet, orange, rose madder, turquoise. The band's own ropes keep the tower's red, white and blue.
pub const COLOURS: [[f32; 3]; N] = [
    [0.86, 0.26, 0.14],
    [0.16, 0.34, 0.78],
    [0.1, 0.58, 0.4],
    [0.95, 0.76, 0.12],
    [0.52, 0.26, 0.7],
    [0.96, 0.5, 0.1],
    [0.88, 0.32, 0.52],
    [0.1, 0.62, 0.72],
];

/// How long a match's result stands before the band starts again by itself (s).
pub const AGAIN: f64 = 4.5;
/// After a lost touch, longer: the empty, sooty rose stands a while before the band starts again (s).
pub const AGAIN_LOST: f64 = 6.5;

pub fn rules() -> Rules {
    Rules {
        players: 1,
        play: Play::Together,
        first_to: N as u32,
        countdown: 2.0,
        point_pause: 3.4,
        won_pause: 1.5,
    }
}

/// The ropes taken round the table.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ringers {
    pub claimed: [bool; N],
}

impl Ringers {
    /// A finger came down on rope `b`: it is theirs from now (true if it wasn't yet).
    pub fn claim(&mut self, b: usize, m: &mut Match) -> bool {
        if b >= N || self.claimed[b] {
            return false;
        }
        self.claimed[b] = true;
        if self.count() > m.players() {
            m.join();
        }
        true
    }

    pub fn count(&self) -> usize {
        self.claimed.iter().filter(|&&c| c).count()
    }
}

/// A saved match as it comes back: its run and best held, its seats from no rope claimed (one, as
/// `Ringers::claim` counts them: the ringers round the table are whoever touches next). None for a save that
/// isn't whole, or isn't this toy's.
pub fn restored(saved: &str) -> Option<Match> {
    let m = Match::restored(saved)?;
    if m.rules().play != Play::Together || m.rules().first_to != N as u32 {
        return None;
    }
    Some(seats_again(&m))
}

/// What the toy saves of its match: the match as it will come back, so a save given back saves the same.
pub fn to_save(m: &Match) -> String {
    seats_again(m).save()
}

/// The match with its seats from no rope claimed, its run, best and stage kept.
fn seats_again(m: &Match) -> Match {
    let again = || -> Option<Match> {
        let mut v: serde_json::Value = serde_json::from_str(&m.save()).ok()?;
        let fresh = rules().players;
        v["rules"]["players"] = fresh.into();
        v["scores"] = serde_json::json!(vec![0; fresh]);
        v["out"] = serde_json::json!(vec![false; fresh]);
        v["turn"] = 0.into();
        Match::restored(&v.to_string())
    };
    // (a stage naming a seat past the first isn't the table's: a new match, then)
    again().unwrap_or_else(|| Match::new(rules()))
}

/// How a touch came out: too few blows by hand to be the table's (the band rang it), struck well, or not.
pub fn outcome(hand_blows: u32, well: bool) -> Outcome {
    if hand_blows < crate::tower::MIN_HAND {
        Outcome::Draw
    } else {
        Outcome::Table { held: well }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ropes_taken_are_seats_and_a_bad_touch_ends_the_match() {
        let mut m = Match::new(rules());
        let mut r = Ringers::default();
        assert!(m.touch(0.0));
        m.update(2.1);
        assert!(m.playing());
        assert!(r.claim(3, &mut m));
        assert!(!r.claim(3, &mut m));
        assert!(r.claim(5, &mut m));
        assert_eq!(m.players(), 2);
        m.point(outcome(10, true));
        assert_eq!(m.held().0, 1);
        m.update(2.1 + 3.5);
        m.update(2.1 + 3.5 + 2.1);
        assert!(m.playing());
        m.point(outcome(10, false));
        assert!(matches!(m.stage(), Stage::Won { .. }));
        // a stray tap or two is the band's touch, not the table's
        assert_eq!(outcome(3, false), Outcome::Draw);
    }

    #[test]
    fn a_saved_match_comes_back_with_its_run_and_no_ropes_taken() {
        let mut m = Match::new(rules());
        let mut r = Ringers::default();
        m.touch(0.0);
        m.update(2.1);
        for b in [0, 2, 4] {
            r.claim(b, &mut m);
        }
        assert_eq!(m.players(), 3);
        m.point(outcome(10, true));
        let back = restored(&m.save()).expect("the match");
        assert_eq!(back.players(), rules().players);
        assert_eq!(back.held(), m.held());
        assert_eq!(back.stage(), m.stage());
        // and the next ringers are seats again as they take ropes
        let (mut back, mut r) = (back, Ringers::default());
        r.claim(1, &mut back);
        r.claim(3, &mut back);
        assert_eq!(back.players(), 2);
        // another toy's match isn't this one's
        assert!(restored(&Match::new(Rules::duel()).save()).is_none());
        // what is saved comes back the same, and saves the same again
        let saved = to_save(&m);
        assert_eq!(to_save(&restored(&saved).expect("the match")), saved);
    }
}
