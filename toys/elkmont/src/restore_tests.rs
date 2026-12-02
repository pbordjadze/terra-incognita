//! A save from absurdly far on (a junk one) doesn't stop the picture: the clock still moves, and with it the
//! film's frames. Needs a GPU (Mesa's lavapipe will do) and the toy's data
//! (`python3 tools/toys/assets.py elkmont`).
use super::*;

#[test]
fn a_junk_save_doesnt_freeze_the_film() {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("elkmont"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 3, 844 * 3, 3.0);
    let mut toy = Elkmont::new(&mut ctx).expect("the toy");
    while !toy.warm(&mut ctx) {}
    toy.restore(&mut ctx, r#"{"t":1e300}"#);
    let (t0, frame0) = (toy.t, (toy.t * engraved::FRAMES_HZ).floor());
    for i in 0..10 {
        toy.update(&mut ctx, i as f64 / 30.0, 1.0 / 30.0);
    }
    assert!(toy.t > t0, "the clock stopped at {t0}");
    assert!(
        (toy.t * engraved::FRAMES_HZ).floor() > frame0,
        "the film's frame stopped"
    );
}
