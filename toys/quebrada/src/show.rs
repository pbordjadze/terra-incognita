//! The evening's show: five divers in turn, from the low ledge (12 m) up to the platform at 35 m where the
//! diver stands to watch the waves come in (Wikipedia, "La Quebrada (Acapulco)"). A diver pushed off is in
//! the air as long as gravity says (1.6 s from 12 m, 2.7 s from 35 m), so you must go while the wave
//! you want is still out at sea. Where the surge is in when he arrives he goes into deep white water;
//! where it has drained he meets the floor (gently, here). Each dive hangs a paper flag on the string over
//! the cove: a big one for white water, a small one for clean water, none for the shallows. The best show
//! stays on the string above.
//!
//! Left alone the show plays itself (the divers choose their own waves, and not always well); a touch
//! takes it over, and the next diver waits for you.

use crate::sea::{self, Sea};

/// The ledge each diver of the show goes from (m above the mean level).
pub const LEDGES: [f64; 5] = [12.0, 24.0, 24.0, 35.0, 35.0];
pub const DIVES: usize = LEDGES.len();
/// The ledges' edge and where a diver comes into the water (m from the cliff's foot).
pub const EDGE: f64 = -0.4;
pub const LAND: f64 = 5.2;
const G: f64 = 9.81;
/// How long a diver takes to walk out to the edge, how long he is under, and back up waving (s).
pub const WALK: f64 = 0.7;
pub const UNDER: f64 = 0.75;
pub const UP: f64 = 1.2;
/// The little upward spring of the push (m/s).
const SPRING: f64 = 1.6;
/// A move of the clock longer than this between frames (s) is a jump, not time played: the host's frames
/// come at most a tenth of a second apart.
pub const GAP: f64 = 1.0;

/// The jump in the clock from `last` to `t`, if it is one: the first frame on the host's clock (Terra's,
/// running since Terra opened), or back from the background. The toy's times shift by it (`Show::rebase`,
/// `Sea::rebase`), so it opens calmly and takes up where it was.
pub fn jump(last: f64, t: f64) -> Option<f64> {
    let gap = t - last;
    (gap.abs() > GAP).then_some(gap)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    White,
    Clean,
    Shallow,
}

