//! A finger on the table: picking a cap up, carrying it, putting it down (or tapping it, then where it
//! goes), taking a side over by touching its caps, the soda bottles. Points are the screen's.

use crate::game::board::Side;
use crate::layout::Layout;
use crate::table::{Heard, Hold, Table, Who};
use toy_kit::{Phase, PointerEvent};

/// How far (squares) a finger moves before a touch is a carry rather than a tap.
const SLOP: f64 = 0.22;
/// How far (squares) from a square's middle a cap put down still lands there.
const REACH: f64 = 0.75;

impl Table {
    pub fn pointer(&mut self, lay: &Layout, e: &PointerEvent) {
        let p = [e.x, e.y];
        if !(p[0].is_finite() && p[1].is_finite()) {
            return;
        }
        match e.phase {
            Phase::Down => self.down(lay, e.id, p, e.t),
            Phase::Move => {
                if let Some(h) = self.hold.as_mut().filter(|h| h.id == e.id && !h.waiting) {
                    h.at = p;
                    let d = ((p[0] - h.down[0]).hypot(p[1] - h.down[1])) / lay.sq;
                    if d > SLOP {
                        h.moved = true;
                    }
                }
            }
            Phase::Up | Phase::Cancel => self.up(lay, e.id, p, e.t, e.phase == Phase::Cancel),
        }
    }

    fn bottles_at(&self, lay: &Layout, p: [f64; 2]) -> bool {
        let b = lay.board(p);
        [Side::White, Side::Black].iter().any(|&s| {
            self.who[s.index()] == Who::Toy && {
                let c = lay.bottles(s);
                (b[0] - c[0]).abs() < 1.05 && (b[1] - c[1]).abs() < 1.0
            }
        })
    }

    fn down(&mut self, lay: &Layout, id: u64, p: [f64; 2], t: f64) {
        if self.hold.as_ref().is_some_and(|h| !h.waiting) {
            // one cap at a time: a second finger does nothing while one is carried
            return;
        }
        // after a game: a touch starts the next (once the result has stood a moment)
        if self.game.end.is_some() && self.anyone() {
            // (the match's new round comes through its events on the next update)
            self.matched.touch(t);
            return;
        }
        if self.bottles_at(lay, p) {
            self.bottles();
            return;
        }
        let Some(s) = lay.square_at(p) else {
            return;
        };
        let pos = if let Some(sh) = &self.showing {
            sh.before
        } else {
            self.game.pos
        };
        // a waiting cap: a tap on a square it may go to moves it there
        if let Some(h) = self.hold.as_ref().filter(|h| h.waiting) {
            let here = *h.chosen.last().unwrap_or(&0) as usize;
            if s != here && pos.side_at(s).is_none() {
                let mut h = h.clone();
                h.at = p;
                self.hold = Some(h);
                self.put(s, t);
                return;
            }
            if s == here {
                // picked up again from where it waits
                let mut h = h.clone();
                h.id = id;
                h.down = p;
                h.at = p;
                h.moved = false;
                h.waiting = false;
                self.hold = Some(h);
                self.heard.push(Heard::Lift);
                return;
            }
            if h.chosen.len() == 1 {
                self.hold = None;
            } else {
                return;
            }
        }
        let Some(side) = pos.side_at(s) else {
            return;
        };
        self.take(side, t);
        if self.may_move(side) && self.game.legal().iter().any(|m| m.from() == s) {
            self.hold = Some(Hold {
                id,
                chosen: vec![s as u8],
                at: p,
                down: p,
                moved: false,
                waiting: false,
            });
            self.heard.push(Heard::Lift);
        }
    }

    fn up(&mut self, lay: &Layout, id: u64, p: [f64; 2], t: f64, cancel: bool) {
        let Some(h) = self.hold.as_mut().filter(|h| h.id == id && !h.waiting) else {
            return;
        };
        h.at = p;
        if cancel {
            if h.chosen.len() > 1 {
                h.waiting = true;
            } else {
                self.hold = None;
            }
            return;
        }
        if !h.moved {
            // a tap: the cap stays chosen, waiting for a tap on where it goes
            h.waiting = true;
            return;
        }
        let chosen = h.chosen.clone();
        let stops: Vec<usize> = self
            .going_on(&chosen)
            .flat_map(|m| m.stops()[chosen.len()..].iter().map(|&x| x as usize))
            .collect();
        let here = *chosen.last().unwrap_or(&0) as usize;
        let target = lay
            .nearest(p, stops.into_iter(), REACH)
            .or_else(|| lay.square_at(p))
            .unwrap_or(here);
        self.put(target, t);
    }
}
