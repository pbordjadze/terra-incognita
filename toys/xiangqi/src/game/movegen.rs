//! Where each piece may go, which points it attacks, and whether a move is legal (it leaves its own general
//! safe, and the generals not facing on an open file while that law is on).

use super::{at, file, in_palace, own_half, rank, Kind, Move, Piece, Position, Side};

const ORTH: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const DIAG: [(i32, i32); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
/// A horse's eight steps (file, rank) and its leg: the point next to it it must pass.
pub const HORSE: [((i32, i32), (i32, i32)); 8] = [
    ((1, 2), (0, 1)),
    ((-1, 2), (0, 1)),
    ((1, -2), (0, -1)),
    ((-1, -2), (0, -1)),
    ((2, 1), (1, 0)),
    ((2, -1), (1, 0)),
    ((-2, 1), (-1, 0)),
    ((-2, -1), (-1, 0)),
];

fn fr(p: usize) -> (i32, i32) {
    (file(p) as i32, rank(p) as i32)
}

/// The soldier's forward step in ranks.
pub fn forward(side: Side) -> i32 {
    if side == Side::Red {
        1
    } else {
        -1
    }
}

/// Every pseudo-legal move of the side to move (its general may be left in check), appended to `out`.
pub fn pseudo(pos: &Position, out: &mut Vec<Move>) {
    for p in 0..super::POINTS {
        if pos.board[p].side() == Some(pos.side) {
            piece_moves(pos, p, false, out);
        }
    }
}

/// Only the pseudo-legal captures of the side to move.
pub fn captures(pos: &Position, out: &mut Vec<Move>) {
    for p in 0..super::POINTS {
        if pos.board[p].side() == Some(pos.side) {
            piece_moves(pos, p, true, out);
        }
    }
}

/// The pseudo-legal moves of the piece on `p` (its side's, whoever is to move).
pub fn piece_moves(pos: &Position, p: usize, only_captures: bool, out: &mut Vec<Move>) {
    let pc = pos.board[p];
    let (Some(side), Some(kind)) = (pc.side(), pc.kind()) else {
        return;
    };
    let add = |to: usize, out: &mut Vec<Move>| {
        let there = pos.board[to];
        if there.side() != Some(side) && !(only_captures && there.is_none()) {
            out.push(Move::new(p, to));
        }
    };
    match kind {
        Kind::General | Kind::Advisor => {
            let dirs = if kind == Kind::General { ORTH } else { DIAG };
            for t in steps(p, &dirs).filter(|&t| in_palace(t, side)) {
                add(t, out);
            }
        }
        Kind::Elephant => {
            for t in elephant_steps(pos, p, side) {
                add(t, out);
            }
        }
        Kind::Horse => {
            for t in horse_steps(pos, p) {
                add(t, out);
            }
        }
        Kind::Chariot => chariot(pos, p, &add, out),
        Kind::Cannon => {
            for d in ORTH {
                cannon_line(pos, p, side, d, only_captures, out);
            }
        }
        Kind::Soldier => {
            for t in soldier_steps(p, side) {
                add(t, out);
            }
        }
    }
}

/// The points one step from `p` in these directions.
fn steps(p: usize, dirs: &[(i32, i32)]) -> impl Iterator<Item = usize> + '_ {
    let (f, r) = fr(p);
    dirs.iter().filter_map(move |&(df, dr)| at(f + df, r + dr))
}

/// Two points diagonally, on its own side of the river, its eye clear while that law holds.
fn elephant_steps(pos: &Position, p: usize, side: Side) -> impl Iterator<Item = usize> + '_ {
    let (f, r) = fr(p);
    DIAG.iter().filter_map(move |&(df, dr)| {
        let t = at(f + 2 * df, r + 2 * dr).filter(|&t| own_half(t, side))?;
        let eye = at(f + df, r + dr)?;
        (!pos.laws.elephant_eye || pos.board[eye].is_none()).then_some(t)
    })
}

