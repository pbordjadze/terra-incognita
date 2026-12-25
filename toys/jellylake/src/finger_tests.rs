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

/// A screen of another shape while the old shape's water slide is still on its way to the GPU: the new
/// shape's slide stays, the old one is dropped.
#[test]
fn a_resize_while_the_water_goes_up_keeps_the_new_shape() {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("jellylake"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 3, 844 * 3, 3.0);
    let mut toy = JellyfishLake::new(&mut ctx).expect("the toy");
    while !matches!(toy.slide_up, Some((_, Slide::Water))) {
        assert!(!toy.warm(&mut ctx), "warm ended before the water went up");
    }
    // on its side
    (ctx.width, ctx.height) = (844 * 3, 390 * 3);
    toy.resize(&mut ctx);
    while !toy.warm(&mut ctx) {}
    let want = (slides::WATER_W as f32 * 390.0 / 844.0).round() as u32;
    assert_eq!(made(&mut toy.lantern).water_height(), Some(want.max(64)));
}
