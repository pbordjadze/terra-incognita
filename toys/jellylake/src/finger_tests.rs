//! One finger moves the sun; a second finger set down meanwhile neither takes it nor ends the first's drag
//! when it lifts. Needs a GPU (Mesa's lavapipe will do).
use super::*;

fn touch(id: u64, phase: Phase, x: f64) -> PointerEvent {
    PointerEvent {
        id,
        phase,
        x,
        y: 400.0,
        t: 0.0,
    }
}

#[test]
fn a_second_finger_leaves_the_sun_with_the_first() {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("jellylake"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 3, 844 * 3, 3.0);
    let mut toy = JellyfishLake::new(&mut ctx).expect("the toy");
    toy.pointer(&mut ctx, touch(1, Phase::Down, 100.0));
    toy.pointer(&mut ctx, touch(2, Phase::Down, 300.0));
    toy.pointer(&mut ctx, touch(2, Phase::Up, 300.0));
    toy.pointer(&mut ctx, touch(1, Phase::Move, 120.0));
    assert_eq!(toy.finger, Some((1, 120.0)));
    assert_eq!(toy.sun_to, Some(toy.day_at(120.0)));
}
