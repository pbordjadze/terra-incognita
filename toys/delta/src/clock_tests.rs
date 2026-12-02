//! The toy's own clock starts at its first update, whatever the shell's clock reads then (inside Terra,
//! the seconds since Terra opened): the flood year begins as the toy opens. Needs a GPU (Mesa's lavapipe
//! will do).
use super::*;

/// The toy opened and run for four seconds of 30 Hz frames from the shell's time `base`.
fn run(base: f64) -> Delta {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("delta"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 3, 844 * 3, 3.0);
    let mut toy = Delta::new(&mut ctx).expect("the toy");
    while !toy.warm(&mut ctx) {}
    for i in 0..120 {
        toy.update(&mut ctx, base + i as f64 / 30.0, 1.0 / 30.0);
    }
    toy
}

#[test]
fn the_flood_arrives_as_the_toy_opens_whatever_the_shells_clock() {
    let a = run(0.0);
    for base in [1.0, 1.0e3, 37.0] {
        let b = run(base);
        assert!((a.t - b.t).abs() < 1e-9, "{} {}", a.t, b.t);
        assert_eq!(a.land.pulse, b.land.pulse, "from {base}");
    }
}
