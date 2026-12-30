//! The table without pictures: a finger lifts and sets down discs, the toy answers, the discs settle.

use super::*;

fn table() -> (Layout, Play) {
    let lay = Layout::new([390.0, 844.0]);
    let play = Play::new(&lay);
    (lay, play)
}

fn run(p: &mut Play, lay: &Layout, from: f64, to: f64) {
    let mut t = from;
    while t < to {
        t += 1.0 / 60.0;
        p.update(lay, t, 1.0 / 60.0);
    }
}

fn point(name: &str) -> usize {
    let b = name.as_bytes();
    (b[1] - b'0') as usize * 9 + (b[0] - b'a') as usize
}

fn drag(p: &mut Play, lay: &Layout, a: &str, b: &str, t: f64) {
    let (pa, pb) = (lay.point(point(a)), lay.point(point(b)));
    p.down(lay, 7, pa, Side::Red, t);
    for k in 1..=10 {
        let u = k as f64 / 10.0;
        p.follow(
            lay,
            7,
            [pa[0] + (pb[0] - pa[0]) * u, pa[1] + (pb[1] - pa[1]) * u],
        );
    }
    p.up(lay, 7, false);
}

#[test]
fn a_touch_takes_a_side_and_a_drag_moves_a_disc() {
    let (lay, mut p) = table();
    run(&mut p, &lay, 0.0, 0.5);
    p.down(&lay, 1, lay.strip(Side::Red, 0.5, 20.0), Side::Red, 0.5);
    p.up(&lay, 1, false);
    assert_eq!(p.who, [Who::Person, Who::Toy]);
    run(&mut p, &lay, 0.5, 2.0);
    drag(&mut p, &lay, "h2", "e2", 2.0);
    assert_eq!(p.game.lines(), "h2e2");
    run(&mut p, &lay, 2.0, 2.6);
    let i = p.discs.on(point("e2")).expect("the cannon is on e2");
    let d = p.discs.d[i];
    assert_eq!(d.home, Home::Point(point("e2") as u8));
    assert!(d.lift < 0.05, "it settles onto the cloth: {}", d.lift);
    // the toy answers within a few seconds
    run(&mut p, &lay, 2.6, 8.0);
    assert_eq!(p.game.plies.len(), 2, "{}", p.game.lines());
}

#[test]
fn an_illegal_drop_slides_back() {
    let (lay, mut p) = table();
    p.down(&lay, 1, lay.strip(Side::Red, 0.5, 20.0), Side::Red, 0.1);
    p.up(&lay, 1, false);
    run(&mut p, &lay, 0.1, 1.5);
    drag(&mut p, &lay, "b0", "b5", 1.5);
    assert_eq!(p.game.lines(), "");
    run(&mut p, &lay, 1.5, 2.5);
    let i = p.discs.on(point("b0")).expect("still on b0");
    let d = p.discs.d[i];
    let at = lay.point(point("b0"));
    assert!((d.pos[0] - at[0]).hypot(d.pos[1] - at[1]) < 1.0);
}

#[test]
fn a_tap_lifts_and_a_tap_sets_down() {
    let (lay, mut p) = table();
    p.down(&lay, 1, lay.strip(Side::Red, 0.5, 20.0), Side::Red, 0.1);
    p.up(&lay, 1, false);
    run(&mut p, &lay, 0.1, 1.5);
    p.down(&lay, 2, lay.point(point("b0")), Side::Red, 1.5);
    p.up(&lay, 2, false);
    assert!(p.lifted.is_some());
    p.down(&lay, 3, lay.point(point("c2")), Side::Red, 1.8);
    p.up(&lay, 3, false);
    assert_eq!(p.game.lines(), "b0c2");
}

#[test]
fn left_alone_it_plays_itself() {
    let (lay, mut p) = table();
    run(&mut p, &lay, 0.0, 12.0);
    assert!(p.game.plies.len() >= 3, "{}", p.game.lines());
    assert!(p.self_play());
}

