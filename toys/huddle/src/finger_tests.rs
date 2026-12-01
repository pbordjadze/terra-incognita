//! A second finger laid on the plate while the first is held leaves the first's gust and scratch alone.
//! Needs a GPU (Mesa's lavapipe will do).
use super::*;

fn touch(toy: &mut Huddle, ctx: &mut Ctx, id: u64, phase: Phase, x: f64, y: f64) {
    toy.pointer(
        ctx,
        PointerEvent {
            id,
            phase,
            x,
            y,
            t: 0.0,
        },
    );
}

#[test]
fn a_second_finger_doesnt_take_over_the_first() {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("huddle"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 3, 844 * 3, 3.0);
    let mut toy = Huddle::new(&mut ctx).expect("the toy");
    touch(&mut toy, &mut ctx, 1, Phase::Down, 100.0, 300.0);
    touch(&mut toy, &mut ctx, 1, Phase::Move, 160.0, 300.0);
    let scratch = toy.scratch;
    touch(&mut toy, &mut ctx, 2, Phase::Down, 300.0, 600.0);
    let held = toy.touch.as_ref().expect("the first finger held");
    assert_eq!(held.id, 1);
    assert!(held.dragging);
    assert_eq!(
        toy.scratch, scratch,
        "the scratch moved to the second finger"
    );
    // the first finger goes on blowing; the second's moves do nothing
    touch(&mut toy, &mut ctx, 2, Phase::Move, 340.0, 600.0);
    assert_eq!(toy.touch.as_ref().map(|t| t.last), Some([160.0, 300.0]));
    touch(&mut toy, &mut ctx, 1, Phase::Up, 200.0, 300.0);
    assert!(toy.touch.is_none());
    // and once it's lifted, a new finger is heard
    touch(&mut toy, &mut ctx, 3, Phase::Down, 50.0, 50.0);
    assert_eq!(toy.touch.as_ref().map(|t| t.id), Some(3));
}
