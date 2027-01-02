//! The wings' Earths held to what must hold (`halls/faults.rs`) while a reader does everything at once: fast taps
//! along the switch, pinches and drags mid-change, lights touched as they travel, a crowd fanned out, a toy's
//! card, Reduce Motion turned, the clock run back. Needs a GPU (Mesa's lavapipe will do) and Terra's data
//! (`python3 tools/toys/assets.py terra --link`). The kit's chaos monkey plays the same on every seed
//! (`terra-check chaos`); each failure it found is kept here as its own test.
use super::*;
use toy_kit::info::Kind;

fn terra() -> (Terra, Ctx) {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("terra"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 2, 844 * 2, 2.0);
    let mut terra = Terra::new(&mut ctx).expect("Terra");
    while !terra.warm(&mut ctx) {}
    (terra, ctx)
}

/// Frames for `seconds` from `t`, each checked: fails on the first fault, naming when.
fn frames(terra: &mut Terra, ctx: &mut Ctx, t: f64, seconds: f64) -> f64 {
    let mut t = t;
    for _ in 0..(seconds * 60.0).round() as usize {
        t += 1.0 / 60.0;
        step(terra, ctx, t);
    }
    t
}

fn step(terra: &mut Terra, ctx: &mut Ctx, t: f64) {
    terra.update(ctx, t, 1.0 / 60.0);
    let f = terra.faults();
    assert!(f.is_empty(), "at t={t:.3}: {f:?}");
}

fn finger(terra: &mut Terra, ctx: &mut Ctx, id: u64, phase: Phase, at: [f64; 2], t: f64) {
    terra.pointer(
        ctx,
        PointerEvent {
            id,
            phase,
            x: at[0],
            y: at[1],
            t,
        },
    );
}

#[test]
fn a_pick_mid_change_takes_at_once_and_every_light_lands_where_it_belongs() {
    let (mut terra, mut ctx) = terra();
    let mut t = frames(&mut terra, &mut ctx, 1.0, 0.5);
    // fast taps along the switch: each takes at once, the lights turning where they are
    for kind in [Kind::Look, Kind::Sound, Kind::Real, Kind::Sound, Kind::Look] {
        terra.hall(kind);
        assert_eq!(terra.halls_offer().map(|h| h.shown), Some(kind));
        t = frames(&mut terra, &mut ctx, t, 0.25);
    }
    t = frames(&mut terra, &mut ctx, t, halls::CHANGE + 0.2);
    assert_eq!(terra.life.halls.kind, Kind::Look);
    // and back, and once more at the very frame it lands
    terra.hall(Kind::Place);
    t = frames(&mut terra, &mut ctx, t, halls::CHANGE);
    terra.hall(Kind::Real);
    frames(&mut terra, &mut ctx, t, halls::CHANGE + 0.2);
}

#[test]
fn a_pinch_mid_change_and_on_a_wings_sheet_springs_back() {
    let (mut terra, mut ctx) = terra();
    let [w, h] = ctx.points();
    let mut t = frames(&mut terra, &mut ctx, 1.0, 0.5);
    terra.hall(Kind::Real);
    t = frames(&mut terra, &mut ctx, t, 0.3);
    // two fingers pinch far out as the Earth turns to paper, and lift
    let (a, b) = ([w / 2.0 - 60.0, h / 2.0], [w / 2.0 + 60.0, h / 2.0]);
    finger(&mut terra, &mut ctx, 1, Phase::Down, a, t);
    finger(&mut terra, &mut ctx, 2, Phase::Down, b, t);
    for k in 1..=20 {
        let u = k as f64 / 20.0 * 50.0;
        t += 1.0 / 60.0;
        finger(&mut terra, &mut ctx, 1, Phase::Move, [a[0] + u, a[1]], t);
        finger(&mut terra, &mut ctx, 2, Phase::Move, [b[0] - u, b[1]], t);
        step(&mut terra, &mut ctx, t);
    }
    assert!(
        terra.globe.camera.zoom >= 0.9 - 1e-9,
        "a wing's sheet holds the Earth near: {}",
        terra.globe.camera.zoom
    );
    finger(&mut terra, &mut ctx, 1, Phase::Up, [a[0] + 50.0, a[1]], t);
    finger(
        &mut terra,
        &mut ctx,
        2,
        Phase::Cancel,
        [b[0] - 50.0, b[1]],
        t,
    );
    frames(&mut terra, &mut ctx, t, 3.5);
    assert!(terra.globe.camera.zoom >= terra.globe.hand.rest_zoom - 1e-3);
}

#[test]
fn a_wing_picked_with_a_crowd_fanned_out_closes_it() {
    let (mut terra, mut ctx) = terra();
    let mut t = frames(&mut terra, &mut ctx, 1.0, 0.5);
    let all: Vec<usize> = (0..6).collect();
    terra.life.open_fan(all, terra.globe.camera.zoom);
    t = frames(&mut terra, &mut ctx, t, 0.5);
    terra.hall(Kind::Look);
    assert!(terra.life.fan.as_ref().is_none_or(|f| f.closing));
    frames(&mut terra, &mut ctx, t, halls::CHANGE + 0.5);
}

