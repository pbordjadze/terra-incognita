//! A new screen lays the trail out afresh, and a saved clock comes back whatever it holds. Needs a GPU (Mesa's
//! lavapipe will do).
use super::*;

fn open() -> (Ctx, Leafcutters) {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("leafcutters"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 3, 844 * 3, 3.0);
    let toy = Leafcutters::new(&mut ctx).expect("the toy");
    (ctx, toy)
}

#[test]
fn a_new_screen_takes_the_litter_with_the_breaks() {
    let (mut ctx, mut toy) = open();
    let s = toy.world.len() * 0.5;
    toy.colony.wipe(s, colony::WIPE_HALF);
    assert!(!toy.colony.debris.is_empty());
    (ctx.width, ctx.height) = (844 * 3, 390 * 3);
    toy.resize(&mut ctx);
    assert!(toy.colony.breaks.is_empty());
    assert!(toy.colony.debris.is_empty());
}

#[test]
fn a_saved_hour_past_f32s_range_comes_back_on_the_clock() {
    let (mut ctx, mut toy) = open();
    for h in ["1e39", "-1e39", "1e300", "23.99999999999", "-0.000000001"] {
        toy.restore(&mut ctx, &format!("{{\"hour\":{h}}}"));
        let hour = toy.colony.hour;
        assert!((0.0..24.0).contains(&hour), "{h}: {hour}");
    }
}
