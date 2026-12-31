//! The ringing: eight bells rung full circle, each struck once in every row, the rows following one
//! another as a band rings them. Each bell's next blow has its ideal moment, set by the row it is in, its
//! place in that row and the rhythm (one beat between blows, and a beat's gap before every handstroke row,
//! the open handstroke lead). A bell rings when its rope is pulled: by its own ringer of the tower's band,
//! on time give or take a few hundredths, or by whoever round the table has taken it, as well as they can.
//!
//! A touch rung here is what a band rings for a practice: rounds, "Go" and the plain hunt (every bell
//! moving one place each row, crossing its neighbour, lying two blows at the front and back, until the
//! rows come round), "That's all" and rounds again, then "Stand" and the bells set. Rung well, it gilds a
//! petal of the ceiling's rose (`game.rs`).

/// Bells in the ring.
pub const N: usize = 8;
/// Seconds between blows (a row of eight in two seconds: about a peal's pace on an eleven-hundredweight
/// tenor, 5040 changes in three hours).
pub const BEAT: f64 = 0.25;
/// Rows of rounds before "Go", and after the changes come round (a short practice touch: a party's round
/// is under forty seconds).
pub const ROUNDS_BEFORE: usize = 2;
pub const ROUNDS_AFTER: usize = 1;
/// How early a ringer can pull before the ideal moment (the bell is not yet near its balance before), and
/// how late the band waits before taking a dropped blow.
pub const EARLY: f64 = 0.55;
pub const LATE: f64 = 0.32;
/// A blow within this of its moment is good striking (a finger on glass, following a disc: rougher than a
/// ringer's ear, so a table trying can hold a touch).
pub const GOOD: f64 = 0.12;
/// Blows pulled by hand before a touch is the table's to win or lose: fewer, and the band rang it.
pub const MIN_HAND: u32 = 6;
/// Two blows closer than this clash.
pub const CLASH: f64 = 0.07;
/// Misses running before the band takes a rope back.
pub const GIVE_UP: u32 = 2;
/// How long a rope takes to rise or fall after a pull, the bell swinging through the bottom to its balance
/// (s); then it waits there for its ringer.
pub const SWING: f64 = 1.3;

/// The switches.
pub const RULES: [&str; 3] = [
    "Neighbours swap places",
    "A gap before handstrokes",
    "The band rings the rest",
];
pub const CHANGES: usize = 0;
pub const GAP: usize = 1;
pub const BAND: usize = 2;

pub type Row = [u8; N];
pub const ROUNDS: Row = [0, 1, 2, 3, 4, 5, 6, 7];

/// What the conductor calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    LookTo,
    Go,
    ThatsAll,
    Stand,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A bell struck: which, how far from its moment (s), how hard, by whom.
    Strike {
        bell: usize,
        err: f64,
        by_hand: bool,
        clash: bool,
    },
    /// A rope pulled (heard at once: the sally's thump and the rope through its guide).
    Pull {
        bell: usize,
        by_hand: bool,
    },
    /// A touch on a rope that wasn't ready: the ringer took hold.
    Grab {
        bell: usize,
    },
    Call(Call),
    /// The bells are stood: the touch is over.
    Stood,
}