#[test]
fn a_second_person_takes_the_toys_side_by_moving_its_disc() {
    let (lay, mut p) = table();
    p.down(&lay, 1, lay.strip(Side::Red, 0.5, 20.0), Side::Red, 0.1);
    p.up(&lay, 1, false);
    run(&mut p, &lay, 0.1, 1.0);
    drag(&mut p, &lay, "h2", "e2", 1.0);
    // Black's turn: before its hand moves, a finger plays Black's horse
    p.down(&lay, 9, lay.point(point("b9")), Side::Black, 1.05);
    let c7 = lay.point(point("c7"));
    p.follow(&lay, 9, [c7[0], c7[1] + 3.0]);
    p.up(&lay, 9, false);
    assert_eq!(p.who, [Who::Person, Who::Person]);
    assert_eq!(p.game.lines(), "h2e2 b9c7");
}

#[test]
fn playing_itself_it_moves_every_second_or_two_even_at_a_films_frame_rate() {
    let (lay, mut p) = table();
    let dt = 1.0 / 24.0;
    let mut t = 0.0;
    while t < 12.0 {
        t += dt;
        p.update(&lay, t, dt);
    }
    let n = p.game.plies.len();
    assert!(
        (6..=12).contains(&n),
        "{n} moves in 12 s: {}",
        p.game.lines()
    );
}

#[test]
fn a_touch_after_the_end_plays_again() {
    let (lay, mut p) = table();
    p.who = [Who::Person, Who::Person];
    // an end set directly (the game's own tests cover how one comes about)
    p.game.end = Some(End::Mate { winner: Side::Red });
    p.finished(End::Mate { winner: Side::Red });
    let e = p.ended_at().expect("ended");
    p.down(&lay, 1, lay.point(4), Side::Red, e + 0.3);
    assert!(p.game.end.is_some(), "a touch at once is part of the end");
    p.down(&lay, 1, lay.point(4), Side::Red, e + 1.5);
    assert!(
        p.game.end.is_none() && p.game.plies.is_empty(),
        "a new game"
    );
    assert_eq!(p.who, [Who::Person, Who::Person], "the same seats");
}

#[test]
fn a_mate_has_its_beat_the_general_falls_once_the_lamp_flares_the_winners_hand_lifts() {
    let (lay, mut p) = table();
    p.who = [Who::Toy, Who::Person];
    run(&mut p, &lay, 0.0, 0.2);
    p.game.end = Some(End::Mate { winner: Side::Red });
    p.finished(End::Mate { winner: Side::Red });
    p.cues.clear();
    let e = p.ended_at().expect("ended");
    run(&mut p, &lay, e, e + 0.6);
    assert!(p.flare() > 0.5, "the lamp flares: {}", p.flare());
    assert!(
        !p.cues.iter().any(|c| matches!(c, Cue::Fall { .. })),
        "not down yet"
    );
    run(&mut p, &lay, e + 0.6, e + 2.0);
    let falls = p
        .cues
        .iter()
        .filter(|c| matches!(c, Cue::Fall { .. }))
        .count();
    assert_eq!(falls, 1, "the beaten general lands once, with a sound");
    assert!(
        p.hands[0].cheer > 0.9,
        "Red's hand lifted: {}",
        p.hands[0].cheer
    );
    assert!(p.hands[1].cheer < 1e-3, "Black's not");
    run(&mut p, &lay, e + 2.0, e + 4.0);
    assert!(p.flare() < 0.3, "and the flare dies back: {}", p.flare());
}

#[test]
fn restored_after_a_capture_every_disc_is_still_there_for_the_next_game() {
    let lay = Layout::new([390.0, 844.0]);
    let g = Game::from_lines(Laws::default(), "h2h9").expect("the cannon takes the horse");
    let mut d = Discs::new(&g.pos, &lay);
    assert_eq!(d.d.len(), 32);
    assert_eq!(d.at.iter().filter(|a| a.is_some()).count(), 31);
    assert_eq!(d.taken[Side::Red.index()], 1);
    d.reset(&crate::game::Position::start());
    assert_eq!(d.at.iter().filter(|a| a.is_some()).count(), 32);
    assert_eq!(d.taken, [0, 0]);
}

#[test]
fn a_restored_game_that_was_over_plays_again() {
    let (lay, mut p) = table();
    run(&mut p, &lay, 0.0, 0.5);
    // a save taken after a mate (the end set by hand here)
    p.game.end = Some(End::Mate { winner: Side::Red });
    p.restored();
    assert!(p.ended_at().is_some());
    run(&mut p, &lay, 0.5, 12.0);
    assert!(p.game.end.is_none(), "left playing itself, it starts again");
}
