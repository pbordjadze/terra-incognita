//! The players: up to four round the phone, each at an edge with an instrument (`cycle::Part`). A finger
//! down in a seat plays that instrument's next stroke, whatever the finger hits: the cycle chooses the note,
//! so nothing can be out of tune or in the wrong place, and only the timing is the player's. A stroke within
//! the window rings full; a touch with no stroke near is a dead stroke, the beater landing on a body still
//! held. A seat whose player has gone quiet for a gongan goes back to the toy, which plays it as before.
//!
//! The match (`toy_kit::rounds`, the table together): each passage of the piece is a round, held if the
//! seats being played kept to the beat (strokes on time against strokes missed and touches with none).
//! Three passages held is the whole performance, to the last gong.

use crate::cycle::{Cycle, Drum, Inst, Part, Stroke, PARTS};
use crate::scene::Piece;
use toy_kit::rounds::{Match, Outcome, Rules};

/// Each passage's window either side of a stroke (seconds): generous first, tightening.
pub const WINDOWS: [f64; 3] = [0.17, 0.13, 0.1];
/// Out of a match: the free window.
pub const FREE: f64 = 0.18;
/// Of a passage's strokes, how many must be on time (strokes missed and touches with no stroke against).
pub const KEEP: f64 = 0.55;

/// One seat's player this passage.
#[derive(Clone, Debug, Default)]
pub struct Player {
    pub joined: bool,
    /// the beat of their last touch
    last: f64,
    /// strokes passed while they played, struck on time, touches with no stroke
    pub expected: u32,
    pub hits: u32,
    pub extras: u32,
    judged: f64,
    /// strokes already struck (beat positions), so none is struck twice
    taken: [f64; 12],
    next: usize,
}

impl Player {
    fn took(&self, pos: f64) -> bool {
        self.taken.iter().any(|&p| (p - pos).abs() < 1e-6)
    }
    fn take(&mut self, pos: f64) {
        self.taken[self.next] = pos;
        self.next = (self.next + 1) % self.taken.len();
    }
    fn reset(&mut self) {
        self.expected = 0;
        self.hits = 0;
        self.extras = 0;
    }
}

/// The pictures' pieces of each instrument.
#[derive(Clone, Debug, Default)]
pub struct Pieces {
    pub keys: [Piece; 7],
    pub mallet: (usize, f32),
    pub gong: Piece,
    pub kempul: [Piece; 2],
    pub kenong: [Piece; 5],
    pub kethuk: Piece,
    pub heads: [Piece; 2],
    /// the saron player's other hand damps each key as the next is struck
    pub damp: bool,
    /// the gongs beat (ombak)
    pub ombak: bool,
}

fn slot(n: u8) -> usize {
    match n {
        1 => 0,
        2 => 1,
        3 => 2,
        5 => 3,
        _ => 4,
    }
}

impl Pieces {
    /// The piece (or pieces) an instrument's stroke shows on; on the saron, the damping hand stops the
    /// key struck before.
    pub fn of(&mut self, inst: Inst, f: impl FnMut(&mut Piece)) {
        self.on(inst, true, f);
    }

    /// The piece a stroke to come is cued on (the saron's mallet moves over it; nothing is damped).
    pub fn cue(&mut self, inst: Inst, f: impl FnMut(&mut Piece)) {
        self.on(inst, false, f);
    }

    fn on(&mut self, inst: Inst, struck: bool, mut f: impl FnMut(&mut Piece)) {
        match inst {
            Inst::Saron(n, _) => {
                let k = slot(n) + 1;
                self.mallet.0 = k;
                if self.damp && struck {
                    for (j, key) in self.keys.iter_mut().enumerate() {
                        if j != k {
                            key.since = key.since.max(9.0);
                        }
                    }
                }
                f(&mut self.keys[k]);
            }
            Inst::Kethuk => f(&mut self.kethuk),
            Inst::Kenong(n) => f(&mut self.kenong[slot(n)]),
            Inst::Kempul(n) => f(&mut self.kempul[(n % 2) as usize]),
            Inst::Gong => f(&mut self.gong),
            Inst::Kendhang(Drum::Dhah) => {
                f(&mut self.heads[0]);
                f(&mut self.heads[1]);
            }
            Inst::Kendhang(Drum::Dhung) => f(&mut self.heads[0]),
            Inst::Kendhang(_) => f(&mut self.heads[1]),
            _ => {}
        }
    }

    pub fn age(&mut self, dt: f32) {
        let all = self
            .keys
            .iter_mut()
            .chain(std::iter::once(&mut self.gong))
            .chain(self.kempul.iter_mut())
            .chain(self.kenong.iter_mut())
            .chain(std::iter::once(&mut self.kethuk))
            .chain(self.heads.iter_mut());
        for p in all {
            p.since = (p.since + dt).min(99.0);
            p.lit = 0.0;
        }
    }
}

/// What a touch did.
pub struct Touched {
    /// the stroke it played, or None for a dead stroke on `dead`'s piece
    pub stroke: Option<Stroke>,
    pub dead: Inst,
    pub vel: f32,
}

/// The table: the four players and the match.
pub struct Table {
    pub players: [Player; 4],
    pub m: Match,
    scratch: Vec<Stroke>,
}

impl Table {
    pub fn new() -> Table {
        Table {
            players: Default::default(),
            m: Match::new(Rules {
                countdown: 0.0,
                point_pause: 0.0,
                won_pause: 1.2,
                ..Rules::together(4, 3)
            }),
            scratch: Vec::with_capacity(64),
        }
    }