#[test]
fn reduce_motion_and_a_clock_run_back_mid_change_leave_nothing_hanging() {
    let (mut terra, mut ctx) = terra();
    let mut t = frames(&mut terra, &mut ctx, 1.0, 0.5);
    terra.hall(Kind::Sound);
    t = frames(&mut terra, &mut ctx, t, 0.6);
    // the clock runs back a minute, mid-change
    t -= 60.0;
    t = frames(&mut terra, &mut ctx, t, halls::CHANGE + 0.2);
    assert!(!terra.life.halls.changing(t));
    // Reduce Motion turned on mid-change: the next pick is at once
    terra.hall(Kind::Look);
    t = frames(&mut terra, &mut ctx, t, 0.3);
    ctx.reduce_motion = true;
    terra.settings(&mut ctx);
    terra.hall(Kind::Real);
    t = frames(&mut terra, &mut ctx, t, 0.1);
    assert!(!terra.life.halls.changing(t));
    ctx.reduce_motion = false;
    terra.settings(&mut ctx);
    terra.hall(Kind::Place);
    frames(&mut terra, &mut ctx, t, halls::CHANGE + 0.2);
}

/// A seeded reader doing everything at once, for `seconds`: the switch tapped in bursts, lights touched as they
/// travel, pinches and drags, a card opened and put away, Reduce Motion turned. Every frame checked.
fn everything_at_once(seed: u64, seconds: f64) {
    let (mut terra, mut ctx) = terra();
    let [w, h] = ctx.points();
    let mut r = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut rnd = move || {
        r ^= r << 13;
        r ^= r >> 7;
        r ^= r << 17;
        (r >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut t = 1.0;
    let kinds = Kind::ALL;
    let mut id = 10;
    while t < 1.0 + seconds {
        let k = rnd();
        if k < 0.04 {
            for _ in 0..1 + (rnd() * 4.0) as usize {
                terra.hall(kinds[(rnd() * kinds.len() as f64) as usize % kinds.len()]);
            }
        } else if k < 0.07 {
            // a touch on a light, wherever it is now
            let a = terra.anchors();
            if let Some((_, p)) = a.get((rnd() * a.len() as f64) as usize % a.len().max(1)) {
                id += 1;
                finger(&mut terra, &mut ctx, id, Phase::Down, *p, t);
                finger(&mut terra, &mut ctx, id, Phase::Up, *p, t + 0.05);
            }
        } else if k < 0.085 {
            // a pinch, in or out, over a few frames
            let s = if rnd() < 0.5 { 60.0 } else { -60.0 };
            let (a, b) = ([w / 2.0 - 80.0, h / 2.0], [w / 2.0 + 80.0, h / 2.0]);
            finger(&mut terra, &mut ctx, 1, Phase::Down, a, t);
            finger(&mut terra, &mut ctx, 2, Phase::Down, b, t);
            for j in 1..=8 {
                let u = j as f64 / 8.0 * s;
                t += 1.0 / 60.0;
                finger(&mut terra, &mut ctx, 1, Phase::Move, [a[0] - u, a[1]], t);
                finger(&mut terra, &mut ctx, 2, Phase::Move, [b[0] + u, b[1]], t);
                step(&mut terra, &mut ctx, t);
            }
            finger(&mut terra, &mut ctx, 1, Phase::Up, [a[0] - s, a[1]], t);
            finger(&mut terra, &mut ctx, 2, Phase::Up, [b[0] + s, b[1]], t);
        } else if k < 0.095 {
            // a drag across the Earth
            let y = h * rnd();
            finger(&mut terra, &mut ctx, 3, Phase::Down, [w * 0.2, y], t);
            for j in 1..=6 {
                t += 1.0 / 60.0;
                finger(
                    &mut terra,
                    &mut ctx,
                    3,
                    Phase::Move,
                    [w * (0.2 + 0.1 * j as f64), y],
                    t,
                );
                step(&mut terra, &mut ctx, t);
            }
            finger(&mut terra, &mut ctx, 3, Phase::Up, [w * 0.8, y], t);
        } else if k < 0.1 {
            // the card, if up: opened, or swiped away
            if let Some((_, p)) = terra.anchors().into_iter().find(|a| a.0 == "card") {
                id += 1;
                finger(&mut terra, &mut ctx, id, Phase::Down, p, t);
                finger(&mut terra, &mut ctx, id, Phase::Up, p, t + 0.05);
            }
        } else if k < 0.102 {
            ctx.reduce_motion = !ctx.reduce_motion;
            terra.settings(&mut ctx);
        } else if k < 0.104 && terra.inside() {
            terra.go_back(&mut ctx, t);
        }
        t += 1.0 / 60.0;
        step(&mut terra, &mut ctx, t);
    }
}

#[test]
fn everything_at_once_on_three_seeds() {
    for seed in 1..=3 {
        everything_at_once(seed, 25.0);
    }
}

/// Monkey seed 5009: three Earths dissolving in at once (a burst of taps), then a long frame. The Earth under
/// them goes as fast as the three dissolves together, which is no pop.
#[test]
fn earths_dissolving_in_together_then_a_long_frame_is_no_pop() {
    let (mut terra, mut ctx) = terra();
    let mut t = frames(&mut terra, &mut ctx, 1.0, 0.5);
    for kind in [Kind::Look, Kind::Sound, Kind::Real] {
        terra.hall(kind);
        t += 1.0 / 60.0;
        step(&mut terra, &mut ctx, t);
    }
    t = frames(&mut terra, &mut ctx, t, 0.05);
    step(&mut terra, &mut ctx, t + 0.884);
    frames(&mut terra, &mut ctx, t + 0.884, halls::CHANGE + 0.2);
}
