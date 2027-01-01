//! The toy's players. Each decides from what its seat may see (`game::View`: its own tiles, the line, how
//! many tiles each holds, and which numbers each has been seen to lack by passing), never from another's
//! tiles. A good player at a Havana table plays as the street teaches: get rid of the heavy tiles before
//! someone dominoes, play the doubles early (they fit only one number), keep the numbers you hold the most
//! of open (so you can follow), and leave the next opponent the numbers it has passed on. In pairs, don't
//! shut out your partner.
//!
//! `skill` (0 to 1) is how often it plays its best move rather than any tile that goes, so a child can
//! beat it some of the time.

use crate::game::{Move, Tile, View, SEATS};

/// The move a seat makes, from its view; `roll` is a fresh random number in [0, 1) for its choices.
pub fn choose(v: &View, skill: f64, roll: f64, roll2: f64) -> Move {
    let plays: Vec<Move> = v
        .moves
        .iter()
        .copied()
        .filter(|m| matches!(m, Move::Play(..)))
        .collect();
    if plays.is_empty() {
        return v.moves.first().copied().unwrap_or(Move::Pass);
    }
    if roll >= skill {
        // any tile that goes
        return plays[((roll2 * plays.len() as f64) as usize).min(plays.len() - 1)];
    }
    let mut best = plays[0];
    let mut top = f64::MIN;
    for (i, &m) in plays.iter().enumerate() {
        // (a hair of order so that equal moves aren't always the first)
        let s = worth(v, m) + ((i as f64 * 7.13 + roll2 * 3.1).sin()) * 0.01;
        if s > top {
            top = s;
            best = m;
        }
    }
    best
}

/// How many of `mine` (but `except`) carry `n`.
fn held(mine: &[Tile], n: u8, except: Tile) -> usize {
    mine.iter().filter(|t| **t != except && t.has(n)).count()
}

fn worth(v: &View, m: Move) -> f64 {
    let Move::Play(t, end) = m else {
        return 0.0;
    };
    let ends_after = match v.ends {
        None => [t.0, t.1],
        Some(mut e) => {
            let i = end as usize;
            e[i] = t.other(e[i]);
            e
        }
    };
    let mut s = t.pips() as f64;
    if t.double() {
        s += 5.0;
    }
    // can I follow? the numbers left open that I still hold
    for n in ends_after {
        s += 2.5 * held(v.mine, n, t).min(3) as f64;
    }
    let lacks = |seat: usize, n: u8| v.lacks[seat] & (1 << n) != 0;
    let next = (v.me + 1) % SEATS;
    if ends_after.iter().all(|&n| lacks(next, n)) {
        // the next opponent has passed on both: it passes again
        s += 9.0;
    }
    if v.variant.pairs {
        let partner = (v.me + 2) % SEATS;
        if ends_after.iter().all(|&n| lacks(partner, n)) {
            s -= 7.0;
        }
        let last = (v.me + 3) % SEATS;
        if ends_after.iter().all(|&n| lacks(last, n)) {
            s += 4.0;
        }
    }
    // the last tile: always
    if v.mine.len() == 1 {
        s += 1000.0;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Game, Hand, Rng, Variant};

    /// A hand played out by four players of these skills; the side that won it (None: tied).
    fn hand(skills: [f64; 4], seed: u64) -> Option<usize> {
        let mut g = Game::new(Variant::default(), seed);
        let mut r = Rng(seed ^ 0xABC);
        play_out(&mut g.hand, skills, &mut r);
        g.hand.score().map(|s| s.0)
    }

    fn play_out(h: &mut Hand, skills: [f64; 4], r: &mut Rng) {
        while !h.over() {
            let s = h.turn;
            let m = choose(&h.view(s), skills[s], r.unit(), r.unit());
            assert!(h.play(m), "the toy chose a move it may not make");
        }
    }

    #[test]
    fn good_players_beat_careless_ones_but_not_always() {
        let mut good = 0;
        let mut careless = 0;
        for seed in 0..400 {
            match hand([1.0, 0.0, 1.0, 0.0], seed) {
                Some(0) => good += 1,
                Some(1) => careless += 1,
                _ => {}
            }
        }
        assert!(good > careless, "good {good} careless {careless}");
        assert!(careless > 60, "a careless side still wins some: {careless}");
    }

    #[test]
    fn it_plays_its_last_tile() {
        let mut r = Rng(4);
        let mut h = Hand::deal(Variant::default(), &mut r, Some(0));
        h.hands[0] = vec![Tile(2, 3)];
        h.ends = Some([3, 8]);
        let m = choose(&h.view(0), 1.0, 0.0, 0.5);
        assert_eq!(m, Move::Play(Tile(2, 3), crate::game::End::A));
    }
}