/// A step and a diagonal, its leg clear while that law holds.
fn horse_steps(pos: &Position, p: usize) -> impl Iterator<Item = usize> + '_ {
    let (f, r) = fr(p);
    HORSE.iter().filter_map(move |&((df, dr), (lf, lr))| {
        let t = at(f + df, r + dr)?;
        let leg = at(f + lf, r + lr)?;
        (!pos.laws.horse_leg || pos.board[leg].is_none()).then_some(t)
    })
}

/// Forward one; once across the river, sideways one too.
fn soldier_steps(p: usize, side: Side) -> impl Iterator<Item = usize> {
    let (f, r) = fr(p);
    let across = !own_half(p, side);
    let fwd = at(f, r + forward(side));
    let sides = [-1, 1].map(|df| at(f + df, r).filter(|_| across));
    std::iter::once(fwd).chain(sides).flatten()
}

fn chariot(pos: &Position, p: usize, add: &dyn Fn(usize, &mut Vec<Move>), out: &mut Vec<Move>) {
    let (f, r) = fr(p);
    for (df, dr) in ORTH {
        let mut k = 1;
        while let Some(t) = at(f + df * k, r + dr * k) {
            add(t, out);
            if !pos.board[t].is_none() {
                break;
            }
            k += 1;
        }
    }
}

/// A cannon's moves along one line: any empty points up to the first piece; a capture of the first enemy
/// piece past exactly one screen (or, with the screen's law off, of the first piece itself, as a chariot).
fn cannon_line(
    pos: &Position,
    p: usize,
    side: Side,
    (df, dr): (i32, i32),
    only_captures: bool,
    out: &mut Vec<Move>,
) {
    let (f, r) = fr(p);
    let mut k = 1;
    let mut screened = false;
    while let Some(t) = at(f + df * k, r + dr * k) {
        k += 1;
        let there = pos.board[t];
        if there.is_none() {
            if !screened && !only_captures {
                out.push(Move::new(p, t));
            }
            continue;
        }
        if !pos.laws.cannon_screen {
            if there.side() != Some(side) {
                out.push(Move::new(p, t));
            }
            return;
        }
        if screened {
            if there.side() != Some(side) {
                out.push(Move::new(p, t));
            }
            return;
        }
        screened = true;
    }
}

/// Whether the generals face each other on one file with nothing between.
pub fn generals_face(pos: &Position) -> bool {
    let (r, b) = (pos.general(Side::Red), pos.general(Side::Black));
    if file(r) != file(b) {
        return false;
    }
    let mut p = r + super::FILES;
    while p < b {
        if !pos.board[p].is_none() {
            return false;
        }
        p += super::FILES;
    }
    true
}

/// Whether `side`'s general stands attacked.
pub fn in_check(pos: &Position, side: Side) -> bool {
    attacked_by(pos, pos.general(side), side.other())
}

/// Whether any piece of `by` could capture on `sq` (pseudo-legally), whoever is to move.
pub fn attacked_by(pos: &Position, sq: usize, by: Side) -> bool {
    line_attack(pos, sq, by)
        || horse_attack(pos, sq, by)
        || soldier_attack(pos, sq, by)
        || short_attack(pos, sq, by)
}

/// Along the lines: a chariot first, a cannon past one screen (or first, with the screen's law off).
fn line_attack(pos: &Position, sq: usize, by: Side) -> bool {
    let (f, r) = fr(sq);
    let chariot = Piece::new(by, Kind::Chariot);
    let cannon = Piece::new(by, Kind::Cannon);
    let cannon_at = usize::from(pos.laws.cannon_screen);
    for (df, dr) in ORTH {
        let mut k = 1;
        let mut screens = 0;
        while let Some(t) = at(f + df * k, r + dr * k) {
            k += 1;
            let pc = pos.board[t];
            if pc.is_none() {
                continue;
            }
            if (screens == 0 && pc == chariot) || (screens == cannon_at && pc == cannon) {
                return true;
            }
            screens += 1;
            if screens > cannon_at {
                break;
            }
        }
    }
    false
}

