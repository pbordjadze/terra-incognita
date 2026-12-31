//! Rounds, seats and scores, on the kit's shared pieces (`toy_kit::seats`, `toy_kit::rounds`): the seats round
//! the screen's edges, a finger belonging to the seat it came down in; a match of one round, the low tide,
//! started by a touch, won by the seat whose male the females visited most, and started again by a touch once
//! the winner has stood a moment.
//!
//! What this toy adds is the round's own score: the visits each seat's male gets during the one low tide
//! (`Tide`), which choose the round's winner when the water comes back; and which seats a finger has claimed
//! this round (a seat no finger has touched is played by the beach).

pub use toy_kit::rounds::{Event, Match, Outcome, Play, Rules, Stage};
pub use toy_kit::seats::{Edge, Seat, Seats};

/// A round: one low tide (seconds).
pub const ROUND_S: f64 = 40.0;
/// A played seat wins only this many visits or more ahead of the beach's best crab: a finger waving at
/// random now and then gets about as many as the beach's own, one waiting out each hush gets several times more.
pub const MARGIN: u32 = 2;
/// The winner stands this long before a touch may start the next round (seconds).
pub const WON_PAUSE: f64 = 3.0;

/// The match's shape: everyone for themselves, one round, no count-in (the beach is already waving).
pub fn rules(players: usize) -> Rules {
    Rules {
        players,
        play: Play::Against,
        first_to: 1,
        countdown: 0.0,
        point_pause: 1.0,
        won_pause: WON_PAUSE,
    }
}

/// How many seats a screen of `size` points has: six round a tablet, four round a phone.
pub fn seat_count(size: [f32; 2]) -> usize {
    if size[0].min(size[1]) >= 600.0 {
        6
    } else {
        4
    }
}

/// The point in front of a seat's player, `inset` points in from their edge, and the way in from there
/// (screen points, y down).
pub fn home(seat: &Seat, inset: f32) -> ([f32; 2], [f32; 2]) {
    let [across, deep] = seat.size();
    let p = seat.to_screen([across * 0.5, (inset as f64).min(deep * 0.9)]);
    let up = seat.edge.up();
    ([p[0] as f32, p[1] as f32], [up[0] as f32, up[1] as f32])
}

/// The low tide's own score: each seat's visits, and which seats a finger has claimed.
#[derive(Clone, Debug, Default)]
pub struct Tide {
    pub visits: Vec<u32>,
    /// When each seat last got a visit (of two with as many, the first to get there wins).
    last: Vec<f64>,
    pub human: Vec<bool>,
}

impl Tide {
    pub fn new(n: usize) -> Tide {
        Tide {
            visits: vec![0; n],
            last: vec![0.0; n],
            human: vec![false; n],
        }
    }

    /// A new low tide at `t`: no visits, no seat claimed.
    pub fn clear(&mut self, t: f64) {
        self.visits.iter_mut().for_each(|v| *v = 0);
        self.last.iter_mut().for_each(|l| *l = t);
        self.human.iter_mut().for_each(|h| *h = false);
    }

    pub fn visit(&mut self, seat: usize, t: f64) {
        if let Some(v) = self.visits.get_mut(seat) {
            *v = v.saturating_add(1).min(99);
            self.last[seat] = t;
        }
    }

    /// A wave out of step: one of the seat's marks is smoothed over.
    pub fn unvisit(&mut self, seat: usize) {
        if let Some(v) = self.visits.get_mut(seat) {
            *v = v.saturating_sub(1);
        }
    }

    pub fn claim(&mut self, seat: usize) {
        if let Some(h) = self.human.get_mut(seat) {
            *h = true;
        }
    }

    pub fn most(&self) -> u32 {
        self.visits.iter().copied().max().unwrap_or(0)
    }

    /// The seat ahead: the most visits, and of those the first to get there; none while nobody has any.
    pub fn leader(&self) -> Option<usize> {
        let best = self.most();
        if best == 0 {
            return None;
        }
        (0..self.visits.len())
            .filter(|&i| self.visits[i] == best)
            .min_by(|&a, &b| self.last[a].total_cmp(&self.last[b]))
    }

    /// The round's winner when the water comes: the played seat with the most visits (of two with as many,
    /// the first there), if it is `MARGIN` ahead of `beach`, the most the beach's own crabs had; else the
    /// beach keeps her (None), so a table that sits still, hammers or waves at random never wins.
    pub fn winner(&self, beach: u32) -> Option<usize> {
        let best = (0..self.visits.len())
            .filter(|&i| self.human[i])
            .map(|i| self.visits[i])
            .max()?;
        if best < beach + MARGIN {
            return None;
        }
        (0..self.visits.len())
            .filter(|&i| self.human[i] && self.visits[i] == best)
            .min_by(|&a, &b| self.last[a].total_cmp(&self.last[b]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_round_starts_plays_and_ends() {
        let mut m = Match::new(rules(3));
        let mut tide = Tide::new(3);
        m.update(2.0);
        assert!(m.touch(2.0));
        assert!(m.playing());
        tide.clear(2.0);
        tide.visit(2, 10.0);
        tide.visit(0, 11.0);
        tide.visit(0, 12.0);
        assert_eq!(tide.leader(), Some(0));
        m.update(42.0);
        m.point(Outcome::Seat(0));
        assert!(matches!(m.stage(), Stage::Won { .. }));
        assert!(m.touch(43.0), "the match's: the winner stands");
        assert!(!m.playing());
        m.update(46.0);
        assert!(m.touch(46.0));
        assert!(m.playing(), "a touch after the pause starts the next");
    }

    #[test]
    fn the_beach_keeps_her_unless_a_player_beats_it() {
        let mut tide = Tide::new(3);
        tide.clear(0.0);
        tide.visit(1, 3.0);
        tide.visit(1, 4.0);
        assert_eq!(tide.winner(0), None, "no seat played");
        tide.claim(1);
        assert_eq!(tide.winner(1), None, "only one more than the beach's best");
        assert_eq!(tide.winner(0), Some(1));
    }

    #[test]
    fn ties_go_to_the_first_there() {
        let mut tide = Tide::new(4);
        tide.clear(0.0);
        assert_eq!(tide.leader(), None);
        tide.visit(3, 5.0);
        tide.visit(1, 6.0);
        assert_eq!(tide.leader(), Some(3));
    }

    #[test]
    fn homes_are_on_the_screen() {
        for n in 1..=6 {
            for size in [[390.0, 844.0], [1376.0, 1032.0]] {
                let s = Seats::facing(n, size);
                for seat in s.iter() {
                    let (p, _) = home(seat, 80.0);
                    assert!(
                        p[0] > 0.0 && p[0] < size[0] as f32 && p[1] > 0.0 && p[1] < size[1] as f32
                    );
                }
            }
        }
    }
}
