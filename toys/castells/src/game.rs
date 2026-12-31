//! Rounds and the score, on the kit's shared pieces: `toy_kit::rounds` keeps the match (`Play::Against`: each
//! seat a colla of its own in the one pinya, and a tower brought down whole is won by the seat whose hands
//! held it where it leaned, first to three) and `toy_kit::seats` says whose each finger is (each seat its own
//! stencil dye). A tower that falls, or that no seat held, is nobody's; a table that only watches never wins.

use toy_kit::rounds::{Event, Match, Outcome as Round, Rules, Stage};
use toy_kit::seats::Seats;
/// A small, fast, seeded random source.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// −1..1
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
    /// A standard normal draw (Box–Muller).
    pub fn gauss(&mut self) -> f64 {
        let a = self.unit().max(1e-12);
        let b = self.unit();
        (-2.0 * a.ln()).sqrt() * (std::f64::consts::TAU * b).cos()
    }
}

/// How a round ended, as the Concurs names a castell: down whole (descarregat), the hand raised but not
/// brought down (carregat), or an attempt that never reached the top (intent). Each with its height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Descarregat(u8),
    Carregat(u8),
    Intent(u8),
}

impl Outcome {
    pub fn levels(self) -> u8 {
        match self {
            Outcome::Descarregat(l) | Outcome::Carregat(l) | Outcome::Intent(l) => l,
        }
    }
}

/// Towers a seat must win to win the night.
pub const FIRST_TO: u32 = 3;

/// Seconds a tower's result stands before the pinya forms again (a tower down whole cheered, a fall left to
/// watch), and the night's winner before a new night starts by itself.
pub const CHEER: f64 = 3.2;
pub const WON: f64 = 6.5;

/// How many seats the screen is laid out for: one at each edge of a tablet on the table, three round a
/// phone.
pub fn seats_for(size_pt: [f64; 2]) -> usize {
    if size_pt[0].min(size_pt[1]) >= 700.0 {
        4
    } else {
        3
    }
}

/// The table's game: the kit's match and who has played.
pub struct Game {
    pub m: Match,
    pub seats: Seats,
    /// when the last tower was won (s), and by whom
    pub won_at: Option<(f64, usize)>,
    /// the seats someone has played from this night: only theirs carry a row (the bottom always does)
    pub sat: [bool; 6],
}

fn rules(players: usize) -> Rules {
    Rules {
        players,
        first_to: FIRST_TO,
        countdown: 0.0,
        point_pause: CHEER,
        won_pause: 2.5,
        ..Rules::duel()
    }
}

impl Game {
    pub fn new(size_pt: [f64; 2]) -> Game {
        let n = seats_for(size_pt);
        Game {
            m: Match::new(rules(n)),
            seats: Seats::facing(n, size_pt),
            won_at: None,
            sat: [true, false, false, false, false, false],
        }
    }

    /// The screen changed at `t`: the seats laid out again (one more or fewer if it is now a tablet's or a
    /// phone's). A seat more joins the night; a seat fewer starts a new night, so no seat left off the screen
    /// keeps a score.
    pub fn resize(&mut self, size_pt: [f64; 2], t: f64) {
        let n = seats_for(size_pt);
        self.seats.resize(size_pt);
        if n != self.seats.len() {
            self.seats.set_count(n);
            while self.m.players() < n && self.m.join().is_some() {}
        }
        if self.m.players() > n {
            self.m = Match::new(rules(n));
            self.m.touch(t);
            self.won_at = None;
            self.new_night();
        }
    }

    /// A new night: only the bottom's row until someone plays.
    fn new_night(&mut self) {
        self.sat = [true, false, false, false, false, false];
    }

    /// The seats that reach both sides of the pinya: across the whole screen's width.
    pub fn spans(&self, width_pt: f64) -> [bool; crate::tower::SEATS] {
        let mut out = [false; crate::tower::SEATS];
        for (o, s) in out.iter_mut().zip(self.seats.iter()) {
            *o = s.rect[2] > width_pt * 0.75;
        }
        out
    }

    /// Someone played from seat `i`.
    pub fn sat(&mut self, i: u8) {
        if let Some(s) = self.sat.get_mut(i as usize) {
            *s = true;
        }
    }

    /// A touch: once a won night has stood its pause, it starts the next.
    pub fn touch(&mut self, t: f64) {
        let won = matches!(self.m.stage(), Stage::Won { .. });
        self.m.touch(t);
        if won && !matches!(self.m.stage(), Stage::Won { .. }) {
            self.new_night();
        }
    }