/// A place in the row, as last struck.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub bell: usize,
    /// the row it was struck in
    pub row: usize,
    pub at: f64,
    pub good: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holder {
    Band,
    /// someone round the table, and their misses running
    Hand {
        misses: u32,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Bell {
    /// the row of this bell's next blow
    pub row: usize,
    /// when it was last pulled, and where its rope was then (0 at handstroke, 1 at backstroke)
    pub pulled: f64,
    pub from: f64,
    pub holder: Holder,
    /// the band's ringer's habit: a little early or late, the same each time
    pub lean: f64,
    /// when it last struck, and whether that blow was good, for the picture
    pub struck: f64,
    pub good: bool,
    pub clashed: f64,
    /// a hand on the rope since (s): the band's hand slides in or away
    pub held_since: f64,
    /// left standing (no one on the rope): its rope hangs still at handstroke
    pub standing: bool,
}

#[derive(Clone, Debug)]
pub struct Tower {
    pub bells: [Bell; N],
    /// every row of this touch so far, and when each begins (its first blow's moment)
    pub rows: Vec<(Row, f64)>,
    /// the plain hunt's step (0: not hunting), and whether the changes have come round
    hunt: usize,
    came_round: Option<usize>,
    /// the row the touch stands at
    stand_at: Option<usize>,
    pub on: [bool; 3],
    pub ringing: bool,
    pub events: Vec<Event>,
    /// this touch's blows by hand (a blow dropped by a hand among them): all, good, clashes
    pub tally: [u32; 3],
    /// this touch's good blows by hand, each bell's
    pub good: [u32; N],
    /// the row as it is being struck: in each place, the bell that last struck there, when, and how well
    pub places: [Place; N],
    calls: [bool; 3],
    seed: u64,
    pub t: f64,
}

fn rnd(seed: &mut u64) -> f64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 11) as f64 / (1u64 << 53) as f64
}

/// The plain hunt's next row: odd steps cross the pairs from the front, even ones from second place.
pub fn hunt_step(r: &Row, step: usize) -> Row {
    let mut o = *r;
    let start = if !step.is_multiple_of(2) { 0 } else { 1 };
    let mut i = start;
    while i + 1 < N {
        o.swap(i, i + 1);
        i += 2;
    }
    o
}

impl Default for Tower {
    fn default() -> Self {
        Tower::new()
    }
}

impl Tower {
    pub fn new() -> Tower {
        let mut seed = 0x0B0B_1775_u64;
        let bells = std::array::from_fn(|_| Bell {
            row: 0,
            pulled: -10.0,
            from: 0.0,
            holder: Holder::Band,
            lean: (rnd(&mut seed) - 0.5) * 0.03,
            struck: -10.0,
            good: true,
            clashed: -10.0,
            held_since: -10.0,
            standing: false,
        });
        Tower {
            bells,
            rows: Vec::with_capacity(64),
            hunt: 0,
            came_round: None,
            stand_at: None,
            on: [true; 3],
            ringing: false,
            events: Vec::with_capacity(64),
            tally: [0; 3],
            good: [0; N],
            places: std::array::from_fn(|i| Place {
                bell: i,
                row: 0,
                at: -10.0,
                good: true,
            }),
            calls: [false; 3],
            seed,
            t: 0.0,
        }
    }

    /// The bells set at handstroke and a touch begins: its first row's first blow at `t0`.
    pub fn begin(&mut self, t0: f64) {
        self.rows.clear();
        self.rows.push((ROUNDS, t0));
        self.hunt = 0;
        self.came_round = None;
        self.stand_at = None;
        self.calls = [false; 3];
        self.tally = [0; 3];
        self.good = [0; N];
        for (i, p) in self.places.iter_mut().enumerate() {
            *p = Place {
                bell: i,
                row: 0,
                at: -10.0,
                good: true,
            };
        }
        self.ringing = true;
        for b in self.bells.iter_mut() {
            b.row = 0;
            b.from = 0.0;
            b.pulled = t0 - 1.0;
            b.standing = false;
        }
    }

    /// The touch's length so far known: rounds, the changes until they come round, rounds, stand.
    fn next_row(&mut self) {
        let (prev, start) = *self.rows.last().unwrap_or(&(ROUNDS, self.t));
        let r = self.rows.len();
        let hunting = self.on[CHANGES] && self.came_round.is_none() && r >= ROUNDS_BEFORE;
        let row = if hunting {
            self.hunt += 1;
            let n = hunt_step(&prev, self.hunt);
            if n == ROUNDS {
                self.came_round = Some(r);
            }
            n
        } else {
            if !self.on[CHANGES] && r >= ROUNDS_BEFORE && self.came_round.is_none() {
                // the changes switched off: the band is called straight into rounds
                self.came_round = Some(r);
            }
            ROUNDS
        };
        // a new row begins a beat after the last blow of the one before, and a beat more before a handstroke
        let gap = if r.is_multiple_of(2) && self.on[GAP] {
            1.0
        } else {
            0.0
        };
        let begins = start + (N as f64 + gap) * BEAT;
        self.rows.push((row, begins));
        if self.stand_at.is_none() {
            if let Some(c) = self.came_round {
                // stand after a few rows of rounds, at a backstroke (a whole pull)
                let mut s = c + ROUNDS_AFTER;
                if s % 2 == 1 {
                    s += 1;
                }
                self.stand_at = Some(s);
            }
        }
    }

