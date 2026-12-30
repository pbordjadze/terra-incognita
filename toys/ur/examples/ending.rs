//! A game played to near its end, as a save the plans restore (`plans/end.json`): both players with six
//! pieces home, the last ones a throw or two from off, so a plan films the game's end within seconds.
//!
//!     cd toys && cargo run --release -p ur --example ending
use toy_kit::rounds::{Match, Play, Rules as MatchRules};
use ur::game::{Game, Move, Rules, HOME};

fn main() {
    for seed in 1..10_000u64 {
        let mut s = seed;
        let mut g = Game::new(Rules::default());
        let mut found = false;
        while !g.over() {
            s = s
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let throw = ((s >> 33) as u32 & 15).count_ones() as u8;
            let moves = g.pos.moves(&g.rules, throw);
            // the furthest piece on: a race to the end
            let m = moves.as_slice().last().copied();
            let _ = g.play(Move { throw, from: m });
            let p = &g.pos;
            let near = |side: usize| (11..HOME).any(|sq| p.has(side, sq));
            if p.home == [6, 6] && near(0) && near(1) && p.turn == 0 && !g.over() {
                found = true;
                break;
            }
        }
        if !found {
            continue;
        }
        let round = Match::new(MatchRules {
            players: 2,
            play: Play::Turns,
            first_to: 1,
            countdown: 0.0,
            point_pause: 1.0,
            won_pause: 2.5,
        })
        .save();
        let save = serde_json::json!({
            "record": g.to_lines(),
            "human": [false, false],
            "strength": [1, 1],
            "round": round,
        });
        println!(
            "{}",
            serde_json::to_string(&save.to_string()).unwrap_or_default()
        );
        return;
    }
}
