//! The count, the Japanese way: the dead stones into the lids, each side's prisoners filled into the
//! other side's territory, then what is left of each territory (and any prisoners left over) taken up
//! as counters into its tally by its player's edge, White's after his komi, the two rows growing
//! together, so the longer row is the winner's. No drawing here: `scene.rs` draws it.

use crate::game::board::{BLACK, WHITE};
use crate::game::score::{count, Count, Owner};
use crate::table::{seat, Event, Flight, Stage, Table};
/// One counter of the tally: whose, its place in the row, and where it is taken up from.
#[derive(Clone, Copy, Debug)]
pub struct Counter {
    pub seat: usize,
    pub slot: usize,
    pub from: Source,
}

/// Where a tally's counter comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    /// A point of territory left after the filling.
    Point(u16),
    /// A prisoner left over in the lid (the territory it would fill was full).
    Lid(u32),
}

/// Seconds between one prisoner filled in and the next, and one counter taken up and the next.
pub const FILL_DT: f64 = 0.07;
pub const TALLY_DT: f64 = 0.09;
/// A counter's flight to the tally (seconds).
pub const TALLY_FLY: f64 = 0.35;
/// The pause between the filling and the tally.
const TALLY_PAUSE: f64 = 0.5;

impl Table {
    pub(crate) fn begin_count(&mut self, dead: Vec<bool>, komi: bool) {
        let b = &self.game.board;
        let c = count(b, &dead, if komi { crate::game::KOMI } else { 0.0 });
        // the dead stones fly to the lids at once
        let mut lid_n = b.prisoners;
        let mut flights = Vec::new();
        for p in b.points() {
            let v = b.get(p);
            if (v == BLACK || v == WHITE) && dead[p as usize] {
                let taker = if v == BLACK { 1 } else { 0 };
                flights.push((self.screen(p), taker, v == WHITE, lid_n[taker]));
                lid_n[taker] += 1;
            }
        }
        // then the prisoners into the other side's territory, one by one (Black's lid holds White's
        // stones, which fill White's territory)
        let fills = fill_order(b, &c);
        let (tally, tally_n) = tally_order(b, &c, &fills, komi);
        for (k, (from, taker, white, n)) in flights.into_iter().enumerate() {
            let to = self.in_lid(taker, n);
            self.fly(Flight {
                from,
                to,
                white,
                t: -(k as f64) * 0.04,
                dur: 0.5,
                lid: Some(taker),
            });
        }
        self.stage = Stage::Count {
            count: c,
            dead,
            fills,
            tally,
            tally_n,
            t: -0.8,
            done: false,
        };
    }

    pub(crate) fn step_count(&mut self) {
        let Stage::Count {
            count,
            fills,
            tally,
            t,
            done,
            ..
        } = &mut self.stage
        else {
            return;
        };
        if *done {
            return;
        }
        let f = fills.len() as f64 * FILL_DT;
        let start = f + TALLY_PAUSE;
        let end = start + tally.len() as f64 * TALLY_DT + TALLY_FLY + 0.5;
        if *t > end {
            *done = true;
            let w = count.winner().map(seat);
            self.events.push(Event::Result(w));
            return;
        }
        let n = self.game.size().max(1) as f32;
        let dt = 1.0 / 60.0;
        // a click for each stone as it is filled, a tick for each counter as it lands (at most one a frame)
        if *t < f {
            let k = (*t / FILL_DT).floor();
            if k >= 0.0 && ((*t - dt) / FILL_DT).floor() < k {
                let (p, white) = fills[(k as usize).min(fills.len() - 1)];
                let x = self.game.board.xy(p).0 as f32 / n;
                self.events.push(Event::Fill {
                    white,
                    pan: x * 2.0 - 1.0,
                });
            }
        } else {
            let k = ((*t - start - TALLY_FLY) / TALLY_DT).floor();
            if k >= 0.0
                && (k as usize) < tally.len()
                && ((*t - dt - start - TALLY_FLY) / TALLY_DT).floor() < k
            {
                let c = tally[k as usize];
                self.events.push(Event::Tally {
                    seat: c.seat,
                    pan: if c.seat == 0 { 0.25 } else { -0.25 },
                });
            }
        }
    }

    /// The stones filled in so far at the count (point, white?), for the picture.
    pub fn filled(&self) -> &[(u16, bool)] {
        match &self.stage {
            Stage::Count { fills, t, .. } => {
                let k = (*t / FILL_DT).floor();
                let n = if k < 0.0 {
                    0
                } else {
                    (k as usize + 1).min(fills.len())
                };
                &fills[..n]
            }
            _ => &[],
        }
    }

    /// The tally as it stands: each counter and how far along its flight (0 not yet taken up, 1 laid).
    pub fn tally(&self) -> impl Iterator<Item = (Counter, f64)> + '_ {
        let (items, t, start) = match &self.stage {
            Stage::Count {
                tally, fills, t, ..
            } => (&tally[..], *t, fills.len() as f64 * FILL_DT + TALLY_PAUSE),
            _ => (&[][..], 0.0, 0.0),
        };
        items.iter().enumerate().map(move |(k, c)| {
            let at = (t - start - k as f64 * TALLY_DT) / TALLY_FLY;
            (*c, at.clamp(0.0, 1.0))
        })
    }

    /// Whether the filling is done and the tally under way (the territory left is marked).
    pub fn tally_begun(&self) -> bool {
        match &self.stage {
            Stage::Count { fills, t, .. } => *t >= fills.len() as f64 * FILL_DT + TALLY_PAUSE * 0.5,
            _ => false,
        }
    }

    /// Each side's tally at the end, counted in counters (White's komi among them).
    pub fn tally_n(&self) -> [usize; 2] {
        match &self.stage {
            Stage::Count { tally_n, .. } => *tally_n,
            _ => [0, crate::layout::KOMI_TALLY],
        }
    }
}

