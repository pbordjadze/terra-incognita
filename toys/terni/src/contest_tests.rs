use super::*;
use crate::rules::{Board, Game};

fn run(c: &mut Contest, from: f64, to: f64) -> f64 {
    let mut t = from;
    while t < to {
        t += 1.0 / 60.0;
        c.update(t);
    }
    t
}

#[test]
fn the_little_players_play_each_other_untouched() {
    let mut c = Contest::new(Variant::default(), 3);
    run(&mut c, 0.0, 30.0);
    let games = c
        .out
        .iter()
        .filter(|h| matches!(h, Happen::Ended { .. }))
        .count();
    assert!(games >= 3, "{games} games in 30 s");
    assert_eq!(c.m.stage(), Stage::Ready);
}

#[test]
fn a_touch_sits_a_person_and_starts_the_match() {
    let mut c = Contest::new(Variant::default(), 5);
    run(&mut c, 0.0, 1.0);
    assert!(!c.touch(1.0, Some(0), true));
    assert_eq!(c.humans, [true, false]);
    let t = run(&mut c, 1.0, 2.5);
    assert!(c.m.playing());
    assert!(c.game.cells.iter().all(|&x| x == 0) || !c.humans[c.seat_of(1)]);
    // the person plays when it is their turn; the toy answers
    let mut t = t;
    for _ in 0..400 {
        if c.persons_turn() {
            let m = c.game.moves()[0];
            assert!(c.person(m, t));
        }
        t = run(&mut c, t, t + 0.1);
    }
    assert!(c
        .out
        .iter()
        .any(|h| matches!(h, Happen::Round(Event::Won(_)))));
}

#[test]
fn an_idle_person_never_wins() {
    let mut c = Contest::new(Variant::default(), 9);
    c.touch(0.5, Some(0), true);
    let t = run(&mut c, 0.5, 200.0);
    assert!(t > 0.0);
    assert_eq!(c.m.scores()[0], 0);
    // the board went back to the little players
    assert!(!c.humans[0] || c.m.stage() != Stage::Ready);
}

#[test]
fn an_idle_persons_stand_in_loses_more_than_it_wins() {
    let (mut mine, mut toys) = (0, 0);
    for seed in 1..=12 {
        let mut c = Contest::new(Variant::default(), seed);
        c.touch(0.5, Some(0), true);
        let mut t = 0.5;
        while t < 240.0 && c.humans[0] {
            t = run(&mut c, t, t + 1.0);
            for h in c.out.drain(..) {
                match h {
                    Happen::Round(Event::Point(Outcome::Seat(0))) => mine += 1,
                    Happen::Round(Event::Point(Outcome::Seat(1))) => toys += 1,
                    _ => {}
                }
            }
        }
    }
    assert!(
        toys > 2 * mine,
        "the idle seat won {mine} rounds, the toy {toys}"
    );
}

#[test]
fn a_finger_off_the_board_takes_the_toys_seat() {
    let mut c = Contest::new(Variant::default(), 2);
    c.touch(0.5, Some(0), true);
    run(&mut c, 0.5, 2.0);
    c.touch(2.0, Some(1), true);
    assert_eq!(
        c.humans,
        [true, false],
        "a touch on the board doesn't take a seat"
    );
    c.touch(2.1, Some(1), false);
    assert_eq!(c.humans, [true, true]);
}

#[test]
fn switching_the_rules_starts_the_game_again() {
    let mut c = Contest::new(Variant::default(), 4);
    run(&mut c, 0.0, 5.0);
    let v = Variant {
        board: Board::Wheel,
        moving: true,
        misere: false,
    };
    c.set_variant(v, 5.0);
    assert_eq!(c.game, Game::new(v));
}

#[test]
fn a_save_comes_back_and_garbage_does_not() {
    let mut c = Contest::new(Variant::default(), 4);
    c.touch(0.5, Some(1), true);
    run(&mut c, 0.5, 6.0);
    let s = c.save();
    let r = Contest::restored(&s, 0.0).expect("restores");
    assert_eq!(r.game, c.game);
    assert_eq!(r.humans, c.humans);
    assert!(Contest::restored("{\"m\": 3}", 0.0).is_none());
    assert!(Contest::restored(&s.replace("\"to_move\":", "\"to_move\":7,\"x\":"), 0.0).is_none());
}
