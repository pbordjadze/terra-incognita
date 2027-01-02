//! The hands at the table: a finger lifting a card and setting it down (or a touch to pick it up and a
//! second on its square), a pawn's choice of piece, the candles, and the cards pushed on a step at each
//! drawing, as a hand moved cut-outs under the camera between exposures.

use crate::game::board::*;
use crate::opera;
use crate::table::*;

/// How far (squares) a finger must move before a touch is a drag.
const DRAG: f64 = 0.25;
/// How far above the finger (squares, toward its player's far side) a dragged card rides, so it and the
/// square under the finger both show.
const ABOVE: f64 = 0.35;

/// A small hash for the hand's unsteadiness.
fn wobble(a: u64, b: u64) -> f64 {
    let mut h = a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 29;
    (h % 10_000) as f64 / 5_000.0 - 1.0
}

pub fn square_under(p: [f64; 2]) -> Option<u8> {
    if !(p[0].is_finite() && p[1].is_finite())
        || p[0] < 0.0
        || p[1] < 0.0
        || p[0] >= 8.0
        || p[1] >= 8.0
    {
        return None;
    }
    Some(square(p[0] as u8, p[1] as u8))
}

impl Table {
    /// A finger came down at `p` (squares) from the seat of side `seat` (WHITE or BLACK).
    pub fn down(&mut self, id: u64, p: [f64; 2], seat: u8, t: f64) {
        self.t = t;
        self.touched(t);
        if self.alone {
            let mut who = [Who::Toy; 2];
            who[(seat >> 3) as usize] = Who::Person;
            self.alone = false;
            self.opera = None;
            self.new_game(who);
        } else if let Some(end) = self.ended {
            if t - end < END_PAUSE {
                return;
            }
            self.new_game(self.who);
            return;
        }
        if self.choice.is_some() {
            return self.choose(p);
        }
        let sq = square_under(p);
        if let Some(l) = self.lift.clone() {
            if l.finger.is_none() {
                if let Some(to) = sq.filter(|&to| l.moves.iter().any(|m| m.to == to)) {
                    self.lift = None;
                    return self.move_to(l, to);
                }
                let own = sq
                    .and_then(|s| self.card_at(s))
                    .is_some_and(|c| colour(self.cards[c].piece) == self.game.side());
                if !own {
                    self.lift = None;
                    self.events.push(Ev::Refused);
                    return;
                }
            } else {
                // a second finger while one carries a card: nothing
                return;
            }
        }
        let Some((s, ci)) = sq.and_then(|s| self.card_at(s).map(|c| (s, c))) else {
            return;
        };
        let piece = self.cards[ci].piece;
        let side = self.game.side();
        if colour(piece) != side || self.game.outcome().is_some() {
            self.cards[ci].tilt += 0.12 * wobble(id, t.to_bits());
            self.events.push(Ev::NotYours);
            return;
        }
        let si = (side >> 3) as usize;
        if self.who[si] == Who::Toy {
            // a person takes the side over
            self.who[si] = Who::Person;
            self.engine.stop();
        }
        let moves = self
            .game
            .legal()
            .into_iter()
            .filter(|m| m.from == s)
            .collect();
        self.lift = Some(Lift {
            card: ci,
            finger: Some(id),
            from: s,
            moves,
            dragged: false,
            down_at: p,
        });
        self.events.push(Ev::Lift { piece });
    }

    pub fn touched(&mut self, t: f64) {
        self.last_touch = t;
    }

    pub fn moved(&mut self, id: u64, p: [f64; 2]) {
        let Some(l) = self.lift.as_mut().filter(|l| l.finger == Some(id)) else {
            return;
        };
        if !(p[0].is_finite() && p[1].is_finite()) {
            return;
        }
        if !l.dragged && (p[0] - l.down_at[0]).hypot(p[1] - l.down_at[1]) > DRAG {
            l.dragged = true;
        }
        if l.dragged {
            let ci = l.card;
            let up = if colour(self.cards[ci].piece) == WHITE {
                ABOVE
            } else {
                -ABOVE
            };
            self.cards[ci].pos = [p[0].clamp(-1.5, 9.5), (p[1] + up).clamp(-3.0, 11.0)];
        }
    }

    /// The finger lifted (`cancel`: it was taken away, not set down).
    pub fn up(&mut self, id: u64, p: [f64; 2], cancel: bool) {
        let Some(l) = self.lift.clone().filter(|l| l.finger == Some(id)) else {
            return;
        };
        if !l.dragged && !cancel {
            // a touch: the card stays up, its squares showing, for a second touch
            if let Some(x) = self.lift.as_mut() {
                x.finger = None;
            }
            return;
        }
        self.lift = None;
        // the square under the finger (the card rides above it, so the finger never hides its square)
        let at = p;
        match square_under(at).filter(|&to| !cancel && l.moves.iter().any(|m| m.to == to)) {
            Some(to) => self.move_to(l, to),
            None => self.events.push(Ev::Refused),
        }
    }

