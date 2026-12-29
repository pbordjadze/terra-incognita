//! The days between a link's sending and its opening, shown as they pass: the print comes up on the cairn
//! as the friend left it, then the days run on to today in a few seconds, the snow coming and going with
//! them, each storm's gust and each frost worked on the stones as it comes.

use crate::heap::Heap;
use crate::weather::{self, Event, Lying};

/// How long the print takes to come up (s), and the longest the days take to pass.
pub const DEVELOP: f64 = 2.2;
const LONGEST: f64 = 7.0;
/// The most gales and frosts the days work on the cairn.
const MOST_EVENTS: usize = 24;

pub struct Passage {
    /// the sending and today, in days since 1950
    pub from: f64,
    pub to: f64,
    events: Vec<Event>,
    next: usize,
    /// seconds since the link opened
    pub clock: f64,
    dur: f64,
    /// a gale working on the stones now: its speed and the seconds it has left
    pub gale: Option<(f64, f64)>,
    /// what lies, for the day shown (cached by day)
    lying: (i64, Lying),
}

impl Passage {
    pub fn new(from: f64, to: f64) -> Passage {
        let to = to.max(from);
        let days = to - from;
        let start = from.floor() as i64;
        Passage {
            from,
            to,
            events: weather::events(start, to.floor() as i64, MOST_EVENTS),
            next: 0,
            clock: 0.0,
            // a day a third of a second, a long time faster, never more than LONGEST
            dur: (days * 0.33).clamp(if days > 0.5 { 1.5 } else { 0.0 }, LONGEST),
            gale: None,
            lying: (start, weather::lying(start)),
        }
    }

    /// The day the print shows now.
    pub fn shown(&self) -> f64 {
        let k = ((self.clock - DEVELOP) / self.dur.max(1e-6)).clamp(0.0, 1.0);
        let e = k * k * (3.0 - 2.0 * k);
        self.from + (self.to - self.from) * e
    }

    /// Whether the days have all passed.
    pub fn done(&self) -> bool {
        self.clock > DEVELOP + self.dur + 0.5 && self.gale.is_none()
    }

    /// What lies on the day shown.
    pub fn lying(&mut self) -> Lying {
        let d = self.shown().floor() as i64;
        if d != self.lying.0 {
            self.lying = (d, weather::lying(d));
        }
        self.lying.1
    }

    /// Time moves on by `dt`; the days' events reached are worked on the cairn.
    pub fn run(&mut self, dt: f64, cairn: &mut Heap) {
        self.clock += dt;
        if let Some((s, left)) = self.gale {
            self.gale = (left > dt).then_some((s, left - dt));
        }
        let now = self.shown();
        while let Some(&e) = self.events.get(self.next) {
            let day = match e {
                Event::Gale { day, .. } | Event::Frost { day, .. } => day as f64,
            };
            if day > now {
                break;
            }
            self.next += 1;
            match e {
                Event::Gale { gust, .. } => self.gale = Some((gust, 0.8)),
                Event::Frost { pick, .. } => cairn.frost(pick),
            }
        }
    }
}
