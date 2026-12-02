use super::super::{Hand, HandState};
use crate::model::{Camera, Disc, Phase, PointerEvent};

fn ev(id: u64, phase: Phase, x: f64, y: f64) -> PointerEvent {
    PointerEvent {
        id,
        phase,
        x,
        y,
        t: 0.0,
    }
}

const DISC: Disc = Disc {
    cx: 200.0,
    cy: 400.0,
    r: 180.0,
};

/// Three fingers down, far apart in height (their mean is y 233), no swipe yet.
fn three(hand: &mut Hand) -> Camera {
    let mut cam = Camera::new(10.0, 20.0, 1.0);
    for (id, y) in [(1, 300.0), (2, 300.0), (3, 100.0)] {
        cam = hand.pointer(cam, DISC, ev(id, Phase::Down, 200.0, y));
    }
    assert!(matches!(hand.state, HandState::Three { done: false, .. }));
    cam
}

#[test]
fn the_finger_left_of_three_is_no_swipe() {
    let mut hand = Hand::default();
    let mut cam = three(&mut hand);
    cam = hand.pointer(cam, DISC, ev(1, Phase::Up, 200.0, 300.0));
    cam = hand.pointer(cam, DISC, ev(2, Phase::Cancel, 200.0, 300.0));
    // a point's move of the one left, 133 points above the three's mean
    hand.pointer(cam, DISC, ev(3, Phase::Move, 200.0, 101.0));
    assert!(!hand.home_asked, "a one-point move asked for Home");
    // (two left were a pinch; one left of that drags)
    assert!(matches!(
        hand.state,
        HandState::Down { id: 3, .. } | HandState::Orbit { id: 3, .. }
    ));
}

#[test]
fn the_two_fingers_left_of_three_keep_the_swipe_without_the_lifts_jump() {
    let mut hand = Hand::default();
    let mut cam = three(&mut hand);
    // the low finger lifts: the mean of those left jumps 67 points up, which is no swipe
    cam = hand.pointer(cam, DISC, ev(1, Phase::Up, 200.0, 300.0));
    assert!(matches!(hand.state, HandState::Three { done: false, .. }));
    cam = hand.pointer(cam, DISC, ev(3, Phase::Move, 200.0, 101.0));
    assert!(!hand.home_asked, "a one-point move asked for Home");
    // the two left swiping on up still go Home
    for (id, y) in [(2, 240.0), (3, 40.0)] {
        cam = hand.pointer(cam, DISC, ev(id, Phase::Move, 200.0, y));
    }
    assert!(hand.home_asked, "the swipe finished by two went nowhere");
}

#[test]
fn after_the_swipe_the_rest_of_the_touch_stays_the_swipes() {
    let mut hand = Hand::default();
    let mut cam = three(&mut hand);
    for (id, y) in [(1, 240.0), (2, 240.0), (3, 40.0)] {
        cam = hand.pointer(cam, DISC, ev(id, Phase::Move, 200.0, y));
    }
    assert!(hand.home_asked);
    let before = cam;
    cam = hand.pointer(cam, DISC, ev(1, Phase::Up, 200.0, 240.0));
    cam = hand.pointer(cam, DISC, ev(3, Phase::Move, 200.0, 200.0));
    assert!(matches!(hand.state, HandState::Three { done: true, .. }));
    assert_eq!(
        (cam.lon, cam.lat, cam.zoom),
        (before.lon, before.lat, before.zoom)
    );
    hand.pointer(cam, DISC, ev(2, Phase::Up, 200.0, 240.0));
    hand.pointer(cam, DISC, ev(3, Phase::Up, 200.0, 200.0));
    assert!(matches!(hand.state, HandState::Idle));
}
