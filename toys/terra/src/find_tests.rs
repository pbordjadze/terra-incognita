//! Finding a toy (`find.rs`): a hard fling spins the Earth on and a finger stopping it raises the card of the
//! light nearest it; a gentle fling stopped is only stopped; two fingers pick a toy for company; a screen
//! reader is offered every toy once. Needs a GPU (Mesa's lavapipe will do) and Terra's data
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

/// A drag across the Earth's middle of `dx` points in 60 ms, let go moving: a fling.
fn fling(terra: &mut Terra, ctx: &mut Ctx, dx: f64, t: f64) -> f64 {
    let [w, h] = ctx.points();
    let y = h / 2.0;
    let x0 = w / 2.0 - dx / 2.0;
    finger(terra, ctx, 40, Phase::Down, [x0, y], t);
    for k in 1..=6 {
        let u = k as f64 / 6.0;
        finger(terra, ctx, 40, Phase::Move, [x0 + dx * u, y], t + 0.06 * u);
    }
    finger(terra, ctx, 40, Phase::Up, [x0 + dx, y], t + 0.061);
    t + 0.061
}

#[test]
fn a_hard_fling_spins_on_and_a_finger_stopping_it_raises_the_nearest_lights_card() {
    let (mut terra, mut ctx) = terra();
    let mut t = frames(&mut terra, &mut ctx, 1.0, 1.0);
    t = fling(&mut terra, &mut ctx, 240.0, t);
    t = frames(&mut terra, &mut ctx, t, 1.2);
    let (v, free) = terra.globe.hand.spinning();
    assert!(free && v > 400.0, "a hard fling spins on: {v} {free}");
    assert_eq!(
        terra.title().as_deref(),
        Some(find::STOP_HINT),
        "never stopped one: how"
    );
    let [w, h] = ctx.points();
    let at = [w * 0.4, h * 0.45];
    finger(&mut terra, &mut ctx, 41, Phase::Down, at, t);
    let want = terra.pick(at, false).expect("a light faces the reader");
    finger(&mut terra, &mut ctx, 41, Phase::Up, at, t + 0.08);
    frames(&mut terra, &mut ctx, t + 0.08, 0.4);
    assert!(terra.card.is_some(), "the stopped spin raised a card");
    assert_eq!(
        terra.door, want,
        "the card is the light nearest the finger's"
    );
    assert!(terra.catch.spun);
    assert!(!terra.globe.hand.spinning().1, "the finger stopped it");
    assert_ne!(terra.title().as_deref(), Some(find::STOP_HINT));
}

#[test]
fn a_gentle_fling_stopped_is_only_stopped() {
    let (mut terra, mut ctx) = terra();
    let mut t = frames(&mut terra, &mut ctx, 1.0, 1.0);
    t = fling(&mut terra, &mut ctx, 50.0, t);
    t = frames(&mut terra, &mut ctx, t, 0.1);
    assert!(!terra.globe.hand.spinning().1, "a gentle fling is no spin");
    // a touch on bare sea: no card
    let [w, h] = ctx.points();
    let at = (0..40)
        .map(|k| [w * (0.1 + 0.02 * k as f64), h * 0.5])
        .find(|&p| terra.life.hit(&terra.globe, p).is_none())
        .expect("bare Earth somewhere");
    finger(&mut terra, &mut ctx, 42, Phase::Down, at, t);
    finger(&mut terra, &mut ctx, 42, Phase::Up, at, t + 0.08);
    frames(&mut terra, &mut ctx, t + 0.08, 0.4);
    assert!(terra.card.is_none(), "a stopped glide is not a pick");
    assert!(!terra.catch.spun);
}

#[test]
fn a_stopping_finger_that_slides_on_turns_the_earth_and_picks_nothing() {
    let (mut terra, mut ctx) = terra();
    let mut t = frames(&mut terra, &mut ctx, 1.0, 1.0);
    t = fling(&mut terra, &mut ctx, 240.0, t);
    t = frames(&mut terra, &mut ctx, t, 0.5);
    let [w, h] = ctx.points();
    finger(&mut terra, &mut ctx, 43, Phase::Down, [w / 2.0, h / 2.0], t);
    finger(
        &mut terra,
        &mut ctx,
        43,
        Phase::Move,
        [w / 2.0 + 60.0, h / 2.0],
        t + 0.1,
    );
    frames(&mut terra, &mut ctx, t + 0.1, 0.4);
    assert!(terra.card.is_none(), "grabbing the Earth again is no pick");
}

