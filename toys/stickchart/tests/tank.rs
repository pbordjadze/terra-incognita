//! The tank's physics, headless: `cargo test --release -p stickchart`.
use stickchart::tank::{ray, Tank, LAMBDA};

#[test]
fn rays_bend_round_an_island_and_cross_behind() {
    let mut t = Tank::new(160, 300, std::f32::consts::FRAC_PI_2);
    t.set_down([80.0, 100.0], LAMBDA * 0.5, 0.0, 0.0);
    let reach = t.shells[0].reach();
    let mut a = Vec::new();
    let mut b = Vec::new();
    let bounds = [0.0, 0.0, 160.0, 300.0];
    ray(
        &t,
        [80.0 - reach * 0.7, 10.0],
        std::f32::consts::FRAC_PI_2,
        bounds,
        2.0,
        &mut a,
    );
    ray(
        &t,
        [80.0 + reach * 0.7, 10.0],
        std::f32::consts::FRAC_PI_2,
        bounds,
        2.0,
        &mut b,
    );
    // both go on past the island, and the left one ends right of where the right one ends (they crossed)
    let (ea, eb) = (a.last().unwrap(), b.last().unwrap());
    assert!(
        ea[1] > 100.0 + reach && eb[1] > 100.0 + reach,
        "{ea:?} {eb:?}"
    );
    assert!(ea[0] > eb[0], "{ea:?} {eb:?}");
}

/// The water's largest height and its cell-to-cell roughness (the grid's own wiggle, which a sound
/// simulation never has).
fn rough(t: &Tank) -> (f32, f32) {
    let mut big = 0.0f32;
    let mut wig = 0.0f32;
    for y in 30..t.ny - 30 {
        for x in 30..t.nx - 30 {
            let i = y * t.nx + x;
            big = big.max(t.h[i].abs());
            let lap = t.h[i - 1] + t.h[i + 1] - 2.0 * t.h[i];
            wig = wig.max(lap.abs());
        }
    }
    (big, wig)
}

#[test]
fn a_shell_lifted_leaves_calm_water() {
    let mut t = Tank::new(180, 300, std::f32::consts::FRAC_PI_2);
    t.set_down([90.0, 100.0], LAMBDA * 0.5, 0.3, 0.0);
    t.run(20.0, 1200);
    println!("before {:?}", rough(&t));
    t.lift(0);
    for k in 0..12 {
        t.run(1.0, 60);
        println!("{k} {:?}", rough(&t));
    }
    let (big, wig) = rough(&t);
    assert!(big < 4.0 && wig < 0.5, "{big} {wig}");
}
