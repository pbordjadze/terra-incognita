//! The toy's own clock starts at its first update, whatever the shell's clock reads then: on the iPhone it is
//! seconds since the device booted, in the headless check 0. Needs a GPU (Mesa's lavapipe will do) and the
//! toy's data (`python3 tools/toys/assets.py pillars`).
use super::*;

/// The toy opened, warmed and run for four seconds of 30 Hz frames from the shell's time `base`.
fn run(base: f64) -> LightPillars {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("pillars"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 3, 844 * 3, 3.0);
    let mut toy = LightPillars::new(&mut ctx).expect("the toy");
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
    assert_eq!(a.frame, b.frame);
    assert_eq!(a.fleet.boats.len(), b.fleet.boats.len());
    for (x, y) in a.fleet.boats.iter().zip(&b.fleet.boats) {
        assert_eq!((x.id, x.on), (y.id, y.on));
        assert!((x.level - y.level).abs() < 1e-4 && (x.a - y.a).abs() < 1e-4);
    }
}