/// The order the prisoners are filled in: each lid's stones into the other side's territory, nearest
/// the middle first, as many as there are stones or points.
fn fill_order(b: &crate::game::Board, c: &Count) -> Vec<(u16, bool)> {
    let mut out = Vec::new();
    // Black's prisoners are White stones: they fill White's territory
    for (taker, owner, white) in [(0usize, Owner::White, true), (1, Owner::Black, false)] {
        let mut pts: Vec<u16> = b
            .points()
            .filter(|&p| c.owner[p as usize] == owner)
            .collect();
        let mid = (b.size() as f64 - 1.0) * 0.5;
        pts.sort_by(|&p, &q| {
            let d = |p: u16| {
                let (x, y) = b.xy(p);
                (x as f64 - mid).hypot(y as f64 - mid)
            };
            d(p).total_cmp(&d(q))
        });
        let n = c.prisoners[taker] as usize;
        out.extend(pts.into_iter().take(n).map(|p| (p, white)));
    }
    // interleave the two sides' fills so both lids empty together
    let (w, k): (Vec<_>, Vec<_>) = out.into_iter().partition(|f| f.1);
    let mut mixed = Vec::with_capacity(w.len() + k.len());
    let (mut a, mut b2) = (w.into_iter(), k.into_iter());
    loop {
        match (a.next(), b2.next()) {
            (None, None) => break,
            (x, y) => {
                mixed.extend(x);
                mixed.extend(y);
            }
        }
    }
    mixed
}

/// The tally's counters: each side's territory left after the filling, then any prisoners left over in
/// its lid, the two sides' taken up in turn so both rows grow together. White's first seven places are
/// his komi's when it is on.
fn tally_order(
    b: &crate::game::Board,
    c: &Count,
    fills: &[(u16, bool)],
    komi: bool,
) -> (Vec<Counter>, [usize; 2]) {
    let mut sides: [Vec<Source>; 2] = [Vec::new(), Vec::new()];
    for (s, owner) in [(0usize, Owner::Black), (1, Owner::White)] {
        let mut pts: Vec<u16> = b
            .points()
            .filter(|&p| c.owner[p as usize] == owner && !fills.iter().any(|f| f.0 == p))
            .collect();
        // taken up row by row from the player's own edge, as a hand sweeps them
        pts.sort_by_key(|&p| {
            let (x, y) = b.xy(p);
            if s == 0 {
                (y, x)
            } else {
                (b.size() - 1 - y, b.size() - 1 - x)
            }
        });
        sides[s].extend(pts.into_iter().map(Source::Point));
        // prisoners this side holds that found no territory to fill
        let filled = fills.iter().filter(|f| f.1 == (s == 0)).count() as u32;
        let left = c.prisoners[s].saturating_sub(filled);
        sides[s].extend((0..left).map(Source::Lid));
    }
    let first = [0, if komi { 7 } else { 0 }];
    let n = [sides[0].len() + first[0], sides[1].len() + first[1]];
    let mut out = Vec::with_capacity(n[0] + n[1]);
    let longest = sides[0].len().max(sides[1].len());
    for k in 0..longest {
        for s in 0..2 {
            if let Some(&from) = sides[s].get(k) {
                out.push(Counter {
                    seat: s,
                    slot: first[s] + k,
                    from,
                });
            }
        }
    }
    (out, n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Census, SLICE};
    use crate::game::{Game, Rules};

    #[test]
    fn the_tallies_differ_by_the_count() {
        let line =
            "E5 C4 G6 C6 F3 D7 E8 F5 E4 E7 F7 E6 F6 G4 G3 E2 G5 F4 H4 F8 D3 C3 G8 D2 F2 D8 C2 \
                    B2 F9 D5 D9 C9 E9 E1 C8 B9 B8 B7 A9 G1 F1 C7 pass C1 A7 D4 pass A6 pass pass";
        let g = Game::from_moves_line(9, Rules::default(), line).expect("a game");
        let mut c = Census::new(&g.board, 3);
        while !c.run(SLICE) {}
        for komi in [true, false] {
            let n = if komi { crate::game::KOMI } else { 0.0 };
            let count = count(&g.board, &c.dead(), n);
            let fills = fill_order(&g.board, &count);
            let (tally, sides) = tally_order(&g.board, &count, &fills, komi);
            assert_eq!(tally.len(), sides[0] + sides[1] - if komi { 7 } else { 0 });
            // White's seven komi places hold six and a half points
            let white = sides[1] as f32 - if komi { 0.5 } else { 0.0 };
            assert_eq!(sides[0] as f32 - white, count.margin(), "komi {komi}");
        }
    }
}
