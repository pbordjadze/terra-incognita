//! Fingers Terra must not lose or mistake: a two-finger touch on the Earth is never a tap, and a toy without a
//! globe is let go of every finger still on it when it goes back into its card. Needs a GPU (Mesa's lavapipe
//! will do) and Terra's data (`python3 tools/toys/assets.py terra --link`).
use super::*;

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

#[test]
fn a_two_finger_tap_on_a_light_raises_no_card() {
    let (mut terra, mut ctx) = terra();
    let mut t = frames(&mut terra, &mut ctx, 1.0, 1.0);
    // a light a lone finger's tap raises the card of (so the two-finger tap below would have too)
    let lone = (0..terra.life.doors.len()).find_map(|i| {
        let (p, facing) = terra.life.spot(&terra.globe, i);
        matches!(terra.life.hit(&terra.globe, p), Some(doors::Hit::Door(_)))
            .then_some(p)
            .filter(|_| facing > 0.5)
    });
    let p = lone.expect("a light in view");
    terra.last_touch = t;
    // two fingers, the second beside the first, lifted together within a tap's time: a gesture
    finger(&mut terra, &mut ctx, 1, Phase::Down, [p[0] + 60.0, p[1]], t);
    finger(&mut terra, &mut ctx, 2, Phase::Down, p, t + 0.02);
    finger(
        &mut terra,
        &mut ctx,
        1,
        Phase::Up,
        [p[0] + 60.0, p[1]],
        t + 0.12,
    );
    finger(&mut terra, &mut ctx, 2, Phase::Up, p, t + 0.15);
    t = frames(&mut terra, &mut ctx, t + 0.15, 0.2);
    assert!(terra.card.is_none(), "a two-finger tap raised a card");
    // and one finger alone there does
    finger(&mut terra, &mut ctx, 3, Phase::Down, p, t);
    finger(&mut terra, &mut ctx, 3, Phase::Up, p, t + 0.1);
    assert!(
        terra.card.is_some(),
        "a lone tap on the light raised no card"
    );
}

#[test]
fn a_toy_without_a_globe_is_let_go_of_its_fingers_when_it_goes_back() {
    let (mut terra, mut ctx) = terra();
    assert!(terra.open_toy("monarchs"));
    let mut t = 1.0;
    for _ in 0..30 * 20 {
        t = frames(&mut terra, &mut ctx, t, 1.0 / 30.0);
        if matches!(terra.state, State::Inside) {
            break;
        }
    }
    assert!(matches!(terra.state, State::Inside), "Monarchs opened");
    assert!(terra.room.as_ref().is_some_and(|r| r.camera().is_none()));
    let [w, h] = ctx.points();
    finger(&mut terra, &mut ctx, 7, Phase::Down, [w / 2.0, h / 2.0], t);
    assert!(
        terra.inside_fingers.contains_key(&7),
        "the finger on the toy is kept, to be let go of"
    );
    terra.leave(&mut ctx, t + 0.1);
    assert!(terra.inside_fingers.is_empty());
}

#[test]
fn the_earth_left_alone_shows_a_tagline_a_touch_takes_it_down_and_the_next_comes_round() {
    let (mut terra, mut ctx) = terra();
    // a first launch: the demo is about to raise a card, so no line flashes up before it
    frames(&mut terra, &mut ctx, 1.0, 0.5);
    assert_eq!(
        terra.title(),
        None,
        "no line before the first launch's demo"
    );
    // a later launch (the Earth's demo seen): a line at once
    let (mut terra, mut ctx) = self::terra();
    terra.introduced = true;
    let mut t = frames(&mut terra, &mut ctx, 1.0, 0.5);
    let first = terra
        .title()
        .expect("a tagline at launch, the Earth untouched");
    // a bare touch on the sea in the top corner: the line goes, and comes back as the next after a still while
    let sea = [20.0, 120.0];
    finger(&mut terra, &mut ctx, 1, Phase::Down, sea, t);
    t = frames(&mut terra, &mut ctx, t, 0.1);
    assert_eq!(terra.title(), None, "a finger down takes the line away");
    finger(&mut terra, &mut ctx, 1, Phase::Up, sea, t);
    t = frames(&mut terra, &mut ctx, t, words::TAGLINE_AFTER - 1.0);
    assert_eq!(
        terra.title(),
        None,
        "not until the Earth has been still a while"
    );
    frames(&mut terra, &mut ctx, t, 1.5);
    let next = terra.title().expect("a tagline again, left alone");
    assert_ne!(next, first, "the next one, not the same again");
}