    fn row(&mut self, r: usize) -> (Row, f64) {
        while self.rows.len() <= r && self.rows.len() < 400 {
            self.next_row();
        }
        self.rows[r.min(self.rows.len() - 1)]
    }

    /// The moment bell `b` should strike its next blow.
    pub fn ideal(&mut self, b: usize) -> f64 {
        let r = self.bells[b].row;
        let (row, start) = self.row(r);
        let place = row.iter().position(|&x| x as usize == b).unwrap_or(b);
        start + place as f64 * BEAT
    }

    /// The bell's place in row `r` (0 leads).
    pub fn place(&mut self, b: usize, r: usize) -> usize {
        let (row, _) = self.row(r);
        row.iter().position(|&x| x as usize == b).unwrap_or(b)
    }

    /// Whether bell `b` still has blows to strike in this touch.
    fn due(&self, b: usize) -> bool {
        self.ringing && self.stand_at.is_none_or(|s| self.bells[b].row < s)
    }

    /// Where bell `b`'s rope is at `t`: 0 the sally in the ringer's hands, 1 the tail end; and how hard it was
    /// just pulled down (0..1).
    pub fn rope(&mut self, b: usize, t: f64) -> (f64, f64) {
        let bell = self.bells[b];
        if bell.standing {
            return (0.0, 0.0);
        }
        let to = if bell.row.is_multiple_of(2) { 0.0 } else { 1.0 };
        if (bell.from - to).abs() < 1e-9 || !self.ringing {
            return (to, 0.0);
        }
        let arrive = if self.due(b) {
            self.ideal(b)
        } else {
            bell.pulled + N as f64 * BEAT
        };
        // the rope rushes through its travel as the bell swings down and up, then waits at the balance
        let span = (arrive - bell.pulled).clamp(0.4, SWING);
        let u = ((t - bell.pulled) / span).clamp(0.0, 1.0);
        // the bell swings fast through the bottom and slows to its balance, lingering there: the rope likewise
        let s = u * u * u * (u * (u * 6.0 - 15.0) + 10.0);
        let pull = ((t - bell.pulled) / 0.22).clamp(0.0, 1.0);
        let jerk = (std::f64::consts::PI * pull).sin() * (1.0 - pull);
        (bell.from + (to - bell.from) * s, jerk)
    }

    /// How near bell `b`'s next blow is, for its ringer to see it coming: 0 more than `EARLY` before its
    /// moment, rising to 1 at the moment, and 0 again once struck.
    pub fn cue(&mut self, b: usize, t: f64) -> f64 {
        if b >= N || !self.due(b) {
            return 0.0;
        }
        let left = self.ideal(b) - t;
        (1.0 - left / EARLY).clamp(0.0, 1.0)
    }

    /// A finger came down on bell `b`'s rope: it is theirs now, and pulled if it's ready.
    pub fn touch(&mut self, b: usize, t: f64) {
        if b >= N {
            return;
        }
        if self.bells[b].holder == Holder::Band {
            self.bells[b].holder = Holder::Hand { misses: 0 };
            self.bells[b].held_since = t;
        }
        if !self.due(b) {
            self.events.push(Event::Grab { bell: b });
            return;
        }
        let ideal = self.ideal(b);
        if t < ideal - EARLY {
            self.events.push(Event::Grab { bell: b });
            return;
        }
        if let Holder::Hand { misses } = &mut self.bells[b].holder {
            *misses = 0;
        }
        self.strike(b, t, ideal, true);
    }

