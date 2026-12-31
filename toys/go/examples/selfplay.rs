//! The computer against itself, as the toy's card plays it: how many moves a game takes, how long the
//! thinking takes in all, and the count at the end, with the board. Prints each game's move line too (a
//! plan restores one near its end to film the count), and how full each side's ground is at the end:
//! its empty territory, its points left neutral (an open border), its prisoners, and its live stones
//! that touch nothing but their own side (a sign of filling its own area), with each move's
//! `owned` estimate when it was played for those (`INNER=1`) and every move's win rate (`TRACE=1`).
//! `cd toys && cargo run --release -p go --example selfplay [-- games level ["<move line to start from>"]]`
use go::engine::{Census, Engine, SLICE};
use go::game::board::{BLACK, EDGE, EMPTY};
use go::game::score::{Count, Owner};
use go::game::{score, Color, Game, Move, Phase, Rules, KOMI};
use std::time::Instant;

const OPENING: [&str; 6] = ["E5", "C4", "G6", "C6", "F3", "D7"];

/// A move as it was played: its number, its point, how surely the playouts gave the point to the mover,
/// and whether a stone of the other side was within two lines.
type Logged = (usize, u16, f32, bool);

fn main() {
    let mut args = std::env::args().skip(1);
    let games: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(3);
    let level: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let from: Option<String> = args.next();
    for k in 0..games {
        let mut g = Game::new(9, Rules::default());
        let start = from.clone().unwrap_or_else(|| OPENING.join(" "));
        for l in start.split_whitespace() {
            g.play(Move::parse(l, 9).expect("move")).expect("legal");
        }
        let laid = g.moves.len();
        let mut e = Engine::new(0x1623_0613 + k);
        e.level = level;
        let t = Instant::now();
        let (slices, log) = play_out(&mut g, &mut e);
        let think = t.elapsed().as_secs_f64();
        let mut c = Census::new(&g.board, 3);
        while !c.run(SLICE) {}
        let dead = c.dead();
        let count = score::count(&g.board, &dead, KOMI);
        println!(
            "{:?}game {k}: {} moves, {slices} slices ({:.1} s thinking), territory {:?}, prisoners {:?}, margin {} ({:?})",
            g.board,
            g.moves.len(),
            think,
            count.territory,
            count.prisoners,
            count.margin(),
            count.winner().map(|c| c == Color::Black)
        );
        fullness(k, &g, &count, &dead, &log);
        println!("line: {}", g.line());
        let after: Vec<String> = g.moves[laid..].iter().map(|m| m.to_line()).collect();
        println!("after the start: {}", after.join(" "));
    }
}

/// Plays the game to its end; the slices thought, and each stone's log.
fn play_out(g: &mut Game, e: &mut Engine) -> (u32, Vec<Logged>) {
    let mut slices = 0u32;
    let mut log = Vec::new();
    while g.phase() == Phase::Playing && g.moves.len() < 300 {
        let m = loop {
            slices += 1;
            if let Some(m) = e.think(g, true, SLICE) {
                break m;
            }
        };
        if std::env::var("TRACE").is_ok() {
            let (n, r) = (g.moves.len(), e.rate());
            println!(
                "  {n} {} {r:.2} prisoners {:?}",
                m.to_line(),
                g.board.prisoners
            );
        }
        if let Move::Play(x, y) = m {
            let p = g.board.at(x as usize, y as usize);
            let me = g.board.to_play;
            let near = g.board.points().any(|q| {
                let (a, b) = g.board.xy(q);
                g.board.get(q) == me.other().cell()
                    && a.abs_diff(x as usize) + b.abs_diff(y as usize) <= 2
            });
            log.push((g.moves.len(), p, e.owned(p, me), near));
        }
        g.play(m).expect("legal");
    }
    (slices, log)
}

/// Prints how full each side's ground is at the end.
fn fullness(k: u64, g: &Game, count: &Count, dead: &[bool], log: &[Logged]) {
    let b = &g.board;
    let (mut empty, mut inner, mut neutral) = ([0u32; 2], [0u32; 2], 0u32);
    for p in b.points() {
        let cell = b.get(p);
        if cell == EMPTY {
            match count.owner[p as usize] {
                Owner::Black => empty[0] += 1,
                Owner::White => empty[1] += 1,
                Owner::None => neutral += 1,
            }
            continue;
        }
        if dead[p as usize] {
            continue;
        }
        let side = usize::from(cell != BLACK);
        let own = [Owner::Black, Owner::White][side];
        // a live stone with nothing of the other side round it: own stones, own territory, the edge
        let lonely = b.around(p).into_iter().all(|q| {
            let n = b.get(q);
            n == EDGE || (n == cell && !dead[q as usize]) || count.owner[q as usize] == own
        });
        if !lonely {
            continue;
        }
        inner[side] += 1;
        if let (Some(l), true) = (
            log.iter().rev().find(|l| l.1 == p),
            std::env::var("INNER").is_ok(),
        ) {
            let (x, y) = b.xy(p);
            let at = Move::Play(x as u8, y as u8).to_line();
            println!(
                "  inner {at} at move {}: owned {:.2}, theirs near {}",
                l.0, l.2, l.3
            );
        }
    }
    let taken = b.prisoners;
    let at_end = [0, 1].map(|s| count.prisoners[s] - taken[s]);
    println!(
        "summary {k}: margin {:+} territory {:?} empty {empty:?} neutral {neutral} prisoners {:?} moves {}",
        count.margin(),
        count.territory,
        count.prisoners,
        g.moves.len()
    );
    println!(
        "fill: live stones {:?}, stones touching only their own side {inner:?}, taken in play {taken:?}, dead at the end {at_end:?}",
        count.alive
    );
    let hopeless = log.iter().filter(|l| l.2 < 0.15).count();
    let own = log.iter().filter(|l| l.2 > 0.9 && !l.3).count();
    let sure = log.iter().filter(|l| l.2 > 0.9).count();
    println!(
        "moves: {} played, {hopeless} where the other side surely ends, {sure} where the mover surely ends ({own} with nothing of theirs within two)",
        log.len()
    );
}
