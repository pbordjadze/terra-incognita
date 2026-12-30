//! Saving: given back what it saved, it saves the same, in every state the table can be in (the toy's own
//! game, a person's, a game played across switches, a game over), and a junk save changes nothing.

use super::{restore, save};
use crate::engine::{Strength, Thinker, SLICE};
use crate::game::board::Side;
use crate::game::{Game, Rules};
use crate::table::{Table, Who};

fn run(tb: &mut Table, from: f64, to: f64) -> f64 {
    let mut t = from;
    while t < to {
        tb.update(t);
        t += 1.0 / 60.0;
    }
    t
}

/// Saves `tb`, gives it back to a fresh table and saves that: the two must be one string.
fn fixed(tb: &Table) -> Table {
    let a = save(tb).expect("saves");
    let mut back = Table::new(Rules::POOL);
    run(&mut back, 0.0, 0.2);
    assert!(restore(&mut back, &a), "given back: {a}");
    let b = save(&back).expect("saves again");
    assert_eq!(a, b);
    // and given back to itself, the same again
    let mut again = Table::new(Rules::POOL);
    assert!(restore(&mut again, &b));
    assert_eq!(save(&again).as_deref(), Some(a.as_str()));
    back
}

fn play(tb: &mut Table, line: &str) {
    let m = tb
        .game
        .from_line(line)
        .unwrap_or_else(|| panic!("{line} legal"));
    assert!(tb.game.play(&m));
}

#[test]
fn the_toys_own_game_saves_the_same() {
    let mut tb = Table::new(Rules::POOL);
    let mut t = run(&mut tb, 0.0, 6.0);
    while tb.showing.is_some() {
        t = run(&mut tb, t, t + 0.05);
    }
    assert!(!tb.game.played.is_empty());
    let back = fixed(&tb);
    assert_eq!(back.game.pos, tb.game.pos);
    assert_eq!(back.piles, tb.piles);
    assert_eq!(back.who, [Who::Toy; 2]);
}

#[test]
fn a_persons_game_saves_the_same_and_plays_on() {
    let mut tb = Table::new(Rules::POOL);
    // (`who` is in the order of `Side::index`: Black's, White's)
    tb.who = [Who::Person, Who::Toy];
    tb.strength = Strength::Club;
    play(&mut tb, "11-15");
    let mut back = fixed(&tb);
    assert_eq!(back.who, [Who::Person, Who::Toy]);
    assert_eq!(back.strength, Strength::Club);
    // the match is on again with the game, and the toy answers for White
    let t = run(&mut back, 0.2, 8.0);
    assert!(back.matched.playing());
    assert_eq!(back.game.played.len(), 2, "by {t}");
}

#[test]
fn a_game_played_across_switches_saves_the_same() {
    let mut tb = Table::new(Rules::POOL);
    play(&mut tb, "11-15");
    play(&mut tb, "22-18");
    // Black must take 15x22; with the jump not forced it steps 10-14 instead
    tb.set_rules(Rules {
        forced: false,
        ..Rules::POOL
    });
    play(&mut tb, "10-14");
    tb.set_rules(Rules::POOL);
    // and at once (no move between) men may not jump back: one change at that ply
    tb.set_rules(Rules {
        men_back: false,
        ..Rules::POOL
    });
    let back = fixed(&tb);
    assert_eq!(back.game.pos, tb.game.pos);
    assert_eq!(back.game.rules, tb.game.rules);
    assert_eq!(back.game.changes.len(), 2);
    // under all of pool's rules from the start it isn't a legal game
    assert!(Game::restore(Rules::POOL, &tb.game.lines()).is_none());
}

#[test]
fn a_switch_turned_back_on_the_same_move_leaves_no_change() {
    let mut g = Game::new(Rules::POOL);
    g.set_rules(Rules {
        flying: false,
        ..Rules::POOL
    });
    g.set_rules(Rules::POOL);
    assert!(g.changes.is_empty());
}

#[test]
fn a_switch_forgets_what_the_toy_was_thinking() {
    let mut tb = Table::new(Rules::POOL);
    tb.update(0.0);
    tb.update(0.02);
    assert!(tb.thinker.thinking() || tb.pending.is_some());
    tb.set_rules(Rules {
        flying: false,
        ..Rules::POOL
    });
    assert!(!tb.thinker.thinking());
    assert!(tb.pending.is_none());
    // and it goes on to play a move legal under the new rules
    let t = run(&mut tb, 0.1, 4.0);
    assert!(!tb.game.played.is_empty(), "by {t}");
}

/// A whole game, the toy against itself at its weakest.
fn finished() -> Game {
    let mut g = Game::new(Rules::POOL);
    let mut th = Thinker::new(3);
    while g.end.is_none() {
        let m = loop {
            if let Some(m) = th.step(&g, Strength::Learner, SLICE) {
                break m;
            }
        };
        assert!(g.play(&m));
    }
    g
}

#[test]
fn a_game_over_saves_the_same_and_a_touch_plays_again_with_the_same_people() {
    let g = finished();
    let mut tb = Table::new(Rules::POOL);
    assert!(tb.restore_game(Rules::POOL, &g.lines()));
    tb.who = [Who::Person, Who::Toy];
    let mut back = fixed(&tb);
    assert_eq!(back.game.end, g.end);
    let t = run(&mut back, 0.2, 3.0);
    // a touch on a cap of the toy's side plays again; it doesn't take the toy's side
    let lay = crate::layout::Layout::new([393.0, 852.0]);
    let black = back.game.pos.pieces[Side::Black.index()];
    let s = (0..32).find(|s| black & (1 << s) != 0).unwrap_or(0);
    let p = lay.square(s);
    back.pointer(
        &lay,
        &toy_kit::PointerEvent {
            id: 9,
            phase: toy_kit::Phase::Down,
            x: p[0],
            y: p[1],
            t,
        },
    );
    run(&mut back, t, t + 0.5);
    assert!(back.game.end.is_none(), "a new game");
    assert!(back.game.played.is_empty());
    assert_eq!(back.who, [Who::Person, Who::Toy]);
}

#[test]
fn junk_changes_nothing() {
    let mut tb = Table::new(Rules::POOL);
    run(&mut tb, 0.0, 4.0);
    let before = save(&tb);
    for junk in [
        "",
        "{}",
        "null",
        r#"{"lines":["11-15","11-15"],"rules":[true,true,true],"who":["Toy","Toy"],"strength":1}"#,
        r#"{"lines":[],"rules":[true,true,true],"who":["Toy","Toy"],"strength":9}"#,
        r#"{"lines":["11-15"],"rules":[true,true,true],"changes":[[5,[false,true,true]]],"who":["Toy","Toy"],"strength":1}"#,
        r#"{"lines":["11-15"],"rules":[true,true,true],"changes":[[1,[false,true,true]],[0,[true,true,true]]],"who":["Toy","Toy"],"strength":1}"#,
    ] {
        assert!(!restore(&mut tb, junk), "{junk}");
        assert_eq!(save(&tb), before);
    }
}
