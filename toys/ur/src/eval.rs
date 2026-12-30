//! How good a position looks to one player, without looking ahead: the engine's leaf (`engine.rs`).
//!
//! Written for this toy from the game's own logic, not taken from any engine: a piece is worth the squares it
//! has come (a borne-off piece more than its fifteen, since it can't be lost), a piece on the central rosette
//! more again (it is safe there and holds the square against the other side), and a piece in the middle row
//! is worth less by the chance that a piece behind it hits it on the next throw (the throw's chances, 1, 4,
//! 6, 4, 1 in 16) times what it would lose.

use crate::game::{Pos, Rules, CHANCES, HOME, MIDDLE, PATH, PIECES};

/// A won game, worth more than any position.
pub const WIN: f32 = 10_000.0;

/// What a borne-off piece is worth.
const HOME_WORTH: f32 = 19.0;
/// The central rosette held.
const MIDDLE_WORTH: f32 = 4.0;

/// The chance a throw is exactly `n` (0 to 4).
pub fn chance(n: u8) -> f32 {
    CHANCES.get(n as usize).copied().unwrap_or(0) as f32 / 16.0
}

/// One side's own worth, before what threatens it.
fn worth(pos: &Pos, p: usize) -> f32 {
    let mut w = pos.home[p] as f32 * HOME_WORTH;
    for sq in 1..=PATH {
        if pos.has(p, sq) {
            w += sq as f32;
        }
    }
    if pos.has(p, MIDDLE) {
        w += MIDDLE_WORTH;
    }
    w
}

/// What side `p` stands to lose on the next throw of the other side: each piece of `p`'s in the middle row
/// (bar a safe central rosette) weighed by the chance a piece behind it lands on it.
fn danger(pos: &Pos, rules: &Rules, p: usize) -> f32 {
    let o = 1 - p;
    let mut lose = 0.0;
    for sq in 5..=12u8 {
        if !pos.has(p, sq) || (sq == MIDDLE && rules.safe) {
            continue;
        }
        let mut hit = 0.0;
        for back in 1..=4u8 {
            let from = sq - back;
            // a piece behind it on the other side's route (route squares are shared in the middle row; a
            // waiting piece enters on square `back` and can't reach the middle in one throw)
            if from >= 1 && pos.has(o, from) {
                hit += chance(back);
            }
        }
        lose += hit.min(1.0) * (sq as f32 + 3.0);
    }
    lose
}

/// How good `pos` is for player `me`, the other side's to throw next or `me`'s.
pub fn eval(pos: &Pos, rules: &Rules, me: usize) -> f32 {
    if let Some(w) = pos.winner() {
        return if w as usize == me { WIN } else { -WIN };
    }
    let o = 1 - me;
    let mut v = worth(pos, me) - worth(pos, o);
    // only the side not to throw can be hit next
    if pos.turn as usize == o {
        v -= danger(pos, rules, me);
    } else {
        v += danger(pos, rules, o);
    }
    v
}

/// A rough share of the race run by each side (0 to 1): for the toy's own use, as a measure of who leads.
pub fn run(pos: &Pos, p: usize) -> f32 {
    let mut s = pos.home[p] as f32 * HOME as f32;
    for sq in 1..=PATH {
        if pos.has(p, sq) {
            s += sq as f32;
        }
    }
    s / (PIECES as f32 * HOME as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_start_is_even() {
        let p = Pos::start();
        assert_eq!(eval(&p, &Rules::default(), 0), 0.0);
        assert_eq!(eval(&p, &Rules::default(), 1), 0.0);
    }

    #[test]
    fn a_win_outweighs_everything() {
        let mut p = Pos::start();
        p.home[0] = 7;
        p.waiting[0] = 0;
        assert_eq!(eval(&p, &Rules::default(), 0), WIN);
        assert_eq!(eval(&p, &Rules::default(), 1), -WIN);
    }

    #[test]
    fn a_piece_in_reach_is_worth_less() {
        let mut safe = Pos::start();
        safe.on[0] = 1 << 7;
        safe.waiting[0] = 6;
        safe.turn = 1;
        let mut near = safe;
        near.on[1] = 1 << 5;
        near.waiting[1] = 6;
        let mut far = safe;
        far.on[1] = 1 << 1;
        far.waiting[1] = 6;
        let r = Rules::default();
        // a piece two behind can hit it (6 in 16); one six behind can't
        assert!((danger(&near, &r, 0) - chance(2) * 10.0).abs() < 1e-6);
        assert_eq!(danger(&far, &r, 0), 0.0);
        // on the safe central rosette nothing threatens it
        let mut middle = near;
        middle.on[0] = 1 << MIDDLE;
        assert_eq!(danger(&middle, &r, 0), 0.0);
    }
}
