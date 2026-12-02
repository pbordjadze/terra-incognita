//! The app away for an hour: on its return the aftershocks still to come and the next great quake keep their
//! places after now, and none comes all at once. Needs a GPU (Mesa's lavapipe will do) and the toy's data
//! (`python3 tools/toys/assets.py quake`).
use super::*;

#[test]
fn an_hour_away_brings_no_burst_of_quakes() {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("quake"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 3, 844 * 3, 3.0);
    let mut toy = Quake::new(&mut ctx).expect("the toy");
    while !toy.warm(&mut ctx) {}
    // the first great quake, and a little after
    let mut t = 0.0;
    while t < 4.0 {
        toy.update(&mut ctx, t, 1.0 / 60.0);
        t += 1.0 / 60.0;
    }
    let (pending, running) = (toy.pending.len(), toy.running.len());
    assert!(pending > 0, "aftershocks to come");
    let (soonest, great) = (toy.pending[0].0 - toy.t, toy.next_at - toy.t);
    toy.update(&mut ctx, t + 3600.0, 0.0);
    assert_eq!(toy.pending.len(), pending);
    assert_eq!(toy.running.len(), running);
    assert!((toy.pending[0].0 - toy.t - soonest).abs() < 1e-6);
    assert!((toy.next_at - toy.t - great).abs() < 1e-6);
}
