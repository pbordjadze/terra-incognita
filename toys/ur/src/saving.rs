//! What the toy keeps between visits: the game's record (its rules and every move, each checked again on
//! the way back in), who sits at each end, the toy's strengths and the match. A save restored and saved
//! again is the same text, so a restore never drifts.

use crate::engine::Strength;
use crate::game::Game;
use crate::layout::Layout;
use crate::pieces::Pieces;
use crate::table::{Phase, Table};
use toy_kit::rounds::Match;

#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    record: String,
    human: [bool; 2],
    strength: [usize; 2],
    round: String,
}

/// The table and the match as text.
pub fn save(table: &Table, round: &Match) -> Option<String> {
    let s = Saved {
        record: table.game.to_lines(),
        human: table.human,
        strength: [table.strength[0].index(), table.strength[1].index()],
        round: round.save(),
    };
    serde_json::to_string(&s).ok()
}

/// The table set as `text` left it, at time `t`, and its match; None (the table untouched) if any of it
/// is junk or an illegal move.
pub fn restore(table: &mut Table, l: &Layout, t: f64, text: &str) -> Option<Match> {
    let s = serde_json::from_str::<Saved>(text).ok()?;
    let game = Game::from_lines(&s.record)?;
    let round = Match::restored(&s.round)?;
    table.game = game;
    table.pieces = Pieces::from_pos(&table.game.pos, l);
    table.human = s.human;
    table.strength = s.strength.map(Strength::from_index);
    table.travel = None;
    table.forget_thinking();
    table.phase = if table.game.over() {
        Phase::Over { since: t }
    } else {
        Phase::Throw { since: t }
    };
    table.relay(l);
    // the strips as the record left them, each end's player sitting or gone
    let pitch = l.pitch();
    for p in 0..2 {
        let sl = &mut table.seals;
        sl.roll[p] = table.game.pos.home[p] as f64 * pitch;
        sl.tag[p] = if table.human[p] { 0.0 } else { 1.0 };
    }
    Some(round)
}

#[cfg(test)]
#[path = "saving_tests.rs"]
mod tests;