impl Grade {
    pub fn of(depth: f64) -> Grade {
        if depth >= sea::WHITE {
            Grade::White
        } else if depth >= sea::CLEAN {
            Grade::Clean
        } else {
            Grade::Shallow
        }
    }
    pub fn points(self) -> u32 {
        match self {
            Grade::White => 2,
            Grade::Clean => 1,
            Grade::Shallow => 0,
        }
    }
    pub fn code(self) -> u8 {
        match self {
            Grade::White => 2,
            Grade::Clean => 1,
            Grade::Shallow => 0,
        }
    }
    pub fn from_code(c: u8) -> Grade {
        match c {
            2 => Grade::White,
            1 => Grade::Clean,
            _ => Grade::Shallow,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// walking out along the ledge to its edge
    Walk { since: f64 },
    /// at the edge, arms up, watching the sea
    Ready { since: f64 },
    /// in the air: pushed off at `from`, arriving at `until`
    Air { from: f64, until: f64, grade: Grade },
    /// under the water
    Under { since: f64, grade: Grade },
    /// back up, waving, swimming off
    Up { since: f64, grade: Grade },
    /// between shows
    Rest { since: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a diver pushed off from a ledge `h` high
    Push {
        h: f64,
        fall: f64,
    },
    Entry {
        grade: Grade,
        streak: u32,
    },
    Surface {
        grade: Grade,
    },
    /// the show's flags taken down, a new show begun
    Gust,
    /// the show beat the best
    Best,
}

pub struct Show {
    pub phase: Phase,
    /// which diver of the show (0..DIVES)
    pub diver: usize,
    /// the flags hung so far this show, and the best show's
    pub flags: [Option<Grade>; DIVES],
    pub best: [Option<Grade>; DIVES],
    pub best_points: u32,
    /// white-water dives in a row
    pub streak: u32,
    /// whether the reader is playing (else it plays itself)
    pub playing: bool,
    /// the last touch (s)
    pub touched: f64,
    /// when the flags were last blown off (s), for the drawing
    pub gust: f64,
    /// the flags the gust is carrying away, and the old show's
    pub blown: [Option<Grade>; DIVES],
    /// the toy's own diver's choice: when it will go (s)
    plan: Option<f64>,
    choice: sea::Rng,
    pub events: Vec<Event>,
}

/// How long a diver from `h` m is in the air (s), springing up a little as he pushes off.
pub fn fall_time(h: f64) -> f64 {
    (SPRING + (SPRING * SPRING + 2.0 * G * h).sqrt()) / G
}

/// Where a diver is `u` seconds into a dive of `fall` seconds from `h` (m from the cliff's foot, m up).
pub fn arc(h: f64, fall: f64, u: f64) -> [f64; 2] {
    // with the rule switched off he takes the same path in less time: the path's own clock runs faster
    let real = fall_time(h);
    let s = (u / fall.max(1e-3)).clamp(0.0, 1.0) * real;
    let vx = (LAND - EDGE) / real;
    [EDGE + vx * s, h + SPRING * s - 0.5 * G * s * s]
}

impl Show {
    pub fn new() -> Show {
        Show {
            // it opens with the first diver already at the edge, the first wave of a set coming in
            phase: Phase::Ready { since: -1.0 },
            diver: 0,
            flags: [None; DIVES],
            best: [None; DIVES],
            best_points: 0,
            streak: 0,
            playing: false,
            touched: -100.0,
            gust: -100.0,
            blown: [None; DIVES],
            plan: None,
            choice: sea::Rng::new(77),
            events: Vec::with_capacity(8),
        }
    }

    /// The clock jumped by `gap` (s): every time the show holds comes that much later.
    pub fn rebase(&mut self, gap: f64) {
        self.phase = match self.phase {
            Phase::Walk { since } => Phase::Walk { since: since + gap },
            Phase::Ready { since } => Phase::Ready { since: since + gap },
            Phase::Air { from, until, grade } => Phase::Air {
                from: from + gap,
                until: until + gap,
                grade,
            },
            Phase::Under { since, grade } => Phase::Under {
                since: since + gap,
                grade,
            },
            Phase::Up { since, grade } => Phase::Up {
                since: since + gap,
                grade,
            },
            Phase::Rest { since } => Phase::Rest { since: since + gap },
        };
        self.touched += gap;
        self.gust += gap;
        if let Some(go) = &mut self.plan {
            *go += gap;
        }
    }

    /// The ledge the diver now out goes from: left alone the show is all from the platform (the card's
    /// dive the tallest), the reader's climbs from the low ledge to it.
    pub fn ledge(&self) -> f64 {
        if self.playing {
            LEDGES[self.diver.min(DIVES - 1)]
        } else {
            LEDGES[DIVES - 1]
        }
    }

    pub fn fall(&self, sea: &Sea) -> f64 {
        if sea.on[sea::TAKES_TIME] {
            fall_time(self.ledge())
        } else {
            0.25
        }
    }

    fn points(flags: &[Option<Grade>; DIVES]) -> u32 {
        flags.iter().flatten().map(|g| g.points()).sum()
    }

    /// Takes the flags down and starts a new show from the first diver.
    fn new_show(&mut self, t: f64) {
        self.blown = self.flags;
        self.flags = [None; DIVES];
        self.streak = 0;
        self.gust = t;
        self.events.push(Event::Gust);
    }

    /// A touch at `t`. The first touch takes the show over (a new show, the old flags blown off); a
    /// touch while a diver stands ready sends him.
    pub fn tap(&mut self, t: f64, sea: &Sea) {
        self.touched = t;
        if !self.playing {
            // the first touch takes the show over: the old flags blown off, and the first diver of the
            // reader's show walks out on the low ledge (one already in the air finishes his dive first)
            self.playing = true;
            self.plan = None;
            self.new_show(t);
            if matches!(
                self.phase,
                Phase::Walk { .. } | Phase::Ready { .. } | Phase::Rest { .. }
            ) {
                self.next_diver(t, 0);
            } else {
                self.diver = DIVES;
            }
            return;
        }
        match self.phase {
            Phase::Ready { .. } => self.push(t, sea),
            Phase::Rest { .. } => {
                // a new show at once: the first diver walks out to watch for his wave
                self.new_show(t);
                self.next_diver(t, 0);
            }
            // (a touch while one is walking out sends him the moment he is at the edge: no: it waits)
            _ => {}
        }
    }

    fn push(&mut self, t: f64, sea: &Sea) {
        let fall = self.fall(sea);
        let grade = Grade::of(sea.depth(t + fall));
        self.phase = Phase::Air {
            from: t,
            until: t + fall,
            grade,
        };
        self.events.push(Event::Push {
            h: self.ledge(),
            fall,
        });
    }

    /// The show's clock: the divers come out, the toy plays itself when no one does.
    pub fn run(&mut self, t: f64, sea: &Sea) {
        let idle = matches!(self.phase, Phase::Ready { .. } | Phase::Rest { .. });
        if self.playing && t - self.touched > 16.0 && idle {
            // left alone: it plays itself again, from a new show
            self.playing = false;
            self.new_show(t);
            self.next_diver(t, 0);
        }
        match self.phase {
            Phase::Walk { since } if t - since > WALK => self.phase = Phase::Ready { since: t },
            Phase::Ready { since } if !self.playing => self.play_itself(t, since, sea),
            Phase::Air { until, grade, .. } if t >= until => {
                self.streak = if grade == Grade::White {
                    self.streak + 1
                } else {
                    0
                };
                if self.diver < DIVES {
                    self.flags[self.diver] = Some(grade);
                }
                self.phase = Phase::Under { since: t, grade };
                self.events.push(Event::Entry {
                    grade,
                    streak: self.streak,
                });
            }
            Phase::Under { since, grade } if t - since > UNDER => {
                self.phase = Phase::Up { since: t, grade };
                self.events.push(Event::Surface { grade });
            }
            Phase::Up { since, .. } if t - since > UP => self.after_dive(t),
            Phase::Rest { since } if !self.playing && t - since > 2.5 => {
                self.new_show(t);
                self.next_diver(t, 0);
            }
            _ => {}
        }
    }

    fn after_dive(&mut self, t: f64) {
        let next = self.diver + 1;
        if next < DIVES {
            self.next_diver(t, next);
            return;
        }
        if next == DIVES && self.playing {
            let p = Show::points(&self.flags);
            if p > self.best_points {
                self.best_points = p;
                self.best = self.flags;
                self.events.push(Event::Best);
            }
        }
        if next > DIVES {
            // the toy's own dive finished under a reader's touch: the reader's show begins
            self.next_diver(t, 0);
            return;
        }
        self.phase = Phase::Rest { since: t };
        self.diver = DIVES - 1;
    }

    fn next_diver(&mut self, t: f64, i: usize) {
        self.diver = i;
        self.phase = Phase::Walk { since: t };
        self.plan = None;
    }

    /// The toy's own diver: picks the deepest moment he can see coming, misjudging it now and then.
    fn play_itself(&mut self, t: f64, since: f64, sea: &Sea) {
        if self.plan.is_none() && t - since > 0.6 {
            let fall = self.fall(sea);
            let r = self.choice.unit();
            self.plan = Some(match sea.best_after(t, fall) {
                // most go well; some early, some late
                Some((go, _)) if r < 0.62 => go,
                Some((go, _)) if r < 0.82 => go - 1.1,
                Some((go, _)) => go + 1.0,
                None => t + 2.0,
            });
        }
        if let Some(go) = self.plan {
            if t >= go.max(since + 0.6) {
                self.plan = None;
                self.push(t, sea);
            }
        }
    }

    /// The saved best: the best show's five flags.
    pub fn save(&self) -> String {
        self.best
            .iter()
            .map(|g| g.map_or('-', |g| char::from(b'0' + g.code())))
            .collect()
    }

    pub fn restore(&mut self, s: &str) {
        let b: Vec<Option<Grade>> = s
            .trim()
            .chars()
            .take(DIVES)
            .map(|c| match c {
                '0'..='2' => Some(Grade::from_code(c as u8 - b'0')),
                _ => None,
            })
            .collect();
        if b.len() == DIVES {
            for (i, g) in b.into_iter().enumerate() {
                self.best[i] = g;
            }
            self.best_points = Show::points(&self.best);
        }
    }
}

impl Default for Show {
    fn default() -> Show {
        Show::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fall_from_the_platform_takes_near_three_seconds() {
        let f = fall_time(35.0);
        assert!((2.7..3.0).contains(&f), "{f}");
        let end = arc(35.0, f, f);
        assert!(end[1].abs() < 1e-6 && (end[0] - LAND).abs() < 1e-6);
    }

    #[test]
    fn a_save_comes_back() {
        let mut s = Show::new();
        s.best = [
            Some(Grade::White),
            None,
            Some(Grade::Clean),
            Some(Grade::Shallow),
            None,
        ];
        let saved = s.save();
        let mut r = Show::new();
        r.restore(&saved);
        assert_eq!(r.best, s.best);
        assert_eq!(r.best_points, 3);
        r.restore("garbage that is long");
        r.restore("");
    }

    /// The sea and the show run in frames as the toy runs them, through the times `ts` (each a run of
    /// frames, from, to); the events with their times less the clock's jumps, so runs can be compared.
    fn play(ts: &[(f64, f64)]) -> Vec<(f64, Event)> {
        let (mut sea, mut show) = (Sea::new(1), Show::new());
        sea.run(0.0);
        let (mut last, mut moved, mut out) = (0.0, 0.0, Vec::new());
        for &(t0, t1) in ts {
            let mut t = t0;
            while t < t1 {
                if let Some(gap) = jump(last, t) {
                    sea.rebase(gap);
                    show.rebase(gap);
                    moved += gap;
                }
                last = t;
                sea.run(t);
                show.run(t, &sea);
                out.extend(show.events.drain(..).map(|e| (t - moved, e)));
                t += 1.0 / 60.0;
            }
        }
        out
    }

    fn same(a: &[(f64, Event)], b: &[(f64, Event)]) {
        assert!(a.len() > 4, "{} events", a.len());
        assert_eq!(a.len(), b.len(), "{a:?}\n{b:?}");
        for (x, y) in a.iter().zip(b) {
            assert!((x.0 - y.0).abs() < 0.05, "{x:?} {y:?}");
            match (x.1, y.1) {
                (Event::Entry { grade: g, .. }, Event::Entry { grade: h, .. }) => assert_eq!(g, h),
                (e, f) => assert_eq!(std::mem::discriminant(&e), std::mem::discriminant(&f)),
            }
        }
    }

    #[test]
    fn opening_late_on_the_hosts_clock_opens_as_from_nought() {
        // Terra's clock has run five minutes before the toy's first frame: the same show, as calm
        same(&play(&[(0.0, 40.0)]), &play(&[(300.0, 340.0)]));
        // and the opening's first dive meets the first set's wave
        let first = play(&[(300.0, 320.0)])
            .into_iter()
            .find_map(|(_, e)| match e {
                Event::Entry { grade, .. } => Some(grade),
                _ => None,
            });
        assert_ne!(first, Some(Grade::Shallow));
    }

    #[test]
    fn back_from_the_background_takes_up_where_it_was() {
        // the phone slept a minute mid-show, some of it with a diver in the air
        for at in [11.0, 17.3, 23.6] {
            same(
                &play(&[(0.0, 50.0)]),
                &play(&[(0.0, at), (at + 60.0, 50.0 + 60.0)]),
            );
        }
    }
}
