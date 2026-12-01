//! On a device the glass under a finger is read back a frame or two late: the finger set down waits for that
//! answer, and then melts. Needs a GPU (Mesa's lavapipe will do).
use super::*;

#[test]
fn a_finger_set_down_on_a_device_melts() {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("frost"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 3, 844 * 3, 3.0);
    let mut toy = Frost::new(&mut ctx).expect("the toy");
    toy.readback.as_on_a_device = true;
    while !toy.warm(&mut ctx) {}
    let mut t = 0.0;
    for _ in 0..30 {
        toy.update(&mut ctx, t, 1.0 / 30.0);
        t += 1.0 / 30.0;
    }
    let [w, h] = ctx.points();
    toy.pointer(
        &mut ctx,
        PointerEvent {
            id: 1,
            phase: Phase::Down,
            x: w * 0.5,
            y: h * 0.5,
            t,
        },
    );
    assert!(toy
        .finger
        .as_ref()
        .is_some_and(|f| f.mode == Mode::Undecided));
    // frames for up to two seconds, the GPU given a moment between them to hand its copies back
    let start = std::time::Instant::now();
    while start.elapsed().as_secs_f64() < 2.0
        && toy
            .finger
            .as_ref()
            .is_some_and(|f| f.mode == Mode::Undecided)
    {
        toy.update(&mut ctx, t, 1.0 / 30.0);
        t += 1.0 / 30.0;
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(
        toy.finger.as_ref().is_some_and(|f| f.mode == Mode::Melt),
        "the finger still waits for what is under it"
    );
}
