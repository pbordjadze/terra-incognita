//! The save: the board's size, its moves, the rules each was played by, who plays each side, the match
//! and, once the game has stopped, the stones the players marked dead and whether the count has begun, as
//! one line of JSON; and the table given back from one. Given back what it saved, it saves the same string again
//! (the app goes away and comes back many times, and nothing may drift on the way).

use crate::game::board::{BLACK, CELLS, WHITE};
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
    /// The rules in force from each move on (`Game::ruled`): (moves played, ko, no suicide).
    #[serde(default)]
    ruled: Vec<(usize, bool, bool)>,
    /// Once stopped and the estimate made: the points of the stones marked dead.
    #[serde(default)]
    dead: Option<Vec<u16>>,
    /// Whether the count had begun.
    #[serde(default)]
    counting: bool,
    /// Whether a stopped game had been resumed, its first move still to come (`Table::resumed`).
    #[serde(default)]
    resumed: bool,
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
        ruled: (table.game.ruled.iter())
            .map(|(at, r)| (*at, r.ko, r.no_suicide))
            .collect(),
        dead: table
            .marks()
            .map(|d| (0..d.len() as u16).filter(|&p| d[p as usize]).collect()),
        counting: table.counting().is_some(),
        resumed: table.resumed(),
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
    let ruled: Vec<(usize, Rules)> = (s.ruled.iter())
        .map(|&(at, ko, no_suicide)| (at, Rules { ko, no_suicide }))
        .collect();
    if ruled.len() > MOST_MOVES {
        return false;
    }
    let Some(mut game) = Game::from_moves_line(s.lines, rules, &ruled, &s.moves) else {
        return false;
    };
    if game.rules != rules {
        game.set_rules(rules);
    }
    // the marks name stones on the board, or the save is refused
    let dead = match &s.dead {
        Some(points) if game.phase() == Phase::Stopped => {
            let mut d = vec![false; CELLS];
            for &p in points {
                let stone = (p as usize) < CELLS && [BLACK, WHITE].contains(&game.board.get(p));
                if !stone {
                    return false;
                }
                d[p as usize] = true;
            }
            Some(d)
        }
        _ => None,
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
        // a stopped game comes back to its agreement, with the marks as they were, or to its count
        table.stop();
        if s.resumed {
            table.stage = crate::table::Stage::Play;
        } else if let Some(d) = dead {
            table.restore_marks(d, s.counting);
        }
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
        // the marks agreed, and the count begun, come back as they were
        let stone = t.game.board.at(4, 4);
        let mut marks = vec![false; CELLS];
        marks[stone as usize] = true;
        t.restore_marks(marks.clone(), false);
        fixed(&mut t, &mut m);
        assert_eq!(t.marks(), Some(&marks[..]));
        assert!(t.counting().is_none());
        t.restore_marks(marks.clone(), true);
        fixed(&mut t, &mut m);
        assert!(t.counting().is_some());
        assert_eq!(t.marks(), Some(&marks[..]));
        // a stopped game resumed, its first move to come, comes back resumed
        t.new_game(9);
        t.play(Move::Pass, 0.3);
        t.play(Move::Pass, 0.3);
        t.resume_for(1);
        assert!(t.resumed());
        fixed(&mut t, &mut m);
        assert!(t.resumed());
        // and resumed by the player to move: a pass, the other to move, the passes no longer counted
        t.new_game(9);
        t.play(Move::Pass, 0.3);
        t.play(Move::Pass, 0.3);
        assert_eq!(t.game.phase(), Phase::Stopped);
        let to = t.game.to_play();
        t.resume_for(crate::table::seat(to));
        assert_eq!(t.game.phase(), Phase::Playing);
        assert_eq!(t.game.to_play(), to.other());
        fixed(&mut t, &mut m);
        assert_eq!(t.game.phase(), Phase::Playing);
        // on the other sizes
        for lines in [13, 19] {
            t.new_game(lines);
            t.play(Move::Play(3, 3), 0.5);
            fixed(&mut t, &mut m);
        }
    }

    #[test]
    fn a_move_only_a_switched_rule_allowed_still_comes_back() {
        // a ko retaken at once with the ko rule off, then the rule turned back on
        let (mut t, mut m) = table();
        t.game.set_rules(Rules {
            ko: false,
            no_suicide: true,
        });
        for l in ["D5", "F6", "E6", "F4", "E4", "G5", "pass", "E5", "F5", "E5"] {
            assert!(t.play(Move::parse(l, 9).expect("move"), 0.5), "{l}");
        }
        t.game.set_rules(Rules::default());
        let line = t.game.line();
        assert!(
            Game::from_moves_line(9, Rules::default(), &[], &line).is_none(),
            "the retake is illegal under the ko rule"
        );
        fixed(&mut t, &mut m);
        assert_eq!(t.game.moves.len(), 10);
        assert_eq!(t.game.rules, Rules::default());
    }

    #[test]
    fn past_the_most_moves_the_computer_passes() {
        let (mut t, _) = table();
        t.demo = true;
        t.sides = [Side::Engine(0), Side::Engine(0)];
        t.game.moves = vec![Move::Pass; MOST_MOVES];
        for _ in 0..60 * 20 {
            t.step(1.0 / 60.0);
            if t.game.phase() == Phase::Stopped {
                break;
            }
        }
        assert_eq!(t.game.phase(), Phase::Stopped, "it never passed");
        assert!(t.game.moves[MOST_MOVES..].iter().all(|m| *m == Move::Pass));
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
            good.replace("\"ruled\":[[0,true,true]]", "\"ruled\":[[3,true,true]]"),
            good.replace("\"dead\":null", "\"dead\":[9999]"),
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
