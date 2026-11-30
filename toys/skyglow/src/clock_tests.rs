//! Opening the toy on a headless GPU. Its own clock starts at its first update, whatever the shell's clock
//! reads then: on the iPhone it is seconds since the device booted, in the headless check 0. Needs a GPU
//! (Mesa's lavapipe will do) and the toy's data (`python3 tools/toys/assets.py skyglow`).
use super::*;

/// The toy opened, warmed and run for four seconds of 30 Hz frames from the shell's time `base`.
fn run(base: f64) -> Skyglow {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("skyglow"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 3, 844 * 3, 3.0);
    let mut toy = Skyglow::new(&mut ctx).expect("the toy");
    while !toy.warm(&mut ctx) {}
    for i in 0..120 {
        toy.update(&mut ctx, base + i as f64 / 30.0, 1.0 / 30.0);
    }
    toy
}

#[test]
fn a_shell_whose_clock_has_run_for_days_sees_the_same_toy() {
    let (a, b) = (run(0.0), run(1.0e6));
    assert!((a.t - b.t).abs() < 1e-6, "{} {}", a.t, b.t);
    // the sky turned to the same hour: the galactic core over the town as chosen
    assert!((a.sky.lst(a.t) - b.sky.lst(b.t)).abs() < 1e-6);
}

#[test]
fn the_warm_up_leaves_no_stars_to_ring_when_the_sound_starts() {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("skyglow"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 3, 844 * 3, 3.0);
    let mut toy = Skyglow::new(&mut ctx).expect("the toy");
    // Terra plays the synth while the card rises and the warm-up runs in slices: no star may be queued between
    // them, not only once it is done
    while !toy.warm(&mut ctx) {
        assert_eq!(toy.sound.queued(), 0, "a star queued during the warm-up");
    }
    assert_eq!(toy.sound.queued(), 0);
}
