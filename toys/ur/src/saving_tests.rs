use super::*;
use crate::game::Rules;
use toy_kit::rounds::Outcome;
use toy_kit::seats::Edge;

const DT: f64 = 1.0 / 60.0;

fn layout() -> Layout {
    Layout::new([390.0, 844.0], Edge::Bottom)
}

/// A table played on by itself for `secs` seconds, from `t`; the time it reached.
fn play(tb: &mut Table, l: &Layout, mut t: f64, secs: f64) -> f64 {
    let end = t + secs;
    while t < end && !tb.game.over() {
        tb.update(l, t, DT);
        t += DT;
    }
    t
}

/// Saved, restored into a fresh table and saved again: the same text, the same game.
fn round_trip(tb: &Table, round: &Match) -> Table {
    let l = layout();
    let first = save(tb, round).expect("saves");
    let mut back = Table::new(&l, Rules::default(), 99);
    let r = restore(&mut back, &l, 3.0, &first).expect("restores");
    let again = save(&back, &r).expect("saves again");
    assert_eq!(
        first, again,
        "a save restored and saved again is the same text"
    );
    assert_eq!(back.game.rules, tb.game.rules);
    assert_eq!(back.game.to_lines(), tb.game.to_lines());
    assert_eq!(back.human, tb.human);
    assert_eq!(back.strength, tb.strength);
    back
}

#[test]
fn a_save_is_a_fixed_point_mid_game() {
    let l = layout();
    let mut tb = Table::new(&l, Rules::default(), 3);
    tb.human = [true, false];
    tb.strength[1] = Strength::from_index(2);
    play(&mut tb, &l, 0.0, 30.0);
    round_trip(&tb, &Match::new(crate::match_rules()));
}

#[test]
fn switched_rules_come_back_switched() {
    let l = layout();
    let mut tb = Table::new(&l, Rules::default(), 4);
    let t = play(&mut tb, &l, 0.0, 12.0);
    let mut r = tb.game.rules;
    r.exact = !r.exact;
    r.safe = !r.safe;
    tb.set_rules(r);
    let t = play(&mut tb, &l, t, 8.0);
    r.again = !r.again;
    tb.set_rules(r);
    play(&mut tb, &l, t, 4.0);
    let back = round_trip(&tb, &Match::new(crate::match_rules()));
    assert_eq!(back.game.rules, r);
    assert_ne!(back.game.rules, Rules::default());
}

#[test]
fn a_finished_game_comes_back_finished() {
    let l = layout();
    let mut tb = Table::new(&l, Rules::default(), 5);
    play(&mut tb, &l, 0.0, 900.0);
    assert!(tb.game.over());
    let w = tb.game.pos.winner().expect("a winner");
    let mut round = Match::new(crate::match_rules());
    round.update(0.0);
    round.point(Outcome::Seat(w as usize));
    round.update(0.1);
    let mut back = round_trip(&tb, &round);
    assert!(matches!(back.phase, Phase::Over { .. }));
    assert_eq!(back.game.pos.winner(), Some(w));
    assert_eq!(back.game.pos.home[w as usize], 7);
    // the winner's strip is fired and stays so; the game doesn't play on
    let len = back.game.record.len();
    for k in 0..300 {
        back.update(&l, 3.0 + k as f64 * DT, DT);
    }
    assert!(back.seals.fired[w as usize] > 0.9);
    assert_eq!(back.game.record.len(), len);
}

#[test]
fn junk_leaves_the_table_as_it_was() {
    let l = layout();
    let mut tb = Table::new(&l, Rules::default(), 6);
    play(&mut tb, &l, 0.0, 10.0);
    let before = tb.game.to_lines();
    for junk in [
        "",
        "{}",
        "null",
        r#"{"record":"rules 111\nzz","human":[true,false],"strength":[0,0],"round":""}"#,
        r#"{"record":"rules 111\n","human":[true,false],"strength":[0,0],"round":"junk"}"#,
    ] {
        assert!(restore(&mut tb, &l, 1.0, junk).is_none(), "{junk}");
        assert_eq!(tb.game.to_lines(), before);
    }
}

#[test]
fn switching_rules_while_a_throw_waits_never_sticks_the_game() {
    // the rules flipped about every half second, whatever the table is doing: a throw waiting for a move
    // always has one, the toy moves on, and the game ends
    let l = layout();
    let mut tb = Table::new(&l, Rules::default(), 7);
    let (mut t, mut k, mut last) = (0.0, 0u32, (0usize, 0.0));
    while !tb.game.over() && t < 1200.0 {
        tb.update(&l, t, DT);
        t += DT;
        k += 1;
        if k % 31 == 0 {
            let mut r = tb.game.rules;
            match (k / 31) % 3 {
                0 => r.exact = !r.exact,
                1 => r.safe = !r.safe,
                _ => r.again = !r.again,
            }
            tb.set_rules(r);
        }
        if let Some(throw) = tb.waiting_throw() {
            assert!(
                !tb.game.pos.moves(&tb.game.rules, throw).is_empty(),
                "waiting with no move"
            );
        }
        if tb.game.record.len() != last.0 {
            last = (tb.game.record.len(), t);
        }
        assert!(t - last.1 < 20.0, "stuck in {:?} at {t}", tb.phase);
    }
    assert!(tb.game.over());
}
