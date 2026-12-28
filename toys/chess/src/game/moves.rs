//! The moves: every pseudo-legal move of the side to move (Articles 3.1 to 3.8 of FIDE's Laws), and the
//! legal ones among them (3.9.2: none may leave the mover's own king in check), found by playing each and
//! looking at the king.

use super::board::*;

/// Pushes every promotion of a pawn move: queen first, then knight, rook, bishop (3.7.3.3).
fn promotions(out: &mut Vec<Move>, from: u8, to: u8, flag: u8, queen_only: bool) {
    let kinds: &[u8] = if queen_only {
        &[QUEEN]
    } else {
        &[QUEEN, KNIGHT, ROOK, BISHOP]
    };
    for &k in kinds {
        out.push(Move {
            from,
            to,
            promo: k,
            flag,
        });
    }
}

impl Board {
    /// Every pseudo-legal move into `out` (cleared first). `noisy`: only captures and promotions to a
    /// queen, for the engine's quiescence search.
    pub fn pseudo(&self, out: &mut Vec<Move>, noisy: bool) {
        out.clear();
        self.pseudo_into(out, noisy);
    }

    /// Every pseudo-legal move pushed onto the end of `out`.
    pub fn pseudo_into(&self, out: &mut Vec<Move>, noisy: bool) {
        let us = self.side;
        for i in 0..64 {
            let s = from64(i);
            let p = self.sq[s as usize];
            if p == 0 || colour(p) != us {
                continue;
            }
            match kind(p) {
                PAWN => self.pawn_moves(out, s, noisy),
                KNIGHT => self.steps(out, s, &KNIGHT_STEPS, noisy),
                KING => {
                    self.steps(out, s, &KING_STEPS, noisy);
                    if !noisy {
                        self.castles(out);
                    }
                }
                BISHOP => self.slides(out, s, &DIAGONALS, noisy),
                ROOK => self.slides(out, s, &LINES, noisy),
                _ => {
                    self.slides(out, s, &DIAGONALS, noisy);
                    self.slides(out, s, &LINES, noisy);
                }
            }
        }
    }

    fn pawn_moves(&self, out: &mut Vec<Move>, s: u8, noisy: bool) {
        let white = self.side == WHITE;
        let dir: i32 = if white { 16 } else { -16 };
        let last = if white { 7 } else { 0 };
        let first = if white { 1 } else { 6 };
        let one = s as i32 + dir;
        if one & 0x88 == 0 && self.sq[one as usize] == 0 {
            let t = one as u8;
            if rank(t) == last {
                promotions(out, s, t, 0, noisy);
            } else if !noisy {
                out.push(Move {
                    from: s,
                    to: t,
                    promo: 0,
                    flag: 0,
                });
                let two = one + dir;
                if self.rules.double_step && rank(s) == first && self.sq[two as usize] == 0 {
                    out.push(Move {
                        from: s,
                        to: two as u8,
                        promo: 0,
                        flag: DOUBLE,
                    });
                }
            }
        }
        for side in [-1, 1] {
            let c = s as i32 + dir + side;
            if c & 0x88 != 0 {
                continue;
            }
            let t = c as u8;
            let q = self.sq[t as usize];
            if q != 0 && colour(q) != self.side {
                if rank(t) == last {
                    promotions(out, s, t, CAPTURE, noisy);
                } else {
                    out.push(Move {
                        from: s,
                        to: t,
                        promo: 0,
                        flag: CAPTURE,
                    });
                }
            } else if q == 0 && t == self.ep && self.rules.en_passant {
                out.push(Move {
                    from: s,
                    to: t,
                    promo: 0,
                    flag: CAPTURE | EN_PASSANT,
                });
            }
        }
    }

    fn steps(&self, out: &mut Vec<Move>, s: u8, steps: &[i32], noisy: bool) {
        for d in steps {
            let t = s as i32 + d;
            if t & 0x88 != 0 {
                continue;
            }
            let q = self.sq[t as usize];
            if q == 0 {
                if !noisy {
                    out.push(Move {
                        from: s,
                        to: t as u8,
                        promo: 0,
                        flag: 0,
                    });
                }
            } else if colour(q) != self.side {
                out.push(Move {
                    from: s,
                    to: t as u8,
                    promo: 0,
                    flag: CAPTURE,
                });
            }
        }
    }

    fn slides(&self, out: &mut Vec<Move>, s: u8, rays: &[i32], noisy: bool) {
        for d in rays {
            let mut t = s as i32 + d;
            while t & 0x88 == 0 {
                let q = self.sq[t as usize];
                if q == 0 {
                    if !noisy {
                        out.push(Move {
                            from: s,
                            to: t as u8,
                            promo: 0,
                            flag: 0,
                        });
                    }
                } else {
                    if colour(q) != self.side {
                        out.push(Move {
                            from: s,
                            to: t as u8,
                            promo: 0,
                            flag: CAPTURE,
                        });
                    }
                    break;
                }
                t += d;
            }
        }
    }

    /// Castling (3.8.2): the right not lost (the king and that rook unmoved, 3.8.2.1), nothing between
    /// them, and neither the king's square, the square it crosses nor the one it lands on attacked
    /// (3.8.2.2).
    fn castles(&self, out: &mut Vec<Move>) {
        if !self.rules.castling {
            return;
        }
        let (home, king_side, queen_side) = if self.side == WHITE {
            (0x04u8, WK, WQ)
        } else {
            (0x74u8, BK, BQ)
        };
        let them = self.side ^ 8;
        let rook = self.side | ROOK;
        if self.sq[home as usize] != self.side | KING {
            return;
        }
        let free = |a: u8, b: u8| (a..=b).all(|s| self.sq[s as usize] == 0);
        let safe = |a: u8, b: u8| (a..=b).all(|s| !self.attacked(s, them));
        if self.castle & king_side != 0
            && self.sq[(home + 3) as usize] == rook
            && free(home + 1, home + 2)
            && safe(home, home + 2)
        {
            out.push(Move {
                from: home,
                to: home + 2,
                promo: 0,
                flag: CASTLE,
            });
        }
        if self.castle & queen_side != 0
            && self.sq[(home - 4) as usize] == rook
            && free(home - 3, home - 1)
            && safe(home - 2, home)
        {
            out.push(Move {
                from: home,
                to: home - 2,
                promo: 0,
                flag: CASTLE,
            });
        }
    }

    /// Whether a pseudo-legal move is legal: it leaves the mover's king out of check.
    pub fn legal_after(&mut self, m: Move) -> bool {
        let us = self.side;
        let u = self.make(m);
        let ok = !self.in_check(us);
        self.unmake(m, &u);
        ok
    }

    /// Every legal move.
    pub fn legal(&mut self) -> Vec<Move> {
        let mut all = Vec::with_capacity(64);
        self.pseudo(&mut all, false);
        all.retain(|&m| self.legal_after(m));
        all
    }

    /// Whether the side to move has any legal move at all.
    pub fn any_legal(&mut self) -> bool {
        let mut all = Vec::with_capacity(64);
        self.pseudo(&mut all, false);
        all.into_iter().any(|m| self.legal_after(m))
    }

    /// Counts the leaves of the legal move tree `depth` plies deep (perft, the move generator's test).
    pub fn perft(&mut self, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        let mut moves = Vec::with_capacity(64);
        self.pseudo(&mut moves, false);
        let us = self.side;
        let mut n = 0;
        for m in moves {
            let u = self.make(m);
            if !self.in_check(us) {
                n += if depth == 1 { 1 } else { self.perft(depth - 1) };
            }
            self.unmake(m, &u);
        }
        n
    }
}
