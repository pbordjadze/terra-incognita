use super::*;
use crate::game::Record;

fn ev(id: u64, phase: Phase, p: [f64; 2], t: f64) -> PointerEvent {
    PointerEvent {
        id,
        phase,
        x: p[0],
        y: p[1],
        t,
    }
}

#[test]
fn a_tap_on_a_toys_hand_is_its_strength_and_circling_there_sits_down() {
    let mut t = Table::new([393.0, 852.0], 1);
    let h = t.places[0].hand;
    let before = t.hands[0].level;
    t.pointer(ev(1, Phase::Down, h, 0.0));
    t.pointer(ev(1, Phase::Up, h, 0.1));
    assert_ne!(t.hands[0].level, before, "a tap changes the strength");
    assert!(matches!(t.m.stage(), Stage::Ready));
    t.pointer(ev(2, Phase::Down, h, 1.0));
    t.pointer(ev(2, Phase::Move, [h[0] + 20.0, h[1]], 1.05));
    assert!(t.hands[0].human, "circling from the hand takes the seat");
    assert!(!matches!(t.m.stage(), Stage::Ready));
    assert!(t.hands[0].finger.as_ref().is_some_and(|f| f.id == 2));
}

#[test]
fn a_second_finger_in_the_seat_leaves_the_winding_one_alone() {
    let mut h = Hand::new(0);
    h.down(1, 0.0, [200.0, 700.0]);
    h.down(2, 0.1, [120.0, 760.0]);
    assert!(h.finger.as_ref().is_some_and(|f| f.id == 1));
    let place = Table::new([393.0, 852.0], 1).places[0];
    assert!(h.up(2, 0.2, &place, 0, 0.0).is_none());
    assert!(h.finger.as_ref().is_some_and(|f| f.id == 1));
}

#[test]
fn a_touch_too_soon_after_a_match_won_leaves_its_ending() {
    let mut t = Table::new([393.0, 852.0], 1);
    let won = r#"{"rules":{"players":2,"play":"Against","first_to":3,"countdown":3.0,"point_pause":3.0,"won_pause":1.5},"stage":{"Won":{"outcome":{"Seat":0},"for_s":0.2}},"scores":[3,1],"out":[false,false],"round":4,"turn":0,"held":0,"best":0}"#;
    t.m = Match::restored(won).expect("a won match");
    t.game
        .rounds
        .push(Record::of(1, Vec::new(), Some(Outcome::Won(0))));
    t.champion = Some((0, t.clock));
    let away = [t.size[0] * 0.2, t.size[1] * 0.97];
    t.pointer(ev(1, Phase::Down, away, 0.0));
    assert_eq!(t.game.rounds.len(), 1);
    assert!(t.champion.is_some());
    assert!(matches!(t.m.stage(), Stage::Won { .. }));
}
