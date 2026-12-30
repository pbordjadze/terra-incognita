//! The game kept and given back: the rules, who sits where, the score and the game's own lines (the turn
//! being played with its throw and steps so far). Anything that doesn't check out is left as it was.

use crate::dice::Die;
use crate::engine::Strength;
use crate::game::{Game, Move, Phase, Rules};
use crate::men::Men;
use crate::{Nardi, Show};

impl Nardi {
    /// The game kept: the rules, who sits where, the score and the game's own lines (the turn being
    /// played with its throw and steps so far).
    pub(crate) fn saved(&self) -> String {
        let turn = self.game.turn.as_ref().map(|t| {
            Move::Turn {
                dice: t.dice,
                steps: t.steps.iter().map(|s| (s.from, s.to)).collect(),
            }
            .to_line()
        });
        serde_json::json!({
            "v": 1,
            "rules": self.game.rules,
            "next": self.rules,
            "strength": self.strength.index(),
            "humans": self.humans,
            "points": self.points,
            "lines": self.game.to_lines(),
            "turn": turn,
        })
        .to_string()
    }

    /// A kept game given back; anything that doesn't check out is left as it was.
    pub(crate) fn restore_from(&mut self, saved: &str) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(saved) else {
            return;
        };
        let Some(rules) = v
            .get("rules")
            .and_then(|r| serde_json::from_value::<Rules>(r.clone()).ok())
        else {
            return;
        };
        let lines: Vec<String> = v
            .get("lines")
            .and_then(|l| serde_json::from_value(l.clone()).ok())
            .unwrap_or_default();
        let Some(mut g) = Game::from_lines(rules, &lines) else {
            return;
        };
        if let Some(line) = v.get("turn").and_then(|t| t.as_str()) {
            if !resume(&mut g, line) {
                return;
            }
        }
        if let Some(n) = v
            .get("next")
            .and_then(|r| serde_json::from_value::<Rules>(r.clone()).ok())
        {
            self.rules = n;
        }
        if let Some(s) = v.get("strength").and_then(|s| s.as_u64()) {
            self.strength = Strength::from_index(s.min(2) as u8);
        }
        if let Some(h) = v
            .get("humans")
            .and_then(|h| serde_json::from_value::<[bool; 2]>(h.clone()).ok())
        {
            self.humans = h;
        }
        if let Some(p) = v
            .get("points")
            .and_then(|p| serde_json::from_value::<[u32; 2]>(p.clone()).ok())
        {
            self.points = [p[0].min(9999), p[1].min(9999)];
        }
        self.game = g;
        self.men = Men::from_position(&self.game.pos);
        self.flights.clear();
        self.think = None;
        self.plan.clear();
        self.held = None;
        self.chosen = None;
        self.throwing = None;
        self.fold = 0.0;
        self.boxed_dirty = true;
        let dice = self.game.turn.as_ref().map(|t| t.dice);
        self.show = match self.game.phase {
            Phase::Opening => Show::Opening {
                at: self.t + 0.3,
                thrown: false,
            },
            Phase::Roll => Show::Wait { at: self.t },
            Phase::Moving => Show::Play { at: self.t },
            Phase::Over { .. } => Show::End {
                at: self.t,
                shut: false,
            },
        };
        let s = self.game.side;
        for k in 0..2 {
            let value = dice.map(|d| d[k]).unwrap_or(self.dice[k].value);
            self.dice[k] = Die::at_rest(self.table.dice_rest(s, k), value, 0.3 * k as f64 - 0.1);
        }
        self.mark_used();
        if self.game.phase == Phase::Moving {
            self.start_thinking();
        }
        self.dirty = true;
    }
}

/// The turn being played when the game was kept: its throw and the steps made.
fn resume(g: &mut Game, line: &str) -> bool {
    let Some(Move::Turn { dice, steps }) = Move::parse(line) else {
        return false;
    };
    let ok = match g.phase {
        Phase::Roll => g.roll(dice),
        Phase::Moving => g.turn.as_ref().is_some_and(|t| t.dice == dice),
        _ => false,
    };
    ok && steps.iter().all(|&(f, to)| match g.find(f, to) {
        Some(s) => g.step(s),
        None => false,
    })
}