    /// The lifted card goes to `to`: the move, or a pawn's choice first.
    fn move_to(&mut self, l: Lift, to: u8) {
        let ms: Vec<Move> = l.moves.iter().copied().filter(|m| m.to == to).collect();
        if ms.iter().any(|m| m.promo != 0) {
            self.choice = Some(Choice {
                card: l.card,
                from: l.from,
                to,
                capture: ms[0].is_capture(),
            });
            self.events.push(Ev::Set {
                piece: self.cards[l.card].piece,
                x: (file(to) as f32 + 0.5) / 8.0,
            });
            return;
        }
        if let Some(&m) = ms.first() {
            self.apply(m);
        }
    }

    /// A touch while a pawn waits for its piece: one of the four, or anything else to take the pawn back.
    fn choose(&mut self, p: [f64; 2]) {
        let Some(c) = self.choice.take() else {
            return;
        };
        let pick = (0..4).find(|&i| {
            let q = choice_at(c.to, i);
            (p[0] - q[0]).abs() < 0.5 && (p[1] - q[1]).abs() < 0.5
        });
        match pick.and_then(|i| self.game.find(c.from, c.to, CHOICES[i])) {
            Some(m) => {
                self.apply(m);
            }
            None => self.events.push(Ev::Refused),
        }
    }

    /// A light touched: a person's oil lamp becomes the toy's candle, the shortest; the toy's candle is
    /// lit a length taller (it thinks longer), and after the tallest the lamp comes back (a person plays).
    pub fn candle(&mut self, side: u8, t: f64) {
        use crate::engine::Strength;
        self.touched(t);
        let si = (side >> 3) as usize;
        if self.alone {
            // alone, both sides are the toy's: the other side is the toucher's, against this candle
            self.alone = false;
            self.opera = None;
            let mut who = [Who::Person; 2];
            who[si] = Who::Toy;
            self.strength[si] = Strength::Beginner;
            self.new_game(who);
        } else if self.who[si] == Who::Person {
            self.who[si] = Who::Toy;
            self.strength[si] = Strength::Beginner;
            if self
                .lift
                .as_ref()
                .is_some_and(|l| colour(self.cards[l.card].piece) == side)
            {
                self.lift = None;
            }
            if self
                .choice
                .as_ref()
                .is_some_and(|c| colour(self.cards[c.card].piece) == side)
            {
                self.choice = None;
            }
        } else if self.strength[si] == Strength::Strong {
            self.who[si] = Who::Person;
            self.engine.stop();
            self.pending = None;
        } else {
            self.strength[si] = Strength::from_index(self.strength[si].index() + 1);
            self.engine.stop();
            self.pending = None;
        }
        self.events.push(Ev::Candle {
            side,
            strength: if self.who[si] == Who::Toy {
                self.strength[si].index() + 1
            } else {
                0
            },
        });
    }

    /// Back to playing the Opera Game alone.
    pub fn play_alone(&mut self) {
        self.alone = true;
        self.opera = Some(0);
        self.new_game([Who::Toy, Who::Toy]);
    }

    /// The Opera Game's next move, while the table is following it and it is legal under the rules on.
    pub fn opera_move(&mut self) -> Option<Move> {
        let ply = self.opera?;
        self.game.from_line(opera::line(ply)?)
    }

    /// Where card `i` is going: its place, or the square a pawn waiting for its piece stands on.
    pub fn goal(&self, i: usize) -> [f64; 2] {
        if let Some(c) = &self.choice {
            if c.card == i {
                return square_middle(c.to);
            }
        }
        self.cards[i].target(self.prize_row)
    }

    /// A drawing: every card not in a hand pushed a step nearer its place, set down a little askew.
    pub fn step_cards(&mut self, n: u64) {
        let held = self.lift.as_ref().filter(|l| l.dragged).map(|l| l.card);
        for i in 0..self.cards.len() {
            if Some(i) == held {
                continue;
            }
            let g = self.goal(i);
            let c = &mut self.cards[i];
            let d = [g[0] - c.pos[0], g[1] - c.pos[1]];
            let dist = d[0].hypot(d[1]);
            if !dist.is_finite() {
                c.pos = g;
                continue;
            }
            if dist < 0.02 {
                c.pos = g;
                // settling: the hand's last touch
                c.tilt *= 0.5;
                continue;
            }
            let step = (dist * 0.42).clamp(0.08, 0.55).min(dist);
            c.pos[0] += d[0] / dist * step;
            c.pos[1] += d[1] / dist * step;
            c.tilt = 0.05 * wobble(n, i as u64);
        }
    }

    /// Whether any card is still on its way.
    pub fn moving(&self) -> bool {
        (0..self.cards.len()).any(|i| {
            let g = self.goal(i);
            let c = &self.cards[i];
            (c.pos[0] - g[0]).hypot(c.pos[1] - g[1]) > 0.02
        })
    }
}
