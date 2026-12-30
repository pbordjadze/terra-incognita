//! What the toy keeps when the app goes away: the rules as switched, the toy's strengths, and the match
//! as its rounds' throws, each a line of text (`game::Throw::to_line`), so the match comes back by being
//! played again (`game::Game::replay`). A round half played is thrown again.

use crate::game::{Game, Outcome, Record, Throw};
use crate::physics::Physics;
use crate::table::Table;
use serde::{Deserialize, Serialize};
use toy_kit::rounds::{Match, Stage};

#[derive(Serialize, Deserialize)]
struct Round {
    seed: u64,
    throws: Vec<String>,
    outcome: Option<Outcome>,
}

#[derive(Serialize, Deserialize)]
struct Saved {
    players: usize,
    rules: Physics,
    keeps: bool,
    levels: Vec<usize>,
    humans: Vec<bool>,
    rounds: Vec<Round>,
    #[serde(rename = "match")]
    m: String,
}

pub fn save(t: &Table) -> Option<String> {
    let s = Saved {
        players: t.seats.len(),
        rules: t.rules,
        keeps: t.keeps,
        levels: t.hands.iter().map(|h| h.level).collect(),
        humans: t.hands.iter().map(|h| h.human).collect(),
        // (the toy's own matches, played by itself, aren't kept)
        rounds: t
            .game
            .rounds
            .iter()
            .filter(|_| !t.alone())
            .map(|r| Round {
                seed: r.seed,
                throws: r.throws.iter().map(|t| t.to_line()).collect(),
                outcome: r.outcome,
            })
            .collect(),
        m: t.m.save(),
    };
    serde_json::to_string(&s).ok()
}

/// The table as it was saved, or as it is if the save doesn't hold together (another table's, junk, a
/// match whose throws don't come out as recorded).
pub fn restore(t: &mut Table, saved: &str) {
    let Ok(s) = serde_json::from_str::<Saved>(saved) else {
        return;
    };
    let n = t.seats.len();
    if s.players != n || s.levels.len() != n || s.humans.len() != n || s.rounds.len() > 200 {
        return;
    }
    let mut records = Vec::with_capacity(s.rounds.len());
    for r in &s.rounds {
        let throws: Option<Vec<Throw>> = r.throws.iter().map(|l| Throw::from_line(l, n)).collect();
        let Some(throws) = throws else { return };
        records.push(Record {
            seed: r.seed,
            throws,
            outcome: r.outcome,
        });
    }
    let Some(game) = Game::replay(n, s.rules, s.keeps, &records) else {
        return;
    };
    let Some(m) = Match::restored(&s.m).filter(|m| m.players() == n) else {
        return;
    };
    let wins = game.wins();
    if m.scores().iter().zip(&wins).any(|(a, b)| a != b) {
        return;
    }
    t.rules = s.rules;
    t.keeps = s.keeps;
    t.game = game;
    for (k, h) in t.hands.iter_mut().enumerate() {
        h.level = s.levels[k].min(crate::ai::LEVELS.len() - 1);
        h.human = s.humans[k];
    }
    let between = matches!(m.stage(), Stage::Ready | Stage::Won { .. });
    t.m = m;
    t.new_round();
    if between {
        for h in &mut t.hands {
            h.human = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_save_comes_back_and_junk_is_refused() {
        let mut t = Table::new([393.0, 852.0], 1);
        t.keeps = false;
        t.hands[1].level = 2;
        let s = save(&t).unwrap();
        let mut u = Table::new([393.0, 852.0], 2);
        restore(&mut u, &s);
        assert!(!u.keeps);
        assert_eq!(u.hands[1].level, 2);
        let mut v = Table::new([393.0, 852.0], 3);
        for junk in [
            "",
            "{}",
            "null",
            "[1,2]",
            &s.replace("\"players\":2", "\"players\":7"),
        ] {
            restore(&mut v, junk);
            assert!(v.keeps);
        }
    }
}