    pub fn update(&mut self, t: f64) {
        self.m.update(t);
        // left alone after the night is won, the next starts by itself
        if let Stage::Won { for_s, .. } = self.m.stage() {
            if for_s >= WON {
                self.m.restart();
                self.m.touch(t);
                self.new_night();
            }
        }
    }

    pub fn playing(&self) -> bool {
        self.m.playing()
    }

    /// The night's winner, while it stands.
    pub fn winner(&self) -> Option<usize> {
        self.won_for().map(|w| w.0)
    }

    /// The night's winner and how long it has stood (s).
    pub fn won_for(&self) -> Option<(usize, f64)> {
        match self.m.stage() {
            Stage::Won {
                outcome: Round::Seat(i),
                for_s,
            } => Some((i, for_s)),
            _ => None,
        }
    }

    /// The tower is decided, crowned for `crown` (the seat whose hands held it when the hand went up): the
    /// hand up (carregat) or down whole, it is that seat's; fallen before the hand, or held by no one, it is
    /// nobody's. Called once a tower: when the enxaneta's hand goes up, or when it falls before.
    pub fn point(&mut self, o: Outcome, crown: Option<u8>, t: f64) {
        if !self.m.playing() {
            return;
        }
        let who = crown
            .map(usize::from)
            .filter(|&i| !matches!(o, Outcome::Intent(_)) && self.m.is_in(i));
        match who {
            Some(i) => {
                self.won_at = Some((t, i));
                self.m.point(Round::Seat(i));
            }
            None => self.m.point(Round::Draw),
        }
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        self.m.take_events()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tower_crowned_is_its_crowns_and_a_fall_is_nobodys() {
        let mut g = Game::new([400.0, 800.0]);
        g.m.touch(0.0);
        let _ = g.take_events();
        g.point(Outcome::Descarregat(7), Some(1), 1.0);
        assert_eq!(g.m.scores(), &[0, 1, 0]);
        g.update(1.0 + CHEER + 0.1);
        assert!(g.playing());
        g.point(Outcome::Carregat(8), Some(1), 10.0);
        assert_eq!(g.m.scores(), &[0, 2, 0], "the hand up is enough");
        g.update(10.0 + CHEER + 0.1);
        g.point(Outcome::Descarregat(6), None, 20.0);
        g.update(20.0 + CHEER + 0.1);
        g.point(Outcome::Intent(9), Some(2), 30.0);
        assert_eq!(g.m.scores(), &[0, 2, 0]);
    }

    #[test]
    fn three_towers_win_the_night_and_the_next_starts_by_itself() {
        let mut g = Game::new([400.0, 800.0]);
        g.m.touch(0.0);
        let mut t = 0.0;
        for _ in 0..FIRST_TO {
            t += 20.0;
            g.update(t);
            g.point(Outcome::Descarregat(7), Some(2), t);
        }
        assert_eq!(g.winner(), Some(2));
        g.update(t + WON + 0.1);
        assert!(g.playing());
        assert_eq!(g.m.scores(), &[0, 0, 0]);
    }

    #[test]
    fn a_touch_that_starts_the_next_night_clears_its_seats() {
        let mut g = Game::new([400.0, 800.0]);
        g.m.touch(0.0);
        let mut t = 0.0;
        for _ in 0..FIRST_TO {
            t += 20.0;
            g.update(t);
            g.sat(2);
            g.point(Outcome::Descarregat(7), Some(2), t);
        }
        assert_eq!(g.winner(), Some(2));
        // the winner stands its pause, then a touch (before the night restarts by itself)
        let at = t + 3.0;
        assert!(at < t + WON);
        g.touch(at);
        assert!(g.playing());
        assert_eq!(g.sat, [true, false, false, false, false, false]);
    }

    #[test]
    fn a_seat_fewer_starts_a_new_night() {
        let mut g = Game::new([800.0, 1000.0]);
        g.m.touch(0.0);
        assert_eq!(g.m.players(), 4);
        g.sat(3);
        g.point(Outcome::Descarregat(7), Some(3), 1.0);
        g.resize([400.0, 800.0], 2.0);
        assert_eq!(g.seats.len(), 3);
        assert_eq!(g.m.players(), 3);
        assert_eq!(g.m.scores(), &[0, 0, 0]);
        assert!(g.playing());
        assert!(!g.sat[3]);
        g.resize([800.0, 1000.0], 3.0);
        assert_eq!(g.m.players(), 4, "a seat more joins");
    }
}
