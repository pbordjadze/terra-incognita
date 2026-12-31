//! How the pieces move (対局規則 第4条, 第5条) and which moves are allowed (第10条): attacks, every move of
//! the side to move, and the forbidden ones taken out (a king left in check, two pawns on a file, a piece
//! with nowhere to go, a pawn dropped to give mate).

use super::{in_zone, sq_at, xy, Color, From, Kind, Move, Piece, Position, HAND};

/// The eight directions as Black sees them, y toward the far side: N, NE, E, SE, S, SW, W, NW.
const DIRS: [(i32, i32); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

/// A direction as White sees it (forward and back swapped).
const FLIP: [usize; 8] = [4, 3, 2, 1, 0, 7, 6, 5];

const N: u8 = 1;
const NE: u8 = 1 << 1;
const E: u8 = 1 << 2;
const SE: u8 = 1 << 3;
const S: u8 = 1 << 4;
const SW: u8 = 1 << 5;
const W: u8 = 1 << 6;
const NW: u8 = 1 << 7;
const GOLD: u8 = N | NE | NW | E | W | S;
const DIAG: u8 = NE | SE | SW | NW;
const ORTH: u8 = N | E | S | W;

/// The one-square steps of each kind, as Black sees them.
fn steps(k: Kind) -> u8 {
    match k {
        Kind::Pawn => N,
        Kind::Silver => N | NE | NW | SE | SW,
        Kind::Gold | Kind::ProPawn | Kind::ProLance | Kind::ProKnight | Kind::ProSilver => GOLD,
        Kind::King => 0xFF,
        Kind::Horse => ORTH,
        Kind::Dragon => DIAG,
        Kind::Lance | Kind::Knight | Kind::Bishop | Kind::Rook => 0,
    }
}

/// The directions each kind slides along, as Black sees them.
fn slides(k: Kind) -> u8 {
    match k {
        Kind::Lance => N,
        Kind::Bishop | Kind::Horse => DIAG,
        Kind::Rook | Kind::Dragon => ORTH,
        _ => 0,
    }
}

/// A direction (Black's numbering) as this side sees it.
fn own(d: usize, c: Color) -> usize {
    match c {
        Color::Black => d,
        Color::White => FLIP[d],
    }
}

impl Position {
    /// Whether side `by` attacks square `sq`.
    pub fn attacked(&self, sq: u8, by: Color) -> bool {
        let (x, y) = xy(sq);
        for (d, &(dx, dy)) in DIRS.iter().enumerate() {
            // from the square toward a possible attacker, which moves the opposite way to reach it
            let toward = own((d + 4) % 8, by);
            let bit = 1u8 << toward;
            let (mut cx, mut cy, mut k) = (x + dx, y + dy, 1);
            while let Some(c) = sq_at(cx, cy) {
                if let Some(p) = self.at(c) {
                    if p.color == by
                        && ((k == 1 && steps(p.kind) & bit != 0) || slides(p.kind) & bit != 0)
                    {
                        return true;
                    }
                    break;
                }
                cx += dx;
                cy += dy;
                k += 1;
            }
        }
        // a knight two forward and one aside, as `by` moves
        let fy = y - 2 * by.forward();
        [x - 1, x + 1].into_iter().any(|kx| {
            sq_at(kx, fy)
                .and_then(|c| self.at(c))
                .is_some_and(|p| p.color == by && p.kind == Kind::Knight)
        })
    }

    /// The squares a piece on `from` reaches (empty or holding an enemy), whatever else the rules say.
    pub fn reach(&self, from: u8, out: &mut Vec<u8>) {
        let Some(p) = self.at(from) else { return };
        let (x, y) = xy(from);
        let mut land = |c: u8| -> bool {
            match self.at(c) {
                None => {
                    out.push(c);
                    true
                }
                Some(q) => {
                    if q.color != p.color {
                        out.push(c);
                    }
                    false
                }
            }
        };
        if p.kind == Kind::Knight {
            let fy = y + 2 * p.color.forward();
            for kx in [x - 1, x + 1] {
                if let Some(c) = sq_at(kx, fy) {
                    land(c);
                }
            }
            return;
        }
        let (st, sl) = (steps(p.kind), slides(p.kind));
        for d in 0..8 {
            let bit = 1u8 << d;
            if (st | sl) & bit == 0 {
                continue;
            }
            let (dx, dy) = DIRS[own(d, p.color)];
            let (mut cx, mut cy) = (x + dx, y + dy);
            while let Some(c) = sq_at(cx, cy) {
                if !land(c) || sl & bit == 0 {
                    break;
                }
                cx += dx;
                cy += dy;
            }
        }
    }

    /// The files (by x) holding an unpromoted pawn of this side.
    pub fn pawn_files(&self, c: Color) -> u16 {
        let mut f = 0u16;
        for (sq, p) in self.pieces() {
            if p.color == c && p.kind == Kind::Pawn {
                f |= 1 << (sq % 9);
            }
        }
        f
    }

    /// Whether dropping this kind on row `y`, file `x` is allowed for the side to move, the board aside.
    pub fn drop_allowed(&self, k: Kind, x: i32, y: i32, pawn_files: u16) -> bool {
        if self.rules.forced && !Position::can_move_from(k, self.side, y) {
            return false;
        }
        !(k == Kind::Pawn && self.rules.two_pawns && pawn_files & (1 << x) != 0)
    }

    /// The moves of the side to move by how the pieces move and the board's edges, before taking out the
    /// ones that leave the king in check or drop a pawn to mate. With `captures` only those that take.
    pub fn pseudo(&self, out: &mut Vec<Move>, captures: bool) {
        let us = self.side;
        let mut to = Vec::with_capacity(24);
        for (from, p) in self.pieces() {
            if p.color != us {
                continue;
            }
            to.clear();
            self.reach(from, &mut to);
            let fy = xy(from).1;
            for &t in &to {
                if captures && self.at(t).is_none() {
                    continue;
                }
                self.push_promotions(out, from, t, p.kind, fy);
            }
        }
        if captures || !self.rules.drops {
            return;
        }
        let files = self.pawn_files(us);
        for (i, &n) in self.hands[us.index()].iter().enumerate() {
            if n == 0 {
                continue;
            }
            let k = HAND[i];
            for t in 0..81u8 {
                let (x, y) = xy(t);
                if self.at(t).is_none() && self.drop_allowed(k, x, y, files) {
                    out.push(Move {
                        from: From::Hand(k),
                        to: t,
                        promote: false,
                    });
                }
            }
        }
    }

    /// A move from `from` to `to`, promoting where it may, and not promoting unless it must (第5条4項).
    fn push_promotions(&self, out: &mut Vec<Move>, from: u8, to: u8, k: Kind, fy: i32) {
        let us = self.side;
        let ty = xy(to).1;
        let may = k.promoted().is_some() && (in_zone(us, fy) || in_zone(us, ty));
        let must = self.rules.forced && !Position::can_move_from(k, us, ty);
        let mv = |promote| Move {
            from: super::From::Board(from),
            to,
            promote,
        };
        if may {
            out.push(mv(true));
        }
        if !must || !may {
            out.push(mv(false));
        }
    }

    /// Whether a move, once made by the side to move, is allowed: its king not left attacked, and no pawn
    /// dropped to give mate (打ち歩詰め) while the two-pawn rules are on.
    pub fn legal(&mut self, m: Move) -> bool {
        let us = self.side;
        let u = self.make(m);
        let mut ok = !self.king(us).is_some_and(|k| self.attacked(k, us.other()));
        if ok && self.rules.two_pawns && m.from == From::Hand(Kind::Pawn) {
            let (x, y) = xy(m.to);
            let checks =
                sq_at(x, y + us.forward()).is_some_and(|s| self.king(us.other()) == Some(s));
            if checks && !self.has_move() {
                ok = false;
            }
        }
        self.unmake(m, u);
        ok
    }

    /// Whether the side to move has any move that leaves its king safe (a pawn-drop mate isn't asked about:
    /// a pawn dropped can never answer a check from a pawn beside the king).
    pub fn has_move(&mut self) -> bool {
        let mut ms = Vec::with_capacity(128);
        self.pseudo(&mut ms, false);
        let us = self.side;
        ms.into_iter().any(|m| {
            let u = self.make(m);
            let safe = !self.king(us).is_some_and(|k| self.attacked(k, us.other()));
            self.unmake(m, u);
            safe
        })
    }

    /// Every allowed move of the side to move.
    pub fn legal_moves(&mut self) -> Vec<Move> {
        let mut ms = Vec::with_capacity(128);
        self.pseudo(&mut ms, false);
        ms.retain(|&m| self.legal(m));
        ms
    }

    /// Whether a move (allowed or not) gives check.
    pub fn gives_check(&mut self, m: Move) -> bool {
        let u = self.make(m);
        let c = self.in_check();
        self.unmake(m, u);
        c
    }

    /// The piece a move moves (or drops), as it stands before the move.
    pub fn mover(&self, m: Move) -> Option<Piece> {
        match m.from {
            From::Board(f) => self.at(f),
            From::Hand(k) => Some(Piece::new(k, self.side)),
        }
    }

    /// Counts the leaf positions `depth` moves on (perft), for the tests.
    pub fn perft(&mut self, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        let ms = self.legal_moves();
        if depth == 1 {
            return ms.len() as u64;
        }
        let mut n = 0;
        for m in ms {
            let u = self.make(m);
            n += self.perft(depth - 1);
            self.unmake(m, u);
        }
        n
    }
}
