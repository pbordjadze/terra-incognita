//! A tide the moon is dragged to while the last bore is still in sight gongs when its own bore reaches the
//! wall. Needs a GPU (Mesa's lavapipe will do) and the toy's data (`python3 tools/toys/assets.py bore`).
use super::*;

#[test]
fn a_tide_begun_while_a_bore_is_in_sight_still_gongs() {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("bore"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 3, 844 * 3, 3.0);
    let mut toy = Bore::new(&mut ctx).expect("the toy");
    while !toy.warm(&mut ctx) {}
    let dt = 1.0 / 30.0;
    let mut t = 0.0;
    // the opening bore reaches the wall
    while !toy.struck {
        assert!(t < 60.0, "the opening bore never reached the wall");
        t += dt;
        toy.update(&mut ctx, t, dt);
    }
    // a moment later, with it still in sight, the moon goes on a day
    for _ in 0..60 {
        t += dt;
        toy.update(&mut ctx, t, dt);
    }
    assert!(toy.bore().is_some(), "the bore should still be in sight");
    toy.cut_to(slot(toy.on, OPENING_AGE + 1));
    let began = toy.began;
    while toy.began == began {
        t += dt;
        toy.update(&mut ctx, t, dt);
    }
    // the new tide's bore is still down the river: it hasn't struck yet, and does when it reaches the wall
    assert!(
        !toy.struck,
        "the new tide begins as if its bore had already struck"
    );
    let swapped = t;
    while !toy.struck {
        assert!(t - swapped < 30.0, "the new tide's bore never gonged");
        t += dt;
        toy.update(&mut ctx, t, dt);
    }
}
