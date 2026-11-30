//! Opening the toy on a headless GPU. Its own clock starts at its first update, whatever the shell's clock
//! reads then: on the iPhone it is seconds since the device booted, in the headless check 0. Needs a GPU
//! (Mesa's lavapipe will do) and the toy's data (`python3 tools/toys/assets.py waterbears`).
use super::*;

/// The toy opened, warmed and run for four seconds of 30 Hz frames from the shell's time `base`.
fn run(base: f64) -> WaterBears {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("waterbears"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 3, 844 * 3, 3.0);
    let mut toy = WaterBears::new(&mut ctx).expect("the toy");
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
    assert_eq!(a.rain.len(), b.rain.len());
    for (x, y) in a.rain.iter().zip(&b.rain) {
        assert!((x.0 - y.0).abs() < 1e-6, "{} {}", x.0, y.0);
    }
}

#[test]
fn a_small_resize_keeps_the_field_and_its_scale_in_step() {
    let mut toy = run(0.0);
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("waterbears"));
    // four points taller: under the 30 µm that rebuilds the world
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 3, 848 * 3, 3.0);
    toy.resize(&mut ctx);
    let pt = ctx.points();
    let want = [pt[0] as f32 / toy.k, pt[1] as f32 / toy.k];
    assert!(
        (toy.size[0] - want[0]).abs() < 1e-3 && (toy.size[1] - want[1]).abs() < 1e-3,
        "{:?} {want:?}",
        toy.size
    );
}