#[test]
fn two_fingers_pick_the_nearest_toy_for_company() {
    let (mut terra, mut ctx) = terra();
    frames(&mut terra, &mut ctx, 1.0, 1.0);
    let [w, h] = ctx.points();
    let at = [w / 2.0, h / 2.0];
    // (every light alone to begin, whatever games this build holds; then the farthest light in view one for two)
    terra.life.company.fill(Company::Alone);
    let alone = terra.pick(at, false).expect("a light in view");
    // (every light alone to start, whatever games are on the Earth: then the farthest in view made one for two)
    terra
        .life
        .company
        .iter_mut()
        .for_each(|c| *c = Company::Alone);
    let far = (0..terra.life.doors.len())
        .filter(|&i| i != alone && terra.light_at(i).is_some())
        .max_by(|&a, &b| {
            let d = |i: usize| {
                let p = terra.light_at(i).unwrap();
                (p[0] - at[0]).hypot(p[1] - at[1])
            };
            d(a).total_cmp(&d(b))
        })
        .expect("two lights in view");
    assert_eq!(
        terra.pick(at, true),
        Some(alone),
        "no toy for two: the nearest"
    );
    terra.life.company[far] = Company::Two;
    assert_eq!(terra.pick(at, true), Some(far));
    assert_eq!(terra.pick(at, false), Some(alone));
}

#[test]
fn a_screen_reader_is_offered_every_toy_once() {
    let (mut terra, mut ctx) = terra();
    frames(&mut terra, &mut ctx, 1.0, 1.0);
    let list = terra.button_list(&ctx);
    let mut seen: Vec<usize> = list.iter().filter_map(|b| b.2).collect();
    seen.sort_unstable();
    let all: Vec<usize> = (0..terra.life.doors.len()).collect();
    assert_eq!(seen, all, "every toy once");
    // the same order however the Earth has turned
    let later = frames(&mut terra, &mut ctx, 2.0, 1.0);
    let names =
        |l: &[(String, [f64; 2], Option<usize>)]| l.iter().map(|b| b.0.clone()).collect::<Vec<_>>();
    assert_eq!(names(&list), names(&terra.button_list(&ctx)), "{later}");
    // pressing one that faces away raises its card and turns the Earth to it
    let k = (0..list.len())
        .find(|&k| terra.light_at(list[k].2.unwrap()).is_none())
        .expect("a toy round the back of the Earth");
    let i = list[k].2.unwrap();
    terra.press(&mut ctx, k, 3.0);
    frames(&mut terra, &mut ctx, 3.0, 2.0);
    assert_eq!(terra.door, i);
    assert!(terra.card.is_some());
    assert!(terra.light_at(i).is_some(), "turned to face the reader");
}

#[test]
fn the_hint_comes_up_only_for_someone_who_has_opened_toys_and_never_spun() {
    let (mut terra, mut ctx) = terra();
    terra.introduced = true;
    let mut lines = std::collections::HashSet::new();
    let mut t = 1.0;
    let alone = |terra: &mut Terra, ctx: &mut Ctx, t: &mut f64| {
        terra.last_touch = *t;
        *t = frames(terra, ctx, *t, crate::words::TAGLINE_AFTER + 0.5);
        let line = terra.title();
        finger(terra, ctx, 50, Phase::Down, [5.0, 5.0], *t);
        finger(terra, ctx, 50, Phase::Up, [5.0, 5.0], *t + 0.05);
        line
    };
    for _ in 0..words::TAGLINES.len() {
        lines.insert(alone(&mut terra, &mut ctx, &mut t));
    }
    assert!(
        !lines.contains(&Some(find::SPIN_HINT.into())),
        "not before any toy"
    );
    terra.seen.extend([0]);
    lines.clear();
    for _ in 0..words::TAGLINES.len() {
        lines.insert(alone(&mut terra, &mut ctx, &mut t));
    }
    assert!(
        lines.contains(&Some(find::SPIN_HINT.into())),
        "now and then"
    );
    assert!(lines.len() > 3, "taglines still come between");
    terra.catch.spun = true;
    lines.clear();
    for _ in 0..words::TAGLINES.len() {
        lines.insert(alone(&mut terra, &mut ctx, &mut t));
    }
    assert!(
        !lines.contains(&Some(find::SPIN_HINT.into())),
        "never once it is used"
    );
}

