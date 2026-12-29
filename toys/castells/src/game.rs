//! Rounds and the score, on the kit's shared pieces: `toy_kit::rounds` keeps the match (the whole table one
//! colla, `Play::Together`: a castell brought down whole is a round held, a fall ends the run) and
//! `toy_kit::seats` says whose each finger is (each seat its own stencil dye). What the toy adds: how each
//! castell came out as the Concurs names it, the run of towers made in a row (chalked at every seat's
//! edge), tonight's towers (chalked on the barrera) and tonight's record.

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

/// How a round ended, as the Concurs scores a castell: down whole (descarregat), the hand raised but
/// not brought down (carregat), or an attempt that never reached the top (intent). Each with its height.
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
    fn code(self) -> String {
        match self {
            Outcome::Descarregat(l) => format!("d{l}"),
            Outcome::Carregat(l) => format!("c{l}"),
            Outcome::Intent(l) => format!("i{l}"),
        }
    }
    fn parse(s: &str) -> Option<Outcome> {
        let (k, n) = s.split_at(s.char_indices().nth(1)?.0);
        let l: u8 = n.parse().ok().filter(|l| (6..=10).contains(l))?;
        match k {
            "d" => Some(Outcome::Descarregat(l)),
            "c" => Some(Outcome::Carregat(l)),
            "i" => Some(Outcome::Intent(l)),
            _ => None,
        }
    }
}

/// The most towers the wall keeps (older ones give way), and the most a run's row shows.
pub const KEPT: usize = 12;

/// Seconds a castell brought down whole is cheered before the pinya forms again, and a fall is left to
/// watch before the next one (kept short: the table climbs again at once).
pub const CHEER: f64 = 3.2;
pub const AFTER_FALL: f64 = 3.0;

/// How many seats the screen is laid out for: one at each edge of a tablet on the table, three round a
/// phone.
pub fn seats_for(size_pt: [f64; 2]) -> usize {
    if size_pt[0].min(size_pt[1]) >= 700.0 {
        4
    } else {
        3
    }
}

/// The table's game: the kit's match, the run, tonight's towers and the record.
pub struct Game {
    pub m: Match,
    pub seats: Seats,
    /// this run's castells brought down whole, in order (their heights)
    pub run: Vec<u8>,
    /// tonight's castells that reached the top, oldest first: the tally painted on the barrera
    pub made: Vec<Outcome>,
    /// the tallest castell brought down whole tonight (0: none yet)
    pub record: u8,
    /// when the last round ended (s), and how
    pub ended: Option<(f64, Outcome)>,
    /// when the record was last raised (s)
    pub raised: f64,
    /// the seats someone has played from tonight: only theirs carry a row (the bottom always does)
    pub sat: [bool; 6],
}

fn rules(players: usize) -> Rules {
    Rules {
        countdown: 0.0,
        point_pause: CHEER,
        won_pause: 0.8,
        ..Rules::together(players, 50)
    }
}

impl Game {
    pub fn new(size_pt: [f64; 2]) -> Game {
        let n = seats_for(size_pt);
        Game {
            m: Match::new(rules(n)),
            seats: Seats::facing(n, size_pt),
            run: Vec::with_capacity(64),
            made: Vec::with_capacity(KEPT + 1),
            record: 0,
            ended: None,
            raised: -100.0,
            sat: [true, false, false, false, false, false],
        }
    }

    /// The screen changed: the seats laid out again (one more or fewer if it is now a tablet's or a phone's).
    pub fn resize(&mut self, size_pt: [f64; 2]) {
        let n = seats_for(size_pt);
        self.seats.resize(size_pt);
        if n != self.seats.len() {
            self.seats.set_count(n);
            while self.m.players() < n && self.m.join().is_some() {}
        }
    }

    /// Someone played from seat `i`.
    pub fn sat(&mut self, i: u8) {
        if let Some(s) = self.sat.get_mut(i as usize) {
            *s = true;
        }
    }

    /// A touch at `t`: true when it starts a new run (after a fall).
    pub fn touch(&mut self, t: f64) -> bool {
        let was = self.m.round();
        let over = matches!(self.m.stage(), Stage::Won { .. });
        self.m.touch(t);
        over && self.m.round() != was
    }

    pub fn update(&mut self, t: f64) {
        self.m.update(t);
        // left alone after a fall, the next run starts by itself
        if let Stage::Won { for_s, .. } = self.m.stage() {
            if for_s >= AFTER_FALL {
                self.m.restart();
                self.m.touch(t);
            }
        }
    }

    pub fn playing(&self) -> bool {
        self.m.playing()
    }

    /// The round ended so: down whole holds the run; anything else ends it.
    pub fn point(&mut self, o: Outcome, t: f64) {
        if !self.m.playing() {
            return;
        }
        if !matches!(o, Outcome::Intent(_)) {
            if self.made.len() >= KEPT {
                self.made.remove(0);
            }
            self.made.push(o);
        }
        let held = matches!(o, Outcome::Descarregat(_));
        if held {
            if self.run.len() < self.run.capacity() {
                self.run.push(o.levels());
            }
            if o.levels() > self.record {
                self.record = o.levels();
                self.raised = t;
            }
        }
        self.ended = Some((t, o));
        self.m.point(Round::Table { held });
    }

    /// Started: a new round's pinya forms (the run cleared if the last ended it).
    pub fn take_events(&mut self) -> Vec<Event> {
        let ev = self.m.take_events();
        if ev.iter().any(|e| matches!(e, Event::Started(1))) {
            self.run.clear();
        }
        ev
    }

    pub fn save(&self) -> String {
        let made = self
            .made
            .iter()
            .map(|o| o.code())
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{} {}",
            if made.is_empty() { "-" } else { &made },
            self.record
        )
    }

    pub fn restore(&mut self, made: &str, record: &str) {
        self.made = made
            .split(',')
            .filter_map(Outcome::parse)
            .take(KEPT)
            .collect();
        self.record = record
            .parse::<u8>()
            .ok()
            .filter(|l| (6..=10).contains(l))
            .unwrap_or(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_survives_garbage() {
        let mut g = Game::new([400.0, 800.0]);
        g.m.touch(0.0);
        g.point(Outcome::Descarregat(9), 1.0);
        assert_eq!(g.record, 9);
        let s = g.save();
        let mut n = Game::new([400.0, 800.0]);
        let mut it = s.split_whitespace();
        n.restore(it.next().unwrap(), it.next().unwrap());
        assert_eq!(n.made, g.made);
        assert_eq!(n.record, 9);
        n.restore("é,d99,x,,c,d6", "99");
        assert_eq!(n.made, vec![Outcome::Descarregat(6)]);
        assert_eq!(n.record, 0);
    }

    #[test]
    fn a_fall_ends_the_run_and_the_next_starts_by_itself() {
        let mut g = Game::new([400.0, 800.0]);
        g.m.touch(0.0);
        let _ = g.take_events();
        g.point(Outcome::Descarregat(7), 1.0);
        g.update(1.0 + CHEER + 0.1);
        assert!(g.playing());
        assert_eq!(g.run, vec![7]);
        g.point(Outcome::Intent(8), 10.0);
        assert!(!g.playing());
        g.update(10.0 + AFTER_FALL + 0.1);
        assert!(g.playing());
        let _ = g.take_events();
        assert!(g.run.is_empty());
    }
}