    fn strike(&mut self, b: usize, t: f64, ideal: f64, by_hand: bool) {
        let err = t - ideal;
        let row = self.bells[b].row;
        let place = self.place(b, row);
        // a clash: another bell struck right on top of this one
        let clash = self
            .bells
            .iter()
            .enumerate()
            .any(|(i, o)| i != b && (t - o.struck).abs() < CLASH)
            && err.abs() > GOOD * 0.6;
        let bell = &mut self.bells[b];
        bell.from = if bell.standing || bell.row.is_multiple_of(2) {
            0.0
        } else {
            1.0
        };
        bell.standing = false;
        bell.row += 1;
        bell.pulled = t;
        bell.struck = t;
        bell.good = err.abs() < GOOD;
        if clash {
            bell.clashed = t;
        }
        let good = bell.good;
        if by_hand {
            self.tally[0] += 1;
            self.tally[1] += u32::from(good);
            self.tally[2] += u32::from(clash);
            self.good[b] += u32::from(good);
        }
        self.places[place.min(N - 1)] = Place {
            bell: b,
            row,
            at: t,
            good,
        };
        self.events.push(Event::Pull { bell: b, by_hand });
        self.events.push(Event::Strike {
            bell: b,
            err,
            by_hand,
            clash,
        });
    }

    /// Runs to `t`: the band rings its ropes, dropped blows are caught, the conductor calls.
    pub fn run(&mut self, t: f64) {
        self.t = t;
        if !self.ringing {
            return;
        }
        for b in 0..N {
            if !self.due(b) {
                continue;
            }
            let ideal = self.ideal(b);
            match self.bells[b].holder {
                Holder::Band if self.on[BAND] => {
                    let at = ideal + self.bells[b].lean;
                    if t >= at {
                        let jitter = (rnd(&mut self.seed) - 0.5) * 0.02;
                        self.strike(b, at + jitter.min(0.0), ideal, false);
                    }
                }
                Holder::Band => {
                    // nobody on the rope: the bell is left standing, a gap in every row
                    if t >= ideal + LATE {
                        self.bells[b].row += 1;
                        self.bells[b].standing = true;
                    }
                }
                Holder::Hand { misses } => {
                    if t >= ideal + LATE {
                        // dropped: the band's ringer beside them catches it, late, and it counts against
                        // the table as a blow struck badly
                        let m = misses + 1;
                        self.tally[0] += 1;
                        self.bells[b].holder = if m >= GIVE_UP {
                            self.bells[b].held_since = t;
                            Holder::Band
                        } else {
                            Holder::Hand { misses: m }
                        };
                        if self.on[BAND] || m < GIVE_UP {
                            self.strike(b, t, ideal, false);
                        } else {
                            self.bells[b].row += 1;
                            self.bells[b].standing = true;
                        }
                    }
                }
            }
        }
        self.conduct(t);
    }

    fn conduct(&mut self, t: f64) {
        let r = self.bells.iter().map(|b| b.row).min().unwrap_or(0);
        // "Go" as the treble leads at handstroke before the changes; "That's all" in the row before they
        // come round; "Stand" a whole pull before the end
        if self.on[CHANGES] && !self.calls[0] && r + 2 >= ROUNDS_BEFORE {
            self.calls[0] = true;
            self.events.push(Event::Call(Call::Go));
        }
        if let Some(c) = self.came_round {
            if !self.calls[1] && r + 1 >= c && self.calls[0] {
                self.calls[1] = true;
                self.events.push(Event::Call(Call::ThatsAll));
            }
        }
        if let Some(s) = self.stand_at {
            if !self.calls[2] && r + 2 >= s {
                self.calls[2] = true;
                self.events.push(Event::Call(Call::Stand));
            }
            let done = self.bells.iter().all(|b| b.row >= s);
            let last = self.bells.iter().map(|b| b.struck).fold(f64::MIN, f64::max);
            if done && t > last + 0.8 {
                self.ringing = false;
                self.events.push(Event::Stood);
            }
        }
    }

