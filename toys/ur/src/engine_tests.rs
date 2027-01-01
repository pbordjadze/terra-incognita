use super::*;
use crate::game::{Game, PIECES};

/// The same search written plainly, recursively: the sliced one must agree with it exactly.
fn value(p: &Pos, r: &Rules, depth: u8, me: usize) -> f32 {
    if depth == 0 || p.winner().is_some() {
        return eval(p, r, me);
    }
    let mut acc = 0.0;
    for roll in 0..=4u8 {
        let moves = p.moves(r, roll);
        let v = if moves.is_empty() {
            value(&passed(*p), r, depth - 1, me)
        } else {
            let vals = moves.as_slice().iter().map(|&f| {
                let mut q = *p;
                q.play(
                    r,
                    Move {
                        throw: roll,
                        from: Some(f),
                    },
                );
                value(&q, r, depth - 1, me)
            });
            if p.turn as usize == me {
                vals.fold(f32::NEG_INFINITY, f32::max)
            } else {
                vals.fold(f32::INFINITY, f32::min)
            }
        };
        acc += chance(roll) * v;
    }
    acc
}

fn plain_best(p: &Pos, r: &Rules, throw: u8, depth: u8) -> Option<u8> {
    let me = p.turn as usize;
    let mut best = (f32::NEG_INFINITY, None);
    for &f in p.moves(r, throw).as_slice() {
        let mut q = *p;
        q.play(
            r,
            Move {
                throw,
                from: Some(f),
            },
        );
        let v = if depth == 0 || q.winner().is_some() {
            eval(&q, r, me)
        } else {
            value(&q, r, depth, me)
        };
        if v > best.0 {
            best = (v, Some(f));
        }
    }
    best.1
}

/// Positions from the middle of real games.
fn positions() -> Vec<(Pos, u8)> {
    let mut out = Vec::new();
    let mut g = Game::new(Rules::default());
    let mut s = 99u64;
    while !g.over() && out.len() < 40 {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
        let throw = ((s >> 33) as u32 & 15).count_ones() as u8;
        let moves = g.pos.moves(&g.rules, throw);
        if moves.len() > 1 {
            out.push((g.pos, throw));
        }
        let k = (s >> 50) as usize % moves.len().max(1);
        let from = moves.as_slice().get(k).copied();
        g.play(Move { throw, from }).unwrap();
    }
    out
}

#[test]
fn the_sliced_search_agrees_with_the_plain_one() {
    let r = Rules::default();
    for (p, throw) in positions() {
        for depth in [0u8, 1, 2] {
            let s = match depth {
                0 => Strength::Novice,
                1 => Strength::Player,
                _ => Strength::Scribe,
            };
            let mut t = Think::new(p, r, throw, s, 1);
            t.haze = 0.0;
            t.depth = depth;
            // thinking in the smallest slices changes nothing
            while !t.step(7) {}
            assert_eq!(
                t.chosen().unwrap().from,
                plain_best(&p, &r, throw, depth),
                "{p:?} throw {throw} depth {depth}"
            );
        }
    }
}

#[test]
fn a_throw_with_no_moves_or_one_is_decided_at_once() {
    let r = Rules::default();
    let p = Pos::start();
    let t = Think::new(p, r, 0, Strength::Scribe, 1);
    assert_eq!(t.chosen().unwrap().from, None);
    let t = Think::new(p, r, 3, Strength::Scribe, 1);
    assert_eq!(t.chosen().unwrap().from, Some(0));
}

#[test]
fn it_takes_the_winning_move() {
    let r = Rules::default();
    let p = Pos::start();
    // a piece two from home and one waiting: with a 2 even the haziest bears it off
    let mut q = p;
    q.waiting = [1, 7];
    q.home[0] = 5;
    q.on[0] = 1 << 13;
    let mut t = Think::new(q, r, 2, Strength::Novice, 7);
    assert_eq!(t.finish().from, Some(13));
}

#[test]
fn it_knocks_off_a_piece_rather_than_dawdle() {
    let r = Rules::default();
    // its piece on 3 can take the other's on 6; its other piece could amble from 9 to 12
    let mut p = Pos::start();
    p.on[0] = (1 << 3) | (1 << 9);
    p.waiting[0] = 5;
    p.on[1] = 1 << 6;
    p.waiting[1] = 6;
    for s in [Strength::Player, Strength::Scribe] {
        let mut t = Think::new(p, r, 3, s, 3);
        assert_eq!(t.finish().from, Some(3), "{s:?}");
    }
}

#[test]
fn it_takes_the_central_rosette() {
    let r = Rules::default();
    let mut p = Pos::start();
    p.on[0] = (1 << 6) | (1 << 1);
    p.waiting[0] = 5;
    let mut t = Think::new(p, r, 2, Strength::Scribe, 5);
    assert_eq!(t.finish().from, Some(6));
}

/// One game between two strengths (each its own seed), the throws from a fixed generator; who won.
fn duel(a: Strength, b: Strength, seed: u64) -> u8 {
    let mut g = Game::new(Rules::default());
    let mut s = seed;
    while !g.over() {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let throw = ((s >> 33) as u32 & 15).count_ones() as u8;
        let who = if g.pos.turn == 0 { a } else { b };
        let mut t = Think::new(g.pos, g.rules, throw, who, s);
        let m = t.finish();
        g.play(m).expect("the engine plays only legal moves");
        assert!(g.record.len() < 3000);
    }
    g.pos.winner().unwrap()
}

#[test]
fn the_strong_beat_the_weak() {
    let mut wins = 0;
    let n = 24;
    for seed in 0..n {
        // each strength plays first half the time
        if seed % 2 == 0 {
            wins += (duel(Strength::Scribe, Strength::Novice, seed) == 0) as u32;
        } else {
            wins += (duel(Strength::Novice, Strength::Scribe, seed) == 1) as u32;
        }
    }
    assert!(wins * 3 >= n as u32 * 2, "the scribe won {wins} of {n}");
}

#[test]
fn a_slice_is_small() {
    // the toy gives it a budget a frame; the deepest search on a busy position keeps to it
    let r = Rules::default();
    let mut most = 0u64;
    for (p, throw) in positions() {
        let mut t = Think::new(p, r, throw, Strength::Scribe, 1);
        let before = t.nodes;
        t.step(3000);
        most = most.max(t.nodes - before);
    }
    assert!(most <= 3001, "{most}");
    let _ = PIECES;
}
