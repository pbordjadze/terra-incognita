//! The day's dozen (`doors/dozen.rs`): about a dozen lights shine, another dozen tomorrow, the reader's own
//! among them; every other toy is a pinprick, not a light, until the Earth comes near; a touch on a pinprick
//! brings the Earth down until it is a light. Needs a GPU (Mesa's lavapipe will do) and Terra's data
//! (`python3 tools/toys/assets.py terra --link`).
use super::*;
use crate::doors::play::Company;

fn terra() -> (Terra, Ctx) {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("terra"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 2, 844 * 2, 2.0);
    let mut terra = Terra::new(&mut ctx).expect("Terra");
    while !terra.warm(&mut ctx) {}
    (terra, ctx)
}

fn frames(terra: &mut Terra, ctx: &mut Ctx, from: f64, seconds: f64) -> f64 {
    let mut t = from;
    for _ in 0..(seconds * 30.0) as usize {
        t += 1.0 / 30.0;
        terra.update(ctx, t, 1.0 / 30.0);
    }
    t
}

fn shown(terra: &Terra) -> Vec<usize> {
    let mut v: Vec<usize> = terra
        .life
        .shown(&terra.globe)
        .into_iter()
        .flat_map(|s| s.doors)
        .collect();
    v.sort();
    v
}

#[test]
fn a_dozen_shine_another_dozen_tomorrow_and_the_rest_are_pinpricks_until_near() {
    let (mut terra, mut ctx) = terra();
    let every = shown(&terra);
    let n = terra.life.doors.len();
    terra.life.pick_dozen_on(Some(20_000));
    let today: Vec<usize> = (0..n).filter(|&i| terra.life.bright(i)).collect();
    assert_eq!(today.len(), 12.min(n));
    assert!(today
        .iter()
        .all(|&i| terra.life.company[i] == Company::Alone));
    let lit = shown(&terra);
    assert!(
        lit.len() < every.len(),
        "fewer lights: {} of {}",
        lit.len(),
        every.len()
    );
    assert!(
        lit.iter().all(|i| today.contains(i)),
        "only the dozen are lights"
    );
    // tomorrow's is another, and the same all day
    terra.life.pick_dozen_on(Some(20_001));
    let tomorrow: Vec<usize> = (0..n).filter(|&i| terra.life.bright(i)).collect();
    assert_ne!(today, tomorrow);
    terra.life.pick_dozen_on(Some(20_000));
    assert_eq!(
        today,
        (0..n).filter(|&i| terra.life.bright(i)).collect::<Vec<_>>()
    );
    // near, every toy alone is a light again
    terra.globe.camera.zoom = crate::doors::OPEN_AT + 0.1;
    let near = shown(&terra);
    assert!(
        terra.life.doors.iter().enumerate().all(|(i, _)| {
            terra.life.company[i] != Company::Alone
                || terra.life.spot(&terra.globe, i).1 <= 0.3
                || near.contains(&i)
        }),
        "every toy facing is a light near"
    );
    let _ = frames(&mut terra, &mut ctx, 1.0, 0.1);
}

#[test]
fn the_readers_own_are_among_the_dozen() {
    let (mut terra, _ctx) = terra();
    let ids = ["murmuration", "bats", "quake"];
    let own: Vec<usize> = ids
        .iter()
        .filter_map(|id| terra.life.doors.iter().position(|d| d.id == *id))
        .collect();
    terra.life.pick_dozen_on(Some(5));
    terra.life.kept_for_test(own.clone());
    assert!(
        own.iter().all(|&i| terra.life.bright(i)),
        "loved toys shine"
    );
}

#[test]
fn a_touch_on_a_pinprick_brings_the_earth_down_until_it_is_a_light() {
    let (mut terra, mut ctx) = terra();
    terra.life.pick_dozen_on(Some(20_000));
    let mut t = frames(&mut terra, &mut ctx, 1.0, 0.5);
    let i = (0..terra.life.doors.len())
        .filter(|&i| !terra.life.bright(i) && terra.life.company[i] == Company::Alone)
        .map(|i| (i, terra.life.spot(&terra.globe, i)))
        .filter(|(_, (_, f))| *f > 0.8)
        .map(|(i, _)| i)
        .find(|&i| {
            let at = terra.life.spot(&terra.globe, i).0;
            terra.life.pinprick_at(&terra.globe, at) == Some(i)
                && terra.life.hit(&terra.globe, at).is_none()
        })
        .expect("a pinprick facing the reader, alone under the finger");
    assert!(!shown(&terra).contains(&i), "a pinprick is not a light");
    let at = terra.life.spot(&terra.globe, i).0;
    for (phase, dt) in [(Phase::Down, 0.0), (Phase::Up, 0.05)] {
        terra.pointer(
            &mut ctx,
            PointerEvent {
                id: 7,
                phase,
                x: at[0],
                y: at[1],
                t: t + dt,
            },
        );
    }
    t = frames(&mut terra, &mut ctx, t + 0.05, 2.5);
    assert!(terra.card.is_none(), "a pinprick raises no card");
    assert!(
        terra.globe.camera.zoom >= crate::doors::OPEN_AT,
        "the Earth came down: {}",
        terra.globe.camera.zoom
    );
    assert!(shown(&terra).contains(&i), "and the pinprick is a light");
    let _ = t;
}

#[test]
fn a_stopped_spin_lands_on_a_light_not_a_pinprick() {
    let (mut terra, mut ctx) = terra();
    terra.life.pick_dozen_on(Some(20_000));
    let _ = frames(&mut terra, &mut ctx, 1.0, 0.3);
    let faint: Vec<usize> = (0..terra.life.doors.len())
        .filter(|&i| terra.life.faint(&terra.globe, i))
        .filter(|&i| terra.life.spot(&terra.globe, i).1 > 0.5)
        .collect();
    assert!(!faint.is_empty());
    for &i in &faint {
        let at = terra.life.spot(&terra.globe, i).0;
        let got = terra.pick(at, false).expect("a light facing the reader");
        assert!(!terra.life.faint(&terra.globe, got), "landed on a pinprick");
    }
}
