//! One finger lays a fence; a second finger set down meanwhile neither ends it nor takes it over. Needs a GPU
//! (Mesa's lavapipe will do).
use super::*;

fn touch(id: u64, phase: Phase, x: f64, y: f64) -> PointerEvent {
    PointerEvent {
        id,
        phase,
        x,
        y,
        t: 0.0,
    }
}

#[test]
fn a_second_finger_leaves_the_first_fence_laying() {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("redcrabs"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 3, 844 * 3, 3.0);
    let mut toy = RedCrabs::new(&mut ctx).expect("the toy");
    toy.pointer(&mut ctx, touch(1, Phase::Down, 100.0, 300.0));
    toy.pointer(&mut ctx, touch(1, Phase::Move, 160.0, 300.0));
    let lines = toy.island.fences.lines.len();
    let posts = toy.island.fences.lines[lines - 1].len();
    toy.pointer(&mut ctx, touch(2, Phase::Down, 300.0, 600.0));
    toy.pointer(&mut ctx, touch(1, Phase::Move, 220.0, 300.0));
    toy.pointer(&mut ctx, touch(2, Phase::Up, 300.0, 600.0));
    toy.pointer(&mut ctx, touch(1, Phase::Move, 280.0, 300.0));
    assert_eq!(toy.island.fences.lines.len(), lines);
    assert_eq!(toy.island.fences.lines[lines - 1].len(), posts + 2);
    assert!(toy.finger.as_ref().is_some_and(|f| f.id == 1 && f.laying));
}
