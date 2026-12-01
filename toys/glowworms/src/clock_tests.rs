//! The toy's own clock starts at its first update, whatever the shell's clock reads then: on the iPhone it is
//! seconds since the device booted, in the headless check 0. Needs a GPU (Mesa's lavapipe will do) and the
//! toy's data (`python3 tools/toys/assets.py glowworms`).
use super::*;

/// The toy opened, warmed and run for four seconds of 30 Hz frames from the shell's time `base`.
fn run(base: f64) -> Waitomo {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("glowworms"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 3, 844 * 3, 3.0);
    let mut toy = Waitomo::new(&mut ctx).expect("the toy");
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
    // the boat drifting in from the mouth, at the same place on its way
    for k in 0..3 {
        assert!(
            (a.cam.at[k] - b.cam.at[k]).abs() < 1e-4,
            "{:?} {:?}",
            a.cam.at,
            b.cam.at
        );
    }
    assert!((a.next_midge - b.next_midge).abs() < 1e-6);
}
