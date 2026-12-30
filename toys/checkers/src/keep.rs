//! What is kept when the app goes away, on the table alone (no screen): the game's moves, the rules it began
//! under and each switch made during it, who plays which side, the toy's strength. Given back what it saved,
//! it saves the same; a save that isn't a whole, legal game changes nothing.
//!
//! The match isn't kept: it follows from the game and who plays. A game given back with a person in it
//! starts its match again on the side to move; one given back over waits for a touch to play again.

use crate::engine::Strength;
use crate::game::{self, Rules};
use crate::table::{Table, Who};

/// A switch's rules as the info sheet orders them.
pub fn on_of(r: Rules) -> [bool; 3] {
    [r.forced, r.flying, r.men_back]
}

pub fn rules_of(on: [bool; 3]) -> Rules {
    Rules {
        forced: on[0],
        flying: on[1],
        men_back: on[2],
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    lines: Vec<String>,
    /// The rules the game began under.
    rules: [bool; 3],
    /// Each switch: the plies played when it was made, and the rules from then.
    #[serde(default)]
    changes: Vec<(usize, [bool; 3])>,
    who: [Who; 2],
    strength: usize,
}

pub fn save(tb: &Table) -> Option<String> {
    let s = Saved {
        lines: tb.game.lines(),
        rules: on_of(tb.game.first),
        changes: tb
            .game
            .changes
            .iter()
            .map(|&(p, r)| (p, on_of(r)))
            .collect(),
        who: tb.who,
        strength: tb.strength.index(),
    };
    serde_json::to_string(&s).ok()
}

/// True if it was given back.
pub fn restore(tb: &mut Table, saved: &str) -> bool {
    let Ok(s) = serde_json::from_str::<Saved>(saved) else {
        return false;
    };
    if s.lines.len() > game::MOST_MOVES || s.strength > 2 {
        return false;
    }
    let changes: Vec<(usize, Rules)> = s.changes.iter().map(|&(p, r)| (p, rules_of(r))).collect();
    if !tb.restore_switched(rules_of(s.rules), &s.lines, &changes) {
        return false;
    }
    tb.who = s.who;
    tb.strength = Strength::from_index(s.strength);
    tb.matched.restart();
    if tb.anyone() && tb.game.end.is_none() {
        let t = tb.t;
        tb.matched.touch(t);
    }
    true
}

#[cfg(test)]
#[path = "keep_tests.rs"]
mod tests;
