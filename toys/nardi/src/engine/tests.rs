//! The engine: it always plays a legal whole play, slicing changes nothing, and stronger beats weaker.

use super::*;
use crate::game::{Game, Phase, Rules, Variant};

struct Rng(u64);
impl Rng {
    fn die(&mut self) -> u8 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % 6) as u8 + 1
    }
}

/// Plays a game, `who[side]` choosing; the winner and its points.
fn duel(r: Rules, who: [Strength; 2], seed: u64) -> (u8, u8) {
    let mut rng = Rng(seed);
    let mut g = Game::new(r);
    while g.phase == Phase::Opening {
        g.opening(rng.die(), rng.die());
    }
    for _ in 0..1000 {
        if g.phase == Phase::Roll {
            g.roll([rng.die(), rng.die()]);
        }
        if let Phase::Over { winner, points } = g.phase {
            return (winner, points);
        }
        let t = g.turn.clone().unwrap();
        let s = g.side;
        let mut th = Think::new(
            &g.pos,
            r,
            s,
            t.dice,
            !g.played[s as usize],
            !g.played[other(s) as usize],
            who[s as usize],
            seed ^ g.moves.len() as u64,
        );
        let play = loop {
            if let Some(p) = th.step(1_000_000) {
                break p;
            }
        };
        for st in play.steps {
            assert!(g.step(st), "the engine's step is legal");
        }
        if let Phase::Over { winner, points } = g.phase {
            return (winner, points);
        }
        assert!(g.end_turn(), "the engine's play is whole");
    }
    panic!("a game that never ends")
}

#[test]
fn the_engine_plays_whole_legal_games_in_both_variants() {
    for v in [Variant::Short, Variant::Long] {
        let r = Rules {
            variant: v,
            ..Rules::default()
        };
        for seed in 1..4 {
            duel(r, [Strength::Master, Strength::Beginner], seed);
        }
    }
}

#[test]
fn slicing_the_thought_changes_nothing() {
    let pos = crate::game::Position::start(Variant::Short);
    let r = Rules::default();
    let whole = Think::new(&pos, r, 0, [6, 4], false, false, Strength::Master, 9)
        .step(u32::MAX)
        .unwrap();
    let mut th = Think::new(&pos, r, 0, [6, 4], false, false, Strength::Master, 9);
    let mut n = 0;
    let sliced = loop {
        n += 1;
        if let Some(p) = th.step(50) {
            break p;
        }
    };
    assert!(n > 5, "it took slices");
    assert_eq!(sliced, whole);
}

#[test]
fn stronger_beats_weaker() {
    let r = Rules::default();
    let mut points = [0u32; 2];
    for seed in 0..24u64 {
        // each strength takes each colour in turn
        let swap = seed % 2 == 1;
        let who = if swap {
            [Strength::Beginner, Strength::Player]
        } else {
            [Strength::Player, Strength::Beginner]
        };
        let (w, p) = duel(r, who, 1000 + seed);
        let strong = u8::from(swap);
        points[usize::from(w != strong)] += p as u32;
    }
    assert!(
        points[0] > points[1],
        "player {} beginner {}",
        points[0],
        points[1]
    );
}

/// How long a unit of thought takes here (run with `--ignored --nocapture` in release, to set the frame's
/// budget).
#[test]
#[ignore]
fn time_a_unit_of_thought() {
    let r = Rules::default();
    let mut rng = Rng(5);
    let mut g = Game::new(r);
    g.opening(3, 1);
    let mut units = 0u64;
    let t0 = std::time::Instant::now(); // wasm-ok: a test on the build machine
    let mut most = 0u64;
    for _ in 0..60 {
        if !matches!(g.phase, Phase::Moving) {
            if g.phase == Phase::Roll {
                g.roll([rng.die(), rng.die()]);
            } else {
                break;
            }
        }
        let t = g.turn.clone().unwrap();
        let s = g.side;
        let mut th = Think::new(&g.pos, r, s, t.dice, false, false, Strength::Master, 3);
        let p = th.step(u32::MAX).unwrap();
        units += th.work;
        most = most.max(th.work);
        for st in p.steps {
            g.step(st);
        }
        if matches!(g.phase, Phase::Over { .. }) {
            break;
        }
        g.end_turn();
    }
    let us = t0.elapsed().as_secs_f64() * 1e6;
    println!(
        "{units} units in {us:.0} µs: {:.3} µs a unit; the most in one choice {most}",
        us / units as f64
    );
}
