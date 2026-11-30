//! The sky and the birds without a screen: a finger's thermal south of the kettle gathers a kettle of its
//! own. `cargo test --release -p batumi --test sim -- --nocapture` prints how the birds spread.
use batumi::birds::Flock;
use batumi::sky::Sky;
use batumi::view::{View, SPEED};

#[test]
fn a_warmed_thermal_gathers_a_kettle() {
    let view = View::of(393.0, 852.0);
    let mut sky = Sky::new();
    let mut flock = Flock::new();
    batumi::scene::open(&mut sky, &mut flock, &view);
    let a = 0.75 * view.half_a();
    let b = batumi::view::shore(a) + 0.5 * (batumi::view::fore(a) - batumi::view::shore(a));
    let g = view.ground(view.at(a, b)).expect("land");
    let id = sky.add_thermal(g[0], g[2], g[1], 1.2);
    let mut most = 0;
    let mut peeled = 0;
    for step in 0..(25 * 30) {
        let dt = 1.0 / 30.0;
        if let Some(t) = sky.thermals.iter_mut().find(|t| t.id == id) {
            t.finger = if step < 7 * 30 { Some(1) } else { None };
        }
        sky.run(dt * SPEED, &view);
        flock.run(&sky, &view, dt * SPEED, dt);
        let (n, _) = flock.kettle(&sky, id);
        peeled += flock.peeled.len();
        flock.peeled.clear();
        most = most.max(n);
        if step % 60 == 0 {
            let t = sky.thermal(id);
            println!(
                "{:>4.1}s  warmed: {n:>3} birds, w {:.2} top {:.0}   all {} main {} gliding {} peeled {peeled} th {:?}",
                step as f64 / 30.0,
                t.map_or(0.0, |t| t.w),
                t.map_or(0.0, |t| t.top),
                flock.birds.len(),
                flock.kettle(&sky, 1).0,
                flock.birds.iter().filter(|b| b.state != batumi::birds::State::Circle).count(),
                sky.thermals.iter().map(|t| (t.id, (t.x / t.z * 100.0).round(), t.z.round())).collect::<Vec<_>>()
            );
        }
    }
    assert!(most >= 10, "the warmed thermal gathered only {most} birds");
}
