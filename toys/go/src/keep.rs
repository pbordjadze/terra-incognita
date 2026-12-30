//! The save: the board's size, its moves, who plays each side, the rules and the match, as one line of
//! JSON; and the table given back from one. Given back what it saved, it saves the same string again
//! (the app goes away and comes back many times, and nothing may drift on the way).

use crate::game::{Game, Phase, Rules, MOST_MOVES};
use crate::layout::Layout;
use crate::table::{Side, Table};
use toy_kit::rounds::Match;

#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    lines: usize,
    moves: String,
    sides: [Side; 2],
    ko: bool,
    no_suicide: bool,
    komi: bool,
    demo: bool,
    play: String,
}

/// The table and its match as a save.
pub fn save(table: &Table, play: &Match) -> Option<String> {
    let r = table.game.rules;
    serde_json::to_string(&Saved {
        lines: table.game.size(),
        moves: table.game.line(),
        sides: table.sides,
        ko: r.ko,
        no_suicide: r.no_suicide,
        komi: table.komi,
        demo: table.demo,
        play: play.save(),
    })
    .ok()
}

/// Gives the table and its match back from a save, on a screen of `size` points; a save that isn't
/// whole (a junk string, an illegal move, a size that isn't a board's) changes nothing, and false.
pub fn restore(table: &mut Table, play: &mut Match, size: [f64; 2], saved: &str) -> bool {
    let Ok(s) = serde_json::from_str::<Saved>(saved) else {
        return false;
    };
    if ![9, 13, 19].contains(&s.lines) || s.moves.len() > 8 * MOST_MOVES {
        return false;
    }
    let rules = Rules {
        ko: s.ko,
        no_suicide: s.no_suicide,
    };
    let Some(game) = Game::from_moves_line(s.lines, rules, &s.moves) else {
        return false;
    };
    // a match that isn't whole is refused with the rest, so the save stays one thing
    let m = if s.play.is_empty() {
        None
    } else {
        match Match::restored(&s.play) {
            Some(m) => Some(m),
            None => return false,
        }
    };
    let sides = s.sides.map(|x| match x {
        Side::Engine(l) => Side::Engine(l.min(2)),
        p => p,
    });
    table.at = Layout::new(size, s.lines);
    table.new_game(s.lines);
    table.game = game;
    table.sides = sides;
    table.komi = s.komi;
    table.demo = s.demo;
    if let Some(m) = m {
        *play = m;
    }
    if table.game.phase() == Phase::Stopped {
        // a stopped game comes back to its agreement
        table.stop();
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Move;
    use crate::toy::match_rules;

    const SIZE: [f64; 2] = [390.0, 844.0];

    fn table() -> (Table, Match) {
        (
            Table::new(Layout::new(SIZE, 9), 7),
            Match::new(match_rules()),
        )
    }

    /// save -> restore -> save is the same string.
    fn fixed(t: &mut Table, m: &mut Match) {
        let s = save(t, m).expect("saves");
        assert!(restore(t, m, SIZE, &s), "its own save is refused: {s}");
        let again = save(t, m).expect("saves");
        assert_eq!(s, again);
    }

    #[test]
    fn what_it_saves_comes_back_the_same() {
        let (mut t, mut m) = table();
        fixed(&mut t, &mut m);
        for l in ["E5", "C4", "G6", "pass", "C6"] {
            t.play(Move::parse(l, 9).expect("move"), 0.5);
            fixed(&mut t, &mut m);
        }
        // a person's game, a match under way, the rules switched
        t.demo = false;
        t.sides = [Side::Person, Side::Engine(2)];
        m.touch(0.0);
        m.update(3.25);
        t.komi = false;
        t.game.set_rules(Rules {
            ko: false,
            no_suicide: true,
        });
        fixed(&mut t, &mut m);
        // a stopped game (two passes) comes back to its agreement and saves the same
        t.play(Move::Pass, 0.3);
        t.play(Move::Pass, 0.3);
        assert_eq!(t.game.phase(), Phase::Stopped);
        fixed(&mut t, &mut m);
        // on the other sizes
        for lines in [13, 19] {
            t.new_game(lines);
            t.play(Move::Play(3, 3), 0.5);
            fixed(&mut t, &mut m);
        }
    }

    #[test]
    fn junk_changes_nothing_and_what_follows_is_still_fixed() {
        let (mut t, mut m) = table();
        t.play(Move::Play(4, 4), 0.5);
        m.touch(0.0);
        let good = save(&t, &m).expect("saves");
        let cut = good.len() / 2;
        let junks = [
            good[..cut].to_string(),
            "{}".into(),
            "null".into(),
            "[]".into(),
            good.replace(|c: char| c.is_ascii_digit(), "9"),
            good.replace(|c: char| c.is_ascii_digit(), "0"),
            good.replace("E5", "Z5"),
        ];
        for j in junks {
            let before = save(&t, &m).expect("saves");
            let took = restore(&mut t, &mut m, SIZE, &j);
            if !took {
                assert_eq!(
                    before,
                    save(&t, &m).expect("saves"),
                    "refused junk changed it: {j}"
                );
            }
            fixed(&mut t, &mut m);
        }
    }
}