    /// Whether this touch was struck well enough by hand to gild a petal.
    pub fn well_struck(&self) -> bool {
        let [all, good, clash] = self.tally;
        all >= MIN_HAND && good as f64 >= 0.5 * all as f64 && (clash as f64) < 0.25 * all as f64
    }

    /// How many ropes are held round the table.
    pub fn hands(&self) -> usize {
        self.bells
            .iter()
            .filter(|b| matches!(b.holder, Holder::Hand { .. }))
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_hunt_on_eight_comes_round_in_sixteen() {
        let mut r = ROUNDS;
        for s in 1..=16 {
            r = hunt_step(&r, s);
            assert_eq!(r == ROUNDS, s == 16, "step {s}");
        }
    }

    #[test]
    fn the_band_alone_rings_a_whole_touch_and_stands() {
        let mut t = Tower::new();
        t.begin(1.0);
        let mut x = 0.0;
        let mut strikes = 0;
        let mut stood = false;
        while x < 120.0 && !stood {
            x += 0.01;
            t.run(x);
            for e in t.events.drain(..) {
                match e {
                    Event::Strike { .. } => strikes += 1,
                    Event::Stood => stood = true,
                    _ => {}
                }
            }
        }
        assert!(stood);
        // rounds, sixteen changes, rounds to a whole pull, each row eight blows
        assert_eq!(strikes % N, 0);
        assert!((18..=20).contains(&(strikes / N)), "{} rows", strikes / N);
        assert!(x > 30.0 && x < 42.0, "a touch of {x} s");
    }

    #[test]
    fn a_hand_on_time_strikes_well_and_one_dropped_is_caught() {
        let mut t = Tower::new();
        t.begin(1.0);
        let mut x = 0.0;
        while x < 20.0 {
            x += 0.005;
            let ideal = t.ideal(3);
            if (x - ideal).abs() < 0.003 && x < 12.0 {
                t.touch(3, x);
            }
            t.run(x);
        }
        // every blow pulled was good; the two dropped after count against it
        assert!(t.tally[1] >= 3);
        assert_eq!(t.tally[1] + GIVE_UP, t.tally[0]);
        // after 12 s the hand stops: the band takes the rope back after its misses
        assert_eq!(t.bells[3].holder, Holder::Band);
    }

    /// A touch played by a hand on one rope: pulls at the moment plus `err(k)` for its `k`th blow, or none;
    /// the tally at the end.
    fn play(err: impl Fn(usize) -> Option<f64>) -> Tower {
        let mut t = Tower::new();
        t.begin(1.0);
        let mut x = 0.0;
        let mut planned: Option<(usize, Option<f64>)> = None;
        while x < 60.0 && t.ringing {
            x += 0.004;
            let row = t.bells[4].row;
            if t.due(4) && planned.is_none_or(|p| p.0 != row) {
                let ideal = t.ideal(4);
                planned = Some((row, err(row).map(|e| ideal + e)));
            }
            if let Some((row, Some(at))) = planned {
                if x >= at && t.bells[4].row == row {
                    t.touch(4, x);
                }
            }
            t.run(x);
            t.events.clear();
        }
        t
    }

    #[test]
    fn a_rough_hand_holds_a_touch_and_a_careless_one_does_not() {
        // trying: each blow within about a tenth either side, now early, now late
        let rough = play(|k| Some(0.1 * (k as f64 * 2.39).sin()));
        assert!(rough.well_struck(), "rough {:?}", rough.tally);
        // tapping as the disc appears (half a second early), or catching one blow in three
        let early = play(|_| Some(-0.5));
        assert!(!early.well_struck(), "early {:?}", early.tally);
        let lazy = play(|k| (k % 3 == 0).then_some(0.0));
        assert!(!lazy.well_struck(), "lazy {:?}", lazy.tally);
        // nothing: the band rang it, and the touch still ends
        let none = play(|_| None);
        assert!(!none.ringing && none.tally[0] == 0);
    }
}