    /// The window now (seconds either side).
    pub fn window(&self, cycle: &Cycle) -> f64 {
        if self.m.playing() {
            WINDOWS[cycle.section.min(2)]
        } else {
            FREE
        }
    }

    /// A finger down in seat `part` at beat position `pos`.
    pub fn touch(&mut self, cycle: &Cycle, part: Part, pos: f64) -> Touched {
        let w = self.window(cycle) / cycle.dur.max(0.2);
        let p = &mut self.players[part.index()];
        p.joined = true;
        p.last = pos;
        self.scratch.clear();
        cycle.part_between(part, pos - w, pos + w, &mut self.scratch);
        let best = self
            .scratch
            .iter()
            .filter(|s| !p.took(s.pos))
            .min_by(|a, b| (a.pos - pos).abs().total_cmp(&(b.pos - pos).abs()))
            .copied();
        if let Some(s) = best {
            p.take(s.pos);
            p.hits += 1;
            let off = ((s.pos - pos).abs() / w) as f32;
            return Touched {
                stroke: Some(s),
                dead: s.inst,
                vel: 1.0 - 0.35 * off,
            };
        }
        p.extras += 1;
        // a dead stroke: on the piece of the stroke nearest (else the instrument's first)
        self.scratch.clear();
        cycle.part_between(part, pos - 1.5, pos + 1.5, &mut self.scratch);
        let dead = self
            .scratch
            .iter()
            .min_by(|a, b| (a.pos - pos).abs().total_cmp(&(b.pos - pos).abs()))
            .map(|s| s.inst)
            .unwrap_or(match part {
                Part::Saron => Inst::Saron(3, 0),
                Part::Gong => Inst::Kempul(5),
                Part::Kenong => Inst::Kethuk,
                Part::Kendhang => Inst::Kendhang(Drum::Ket),
            });
        let dead = match dead {
            // the drummer's miss is the small head damped
            Inst::Kendhang(_) => Inst::Kendhang(Drum::Ket),
            // the gong ageng isn't struck dead: the kempul beside it is
            Inst::Gong => Inst::Kempul(6),
            x => x,
        };
        Touched {
            stroke: None,
            dead,
            vel: 0.6,
        }
    }

    /// Whether a seat is the toy's to play.
    pub fn toys(&self, part: Part) -> bool {
        !self.players[part.index()].joined
    }

    /// Each frame: the strokes passed are judged, quiet players go back to the toy.
    pub fn judge(&mut self, cycle: &Cycle) {
        let w = self.window(cycle) / cycle.dur.max(0.2);
        let upto = cycle.beat - w;
        for part in PARTS {
            let p = &mut self.players[part.index()];
            if !p.joined {
                p.judged = upto;
                continue;
            }
            if upto > p.judged {
                self.scratch.clear();
                cycle.part_between(part, p.judged, upto, &mut self.scratch);
                p.expected += self.scratch.len() as u32;
                p.judged = upto;
            }
            if cycle.beat - p.last > 16.0 || cycle.beat < p.last - 64.0 {
                p.joined = false;
            }
        }
    }

    /// The passage that just ended: held or not, and every player's count begins again.
    pub fn passage(&mut self) -> bool {
        let (mut on, mut against, mut any) = (0.0, 0.0, false);
        for p in &self.players {
            if p.expected > 0 || p.hits > 0 {
                any = true;
                let hits = p.hits.min(p.expected.max(p.hits)) as f64;
                on += hits;
                against += (p.expected as f64 - hits).max(0.0) + p.extras as f64;
            }
        }
        for p in &mut self.players {
            p.reset();
        }
        any && on > 0.0 && on / (on + against) >= KEEP
    }

    /// Strokes on time this passage, over everything judged (for the picture).
    pub fn going(&self) -> f32 {
        let (mut on, mut all) = (0u32, 0u32);
        for p in self.players.iter().filter(|p| p.joined) {
            on += p.hits;
            all += p.expected.max(p.hits) + p.extras;
        }
        if all == 0 {
            0.0
        } else {
            on as f32 / all as f32
        }
    }

    /// The match is told a passage ended.
    pub fn point(&mut self, held: bool) {
        self.m.point(Outcome::Table { held });
    }
}

impl Default for Table {
    fn default() -> Table {
        Table::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(c: &mut Cycle, out: &mut Vec<Stroke>, secs: f64) {
        for _ in 0..(secs * 60.0) as usize {
            c.run(1.0 / 60.0, 0.1, out);
        }
    }

    #[test]
    fn on_time_holds_mashing_does_not() {
        for mash in [false, true] {
            let mut c = Cycle::new();
            let mut t = Table::new();
            let mut out = Vec::new();
            run(&mut c, &mut out, 1.0);
            let mut strokes = Vec::new();
            c.part_between(Part::Kenong, c.beat, c.beat + 15.0, &mut strokes);
            let start = c.beat;
            while c.beat < start + 14.0 {
                let before = c.beat;
                c.run(1.0 / 60.0, 0.1, &mut out);
                if mash {
                    if ((c.beat * 8.0 * c.dur) as i64) != ((before * 8.0 * c.dur) as i64) {
                        t.touch(&c, Part::Kenong, c.beat);
                    }
                } else {
                    for s in &strokes {
                        if s.pos > before && s.pos <= c.beat {
                            t.touch(&c, Part::Kenong, c.beat);
                        }
                    }
                }
                t.judge(&c);
            }
            let held = t.passage();
            assert_eq!(held, !mash, "mash {mash}");
        }
    }
}
