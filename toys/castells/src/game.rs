//! Rounds and the score, kept narrow so the toy can move onto the kit's shared pieces (`toy_kit::rounds`)
//! by a rename: one side (the whole table is one colla, cooperative), a round's start and end, and the
//! score as the towers made. Phases follow the kit's names: Ready (the pinya forming, a touch joins),
//! Playing (the tower standing), Point (the round's end, a moment to watch; a touch starts the next).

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchPhase {
    Ready,
    Playing,
    Point,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MatchEvent {
    Started,
    Go,
    Point(Outcome),
}

/// The most towers the wall keeps (older ones give way).
pub const KEPT: usize = 12;

pub struct Match {
    pub phase: MatchPhase,
    /// when the phase began (s)
    pub since: f64,
    /// the castells made, oldest first: the tally painted on the barrera
    pub made: Vec<Outcome>,
    events: Vec<MatchEvent>,
}

impl Match {
    pub fn new() -> Match {
        Match {
            phase: MatchPhase::Ready,
            since: 0.0,
            made: Vec::with_capacity(KEPT + 1),
            events: Vec::with_capacity(8),
        }
    }
    /// A touch: after a round, it starts the next at once. Returns whether it did.
    pub fn touch(&mut self, t: f64) -> bool {
        if self.phase == MatchPhase::Point {
            self.start(t);
            return true;
        }
        false
    }
    pub fn start(&mut self, t: f64) {
        self.phase = MatchPhase::Ready;
        self.since = t;
        self.events.push(MatchEvent::Started);
    }
    pub fn go(&mut self, t: f64) {
        self.phase = MatchPhase::Playing;
        self.since = t;
        self.events.push(MatchEvent::Go);
    }
    pub fn playing(&self) -> bool {
        self.phase == MatchPhase::Playing
    }
    /// The round ended so.
    pub fn point(&mut self, o: Outcome, t: f64) {
        if self.phase == MatchPhase::Point {
            return;
        }
        self.phase = MatchPhase::Point;
        self.since = t;
        // only a castell that reached the top is chalked on the wall
        if !matches!(o, Outcome::Intent(_)) {
            if self.made.len() >= KEPT {
                self.made.remove(0);
            }
            self.made.push(o);
        }
        self.events.push(MatchEvent::Point(o));
    }
    /// The score (one side): towers brought down whole, and those only loaded.
    pub fn scores(&self) -> [usize; 2] {
        let d = self
            .made
            .iter()
            .filter(|o| matches!(o, Outcome::Descarregat(_)))
            .count();
        [d, self.made.len() - d]
    }
    pub fn take_events(&mut self) -> Vec<MatchEvent> {
        std::mem::take(&mut self.events)
    }
    pub fn save(&self) -> String {
        self.made
            .iter()
            .map(|o| o.code())
            .collect::<Vec<_>>()
            .join(",")
    }
    pub fn restore(&mut self, s: &str) {
        self.made = s.split(',').filter_map(Outcome::parse).take(KEPT).collect();
    }
}

impl Default for Match {
    fn default() -> Self {
        Match::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_survives_garbage() {
        let mut m = Match::new();
        m.point(Outcome::Descarregat(9), 1.0);
        m.start(2.0);
        m.point(Outcome::Carregat(7), 3.0);
        let s = m.save();
        let mut n = Match::new();
        n.restore(&s);
        assert_eq!(n.made, m.made);
        n.restore("é,d99,x,,c,d6");
        assert_eq!(n.made, vec![Outcome::Descarregat(6)]);
    }
}
