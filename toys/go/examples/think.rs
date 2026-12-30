//! The engine measured: how long one slice of its thinking takes on each board (the frame's share), how
//! many simulations a second, and a few games of each strength against the next and against a beginner.
//! `cd toys && cargo run --release -p go --example think [-- games]`
use go::engine::{policy::Rng, Census, Engine, LEVELS, SLICE};
use go::game::{board::EMPTY, score, Color, Game, Move, Phase, Rules, KOMI};
use std::time::Instant;

fn beginner(g: &Game, rng: &mut Rng) -> Move {
    let b = &g.board;
    let c = b.to_play;
    for p in b.points() {
        if b.get(p) == EMPTY && b.legal(p, c).is_ok() {
            for q in b.around(p) {
                if b.get(q) == c.other().cell() && b.atari_at(q) == Some(p) {
                    return g.move_at(p);
                }
            }
        }
    }
    let e: Vec<u16> = b.empties().to_vec();
    for _ in 0..e.len() * 2 {
        let p = e[rng.below(e.len())];
        if !b.is_eye(p, c) && b.legal(p, c).is_ok() {
            return g.move_at(p);
        }
    }
    Move::Pass
}

fn mv(e: &mut Engine, g: &Game, worst: &mut f64) -> Move {
    loop {
        let t = Instant::now();
        let m = e.think(g, true, SLICE);
        *worst = worst.max(t.elapsed().as_secs_f64() * 1e3);
        if let Some(m) = m {
            return m;
        }
    }
}

/// One game; `a` plays Black. Returns Black's margin.
fn play(size: usize, a: &mut dyn FnMut(&Game) -> Move, b: &mut dyn FnMut(&Game) -> Move) -> f32 {
    let mut g = Game::new(size, Rules::default());
    while g.phase() == Phase::Playing && g.moves.len() < 3 * size * size {
        let m = if g.to_play() == Color::Black {
            a(&g)
        } else {
            b(&g)
        };
        g.play(m).expect("legal");
    }
    let mut c = Census::new(&g.board, 3);
    while !c.run(SLICE) {}
    let count = score::count(&g.board, &c.dead(), KOMI);
    if std::env::var("SHOW").is_ok() {
        println!(
            "{:?}{} moves, margin {}, prisoners {:?}, territory {:?}",
            g.board,
            g.moves.len(),
            count.margin(),
            count.prisoners,
            count.territory
        );
    }
    count.margin()
}

fn main() {
    let games: usize = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(4);
    for size in [9, 13, 19] {
        let g = Game::new(size, Rules::default());
        let mut e = Engine::new(1);
        e.level = 2;
        let t = Instant::now();
        let mut slices = 0;
        let mut worst = 0.0f64;
        let mut times = Vec::new();
        loop {
            let s = Instant::now();
            let m = e.think(&g, true, SLICE);
            let ms = s.elapsed().as_secs_f64() * 1e3;
            worst = worst.max(ms);
            times.push(ms);
            slices += 1;
            if m.is_some() {
                break;
            }
        }
        times.sort_by(f64::total_cmp);
        let all = t.elapsed().as_secs_f64();
        println!(
            "{size}x{size}: {} sims in {slices} slices, {:.2} s; slice median {:.2} ms, worst {:.2} ms; {:.0} sims/s",
            LEVELS[2].0,
            all,
            times[times.len() / 2],
            worst,
            LEVELS[2].0 as f64 / all
        );
    }
    let mut worst = 0.0;
    for level in 0..3 {
        let mut won = 0;
        for k in 0..games {
            let mut e = Engine::new(10 + k as u64);
            e.level = level;
            let mut rng = Rng::new(k as u64 + 1);
            let mut eng = |g: &Game| mv(&mut e, g, &mut worst);
            let mut beg = |g: &Game| beginner(g, &mut rng);
            let m = if k % 2 == 0 {
                play(9, &mut eng, &mut beg)
            } else {
                -play(9, &mut beg, &mut eng)
            };
            won += (m > 0.0) as usize;
        }
        println!("level {level} against a beginner on 9x9: won {won} of {games}");
    }
    for level in 0..2 {
        let mut won = 0;
        for k in 0..games {
            let mut a = Engine::new(20 + k as u64);
            a.level = level;
            let mut b = Engine::new(40 + k as u64);
            b.level = level + 1;
            let mut w2 = 0.0;
            let mut ea = |g: &Game| mv(&mut a, g, &mut worst);
            let mut eb = |g: &Game| mv(&mut b, g, &mut w2);
            let m = if k % 2 == 0 {
                -play(9, &mut ea, &mut eb)
            } else {
                play(9, &mut eb, &mut ea)
            };
            won += (m > 0.0) as usize;
        }
        println!(
            "level {} against level {level} on 9x9: won {won} of {games}",
            level + 1
        );
    }
    println!("worst slice in the games: {worst:.2} ms");
}