fn horse_attack(pos: &Position, sq: usize, by: Side) -> bool {
    let (f, r) = fr(sq);
    let horse = Piece::new(by, Kind::Horse);
    HORSE.iter().any(|&((df, dr), (lf, lr))| {
        let Some(h) = at(f - df, r - dr).filter(|&h| pos.board[h] == horse) else {
            return false;
        };
        let (hf, hr) = fr(h);
        !pos.laws.horse_leg || at(hf + lf, hr + lr).is_some_and(|leg| pos.board[leg].is_none())
    })
}

/// A soldier from behind `sq` (its forward step) or, once across the river, from the side.
fn soldier_attack(pos: &Position, sq: usize, by: Side) -> bool {
    let (f, r) = fr(sq);
    let soldier = Piece::new(by, Kind::Soldier);
    let behind = at(f, r - forward(by)).is_some_and(|s| pos.board[s] == soldier);
    behind
        || [-1, 1]
            .iter()
            .any(|&df| at(f + df, r).is_some_and(|s| pos.board[s] == soldier && !own_half(s, by)))
}

/// The general and advisors in their palace, the elephants on their side of the river.
fn short_attack(pos: &Position, sq: usize, by: Side) -> bool {
    let (f, r) = fr(sq);
    let is = |p: Option<usize>, k: Kind| p.is_some_and(|p| pos.board[p] == Piece::new(by, k));
    if in_palace(sq, by) {
        if ORTH
            .iter()
            .any(|&(df, dr)| is(at(f + df, r + dr), Kind::General))
        {
            return true;
        }
        if DIAG
            .iter()
            .any(|&(df, dr)| is(at(f + df, r + dr), Kind::Advisor))
        {
            return true;
        }
    }
    own_half(sq, by)
        && DIAG.iter().any(|&(df, dr)| {
            is(at(f + 2 * df, r + 2 * dr), Kind::Elephant)
                && (!pos.laws.elephant_eye
                    || at(f + df, r + dr).is_some_and(|e| pos.board[e].is_none()))
        })
}

/// Whether the mover's own general is safe after a move that was just made (`pos.side` is now the other's).
pub fn left_safe(pos: &Position) -> bool {
    let mover = pos.side.other();
    !in_check(pos, mover) && !(pos.laws.flying_general && generals_face(pos))
}

/// Whether a pseudo-legal move is legal.
pub fn is_legal(pos: &mut Position, m: Move) -> bool {
    let u = pos.make(m);
    let ok = left_safe(pos);
    pos.unmake(m, u);
    ok
}

/// Every legal move of the side to move.
pub fn legal(pos: &Position) -> Vec<Move> {
    let mut all = Vec::with_capacity(64);
    pseudo(pos, &mut all);
    let mut p = pos.clone();
    all.retain(|&m| is_legal(&mut p, m));
    all
}

/// The legal moves of the piece on `from` (for the marks a lifted disc shows).
pub fn legal_from(pos: &Position, from: usize) -> Vec<Move> {
    if pos.board[from].side() != Some(pos.side) {
        return Vec::new();
    }
    let mut all = Vec::with_capacity(17);
    piece_moves(pos, from, false, &mut all);
    let mut p = pos.clone();
    all.retain(|&m| is_legal(&mut p, m));
    all
}

/// Whether the side to move has any legal move at all (cheaper than [`legal`]: it stops at the first).
pub fn any_legal(pos: &Position) -> bool {
    let mut all = Vec::with_capacity(64);
    pseudo(pos, &mut all);
    let mut p = pos.clone();
    all.into_iter().any(|m| is_legal(&mut p, m))
}

/// Counts the leaf positions `depth` legal moves on (perft).
pub fn perft(pos: &mut Position, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    let mut ms = Vec::with_capacity(64);
    pseudo(pos, &mut ms);
    let mut n = 0;
    for m in ms {
        let u = pos.make(m);
        if left_safe(pos) {
            n += perft(pos, depth - 1);
        }
        pos.unmake(m, u);
    }
    n
}
