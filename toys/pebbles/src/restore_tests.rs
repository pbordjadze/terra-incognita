//! A match saved and given back is kept: the table is taken to be at its seats, so the idle seats don't hand
//! the match back on the first frame. Needs a GPU (Mesa's lavapipe will do).
use super::*;

fn toy(ctx: &mut Ctx) -> Pebbles {
    let mut toy = Pebbles::new(ctx).expect("the toy");
    while !toy.warm(ctx) {}
    toy
}

#[test]
fn a_saved_match_is_kept_when_given_back() {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("pebbles"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 2, 844 * 2, 2.0);
    let mut first = toy(&mut ctx);
    first.update(&mut ctx, 1.0, 1.0 / 60.0);
    assert!(first.game.touch(1.0), "a touch starts the match");
    let mut t = 1.0;
    while t < 4.0 {
        t += 1.0 / 60.0;
        first.game.update(t);
    }
    assert!(first.game.stage() != Stage::Ready);
    let saved = first.save().expect("a save");
    let mut back = toy(&mut ctx);
    back.restore(&mut ctx, &saved);
    let mut t = 0.0;
    while t < 2.0 {
        back.update(&mut ctx, t, 1.0 / 60.0);
        t += 1.0 / 60.0;
    }
    assert!(
        back.game.stage() != Stage::Ready,
        "the match given back was thrown away"
    );
}