#[test]
fn a_fanned_crowd_shows_each_light_alone_and_a_bare_touch_closes_it() {
    let (mut terra, mut ctx) = terra();
    let mut t = frames(&mut terra, &mut ctx, 1.0, 1.0);
    let crowd: Vec<usize> = (0..terra.life.doors.len())
        .filter(|&i| terra.light_at(i).is_some())
        .take(5)
        .collect();
    assert_eq!(crowd.len(), 5, "five lights in view");
    terra.life.open_fan(crowd.clone(), terra.globe.camera.zoom);
    assert!(terra.life.fanned(&crowd));
    t = frames(&mut terra, &mut ctx, t, 0.5);
    let shown = terra.life.shown(&terra.globe);
    for &i in &crowd {
        let s = shown
            .iter()
            .find(|s| s.doors.contains(&i))
            .expect("each fanned light shown");
        assert_eq!(s.doors, vec![i], "alone, on its own spoke");
        assert!(matches!(
            terra.life.hit(&terra.globe, s.at),
            Some(doors::Hit::Door(d)) if d == i
        ));
        // a spin stopped on a fanned light picks it where it is drawn, not at its place under the fan (53fd4b6)
        assert_eq!(terra.pick(s.at, false), Some(i), "a stop on its spoke");
    }
    terra.life.close_fan();
    frames(&mut terra, &mut ctx, t, 0.5);
    assert!(terra.life.fan.is_none(), "closed and gone");
}

/// The fan closes once its place turns away or the Earth is pinched far nearer or farther, and stays open for a
/// small pinch (53fd4b6: it hung over the Earth wherever the reader went).
#[test]
fn a_fan_closes_when_its_place_turns_away_or_the_earth_is_pinched_far() {
    let (mut terra, mut ctx) = terra();
    let mut t = frames(&mut terra, &mut ctx, 1.0, 1.0);
    let crowd: Vec<usize> = (0..terra.life.doors.len())
        .filter(|&i| terra.light_at(i).is_some())
        .take(5)
        .collect();
    assert_eq!(crowd.len(), 5, "five lights in view");
    let start = terra.globe.camera;
    let open = |terra: &mut Terra, ctx: &mut Ctx, t: f64| {
        terra.globe.camera = start;
        terra.life.open_fan(crowd.clone(), terra.globe.camera.zoom);
        let t = frames(terra, ctx, t, 0.5);
        assert!(terra.life.fanned(&crowd), "open while it is in view");
        t
    };
    // pinched a little nearer: still open
    t = open(&mut terra, &mut ctx, t);
    terra.globe.camera.zoom *= 1.3;
    t = frames(&mut terra, &mut ctx, t, 0.5);
    assert!(terra.life.fanned(&crowd), "a small pinch keeps it");
    // pinched far nearer, then far farther: closed
    for k in [2.0, 0.45] {
        t = open(&mut terra, &mut ctx, t);
        terra.globe.camera.zoom = start.zoom * k;
        t = frames(&mut terra, &mut ctx, t, 1.0);
        assert!(terra.life.fan.is_none(), "zoom x{k}: closed and gone");
    }
    // its place turned to the Earth's far side: closed
    t = open(&mut terra, &mut ctx, t);
    terra.globe.camera.lon = start.lon + 180.0;
    frames(&mut terra, &mut ctx, t, 1.0);
    assert!(terra.life.fan.is_none(), "turned away: closed and gone");
}
