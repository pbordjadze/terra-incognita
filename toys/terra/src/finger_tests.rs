//! Fingers Terra must not lose or mistake: a two-finger touch on the Earth is never a tap, and a toy without a
//! globe is let go of every finger still on it when it goes back into its card; a touch on a toy this GPU
//! can't make, its work left to a `Later`, raises no card that stays (reading 3); lights hopped fast change the
//! card in place, at most every `card::RAISE_GAP` (access 4). Needs a GPU (Mesa's lavapipe will do) and Terra's
//! data (`python3 tools/toys/assets.py terra --link`).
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

/// A toy whose setup, left to a `Later`, raises what this GPU can't make (a shader that isn't WGSL).
struct CantBuild(toy_kit::later::Later<()>);

impl toy_kit::Toy for CantBuild {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let gpu = ctx.gpu.clone();
        Ok(CantBuild(toy_kit::later::Later::new(move || {
            let _ = gpu
                .device
                .create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some("broken on purpose"),
                    source: wgpu::ShaderSource::Wgsl("fn this is not wgsl".into()),
                });
        })))
    }
    fn warm(&mut self, _: &mut Ctx) -> bool {
        self.0.ready()
    }
    fn pointer(&mut self, _: &mut Ctx, _: PointerEvent) {}
    fn update(&mut self, _: &mut Ctx, _: f64, _: f64) {}
    fn draw(&mut self, _: &mut Ctx, _: &wgpu::TextureView) {}
}

/// A pipeline a toy's `Later` thread can't make, after its touch has returned, is refused out loud as one
/// the toy's own making can't (the card goes, "can't run on this device"), not opened black (reading 3).
#[test]
fn a_toy_whose_later_setup_cant_be_made_is_refused() {
    let (mut terra, mut ctx) = terra();
    ctx.gpu.strict = false; // a device's: the error refuses the toy rather than failing the check
                            // (not the light held last, 0 at the start: the refusal must name the toy touched)
    let i = terra.life.doors.len() - 1;
    assert_ne!(i, terra.door);
    terra.life.doors[i].open = rooms::open::<CantBuild>;
    let mut t = frames(&mut terra, &mut ctx, 1.0, 0.5);
    terra.raise_card(&mut ctx, i, t);
    for _ in 0..200 {
        if terra.room.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
        t = frames(&mut terra, &mut ctx, t, 1.0 / 30.0);
    }
    assert!(terra.room.is_none(), "the toy that can't be made was kept");
    assert!(terra.card.is_none(), "its card stayed up");
    assert_eq!(
        terra.refusal().as_deref(),
        Some(format!("{} can't run on this device.", terra.life.doors[i].name).as_str())
    );
}

/// Lights hopped faster than `card::RAISE_GAP` don't flash the screen (access 4: Marsh and Calving touched
/// three times a second, the card falling halfway and rising at each, four flashes a second): a light touched
/// too soon rings at once and its card comes once the time is up, the card staying where it is; the Earth
/// touched meanwhile puts it away and the held card never comes. `terra/plans/hop.json` is the flash check's.
#[test]
fn lights_hopped_fast_change_the_card_in_place_at_most_every_raise_gap() {
    let (mut terra, mut ctx) = terra();
    let (a, b) = (0, terra.life.doors.len() - 1);
    let mut t = frames(&mut terra, &mut ctx, 1.0, 0.5);
    terra.raise_card(&mut ctx, a, t);
    let first = terra.card.expect("a's card").t0;
    t = frames(&mut terra, &mut ctx, t, 0.1);
    terra.raise_card(&mut ctx, b, t);
    assert_eq!(terra.door, a, "b's card came sooner than the gap");
    t = frames(&mut terra, &mut ctx, t, card::RAISE_GAP);
    assert_eq!(terra.door, b, "b's card never came");
    assert_eq!(
        terra.card.map(|c| (c.t0, c.gone)),
        Some((first, None)),
        "the card fell and rose again to change toys"
    );
    // a touch held back, then the Earth touched: put away, and the held card doesn't come after
    terra.raise_card(&mut ctx, a, t);
    terra.put_card_away(t + 0.02);
    t = frames(&mut terra, &mut ctx, t, card::RAISE_GAP + 0.2);
    assert_eq!(terra.door, b);
    assert!(
        terra.card.is_none_or(|c| c.gone.is_some()),
        "a card held back came after the Earth was touched"
    );
    // a touch on the card shown, with another light held back: the card shown is chosen, the held one dropped
    t = frames(&mut terra, &mut ctx, t, 1.0);
    terra.raise_card(&mut ctx, a, t);
    terra.raise_card(&mut ctx, b, t + 0.05);
    terra.open_card(t + 0.1);
    assert_eq!(
        terra.raised.1, None,
        "a light held back outlived a touch on the card shown"
    );
    assert_eq!(terra.door, a);
    t = frames(&mut terra, &mut ctx, t, 3.0);
    if matches!(terra.state, State::Inside) {
        terra.leave(&mut ctx, t);
    }
    t = frames(&mut terra, &mut ctx, t, 2.0);
    terra.put_card_away(t);
    t = frames(&mut terra, &mut ctx, t, 1.0);
    // a clock gone back counts as the time being up
    t = frames(&mut terra, &mut ctx, t, 1.0);
    terra.raise_card(&mut ctx, a, t);
    terra.raise_card(&mut ctx, b, t - 30.0);
    assert_eq!(terra.door, b);
}

/// A friend's link (toy-kit's gift.rs): opened on the bare Earth it takes the reader into its toy and hands the
/// gift over; opened again inside that toy it is handed over at once; opened inside another toy, that toy closes
/// and the gift's opens.
#[test]
fn a_friends_link_opens_its_toy_and_hands_the_gift_over_from_anywhere() {
    const CARD: &str = "barrel/~AQEwX8kBBABAc_f_AADgAb-MAGkAAOkBgDj8uwAA8QJmx_nMAADR1zA";
    let gift = |link: &str| toy_kit::gift::open(link).expect("a whole link");
    let (mut terra, mut ctx) = terra();
    let mut t = frames(&mut terra, &mut ctx, 1.0, 1.0);
    let barrel = rooms::life_index("barrel").expect("the Barrel Post's light");
    assert!(terra.received(&mut ctx, gift(CARD)));
    t = frames(&mut terra, &mut ctx, t, 8.0);
    assert!(matches!(terra.state, State::Inside) && terra.door == barrel);
    assert!(
        terra.gift.is_none(),
        "the card was handed to the Barrel Post"
    );
    // again, inside it (as a page's hash changes): at once
    assert!(terra.received(&mut ctx, gift(CARD)));
    t = frames(&mut terra, &mut ctx, t, 0.2);
    assert!(terra.gift.is_none() && terra.door == barrel);
    // a link for another toy: the Barrel Post closes, the other opens with its gift
    let bottle = rooms::life_index("bottle").expect("the Bottle's light");
    let other = toy_kit::gift::Share {
        toy: "bottle".into(),
        bytes: vec![1, 2, 3],
        words: String::new(),
    };
    assert!(terra.received(&mut ctx, gift(&other.link().unwrap())));
    frames(&mut terra, &mut ctx, t, 12.0);
    assert!(matches!(terra.state, State::Inside) && terra.door == bottle);
    assert!(
        terra.gift.is_none(),
        "the bottle's gift was handed over (and refused: its bytes are junk)"
    );
    // a link for no light is refused
    let none = toy_kit::gift::Share {
        toy: "nosuchtoy".into(),
        ..other
    };
    assert!(!terra.received(&mut ctx, gift(&none.link().unwrap())));
}

/// The bare Earth left alone is calm (the frames draw it at 60 frames where the screen could do 120); a finger
/// on it, the coast after it and a card up are not, and it is calm again once they are over.
#[test]
fn the_earth_left_alone_is_calm_and_a_touch_is_not() {
    let (mut terra, mut ctx) = terra();
    terra.introduced = true;
    let mut t = frames(&mut terra, &mut ctx, 1.0, CALM_AFTER + 0.5);
    assert!(terra.calm(), "the bare Earth, left alone, isn't calm");
    let [w, h] = ctx.points();
    finger(&mut terra, &mut ctx, 1, Phase::Down, [w * 0.3, h * 0.5], t);
    assert!(!terra.calm(), "a finger on the Earth is calm");
    finger(
        &mut terra,
        &mut ctx,
        1,
        Phase::Move,
        [w * 0.6, h * 0.5],
        t + 0.05,
    );
    finger(
        &mut terra,
        &mut ctx,
        1,
        Phase::Up,
        [w * 0.7, h * 0.5],
        t + 0.08,
    );
    t = frames(&mut terra, &mut ctx, t + 0.08, 0.2);
    assert!(!terra.calm(), "the Earth just flung is calm");
    t = frames(&mut terra, &mut ctx, t, CALM_AFTER + 3.0);
    assert!(terra.calm(), "the Earth isn't calm again after a fling");
    let p = (0..terra.life.doors.len())
        .map(|i| terra.life.spot(&terra.globe, i))
        .find(|(p, f)| {
            *f > 0.5 && matches!(terra.life.hit(&terra.globe, *p), Some(doors::Hit::Door(_)))
        })
        .map(|(p, _)| p)
        .expect("a light in view");
    finger(&mut terra, &mut ctx, 2, Phase::Down, p, t);
    finger(&mut terra, &mut ctx, 2, Phase::Up, p, t + 0.1);
    frames(&mut terra, &mut ctx, t + 0.1, CALM_AFTER + 1.0);
    assert!(terra.card.is_some(), "the tap raised no card");
    assert!(!terra.calm(), "the Earth with a card up is calm");
}

/// Terra started as the web starts it: without the other months of land and Lanterns' and Skyglow's own data
/// (`toy_kit::Arriving`); the data, and what is still coming.
fn started_waiting() -> (Terra, Ctx, toy_kit::Arriving, Vec<String>) {
    let dir = toy_kit::check::assets_dir("terra");
    let first = first_land();
    let toys = [
        "skyglow.json",
        "skyglow-land.png",
        "skyglow-sky.png",
        "lanterns.png",
        "scenery.png",
        "washi.png",
    ];
    let later =
        |n: &str| (n.starts_with("land-") && !first.iter().any(|f| f == n)) || toys.contains(&n);
    let mut have = std::collections::HashMap::new();
    let mut coming = Vec::new();
    for e in std::fs::read_dir(&dir).expect("Terra's data") {
        let n = e.expect("a file").file_name().to_string_lossy().to_string();
        if later(&n) {
            coming.push(n);
        } else {
            have.insert(n.clone(), std::fs::read(dir.join(&n)).expect("a file"));
        }
    }
    let data = toy_kit::Arriving::new(have, coming.clone());
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let mut ctx = Ctx::new(gpu, Box::new(data.clone()), 390 * 2, 844 * 2, 2.0);
    let mut terra = Terra::new(&mut ctx).expect("Terra starts without the data still coming");
    while !terra.warm(&mut ctx) {}
    terra.introduced = true;
    (terra, ctx, data, coming)
}

fn arrive(data: &toy_kit::Arriving, coming: Vec<String>) {
    let dir = toy_kit::check::assets_dir("terra");
    for n in coming {
        let b = std::fs::read(dir.join(&n)).expect("a file");
        data.add(n, b);
    }
}

/// On the web a light whose toy's data is still on its way raises its card once that data has come, not never
/// (or as a toy that can't run); Lanterns, which reads its plates as it warms, opens with them.
#[test]
fn a_toy_whose_data_is_still_coming_opens_once_it_has_come() {
    for id in ["skyglow", "lanterns"] {
        let (mut terra, mut ctx, data, coming) = started_waiting();
        let i = rooms::life_index(id).expect("the light");
        let mut t = frames(&mut terra, &mut ctx, 1.0, 1.0);
        terra.raise_card(&mut ctx, i, t);
        t = frames(&mut terra, &mut ctx, t, 1.0);
        assert!(
            terra.card.is_none(),
            "{id}: a card rose for a toy whose data hasn't come"
        );
        arrive(&data, coming);
        frames(&mut terra, &mut ctx, t, 1.0);
        assert!(
            terra.card.is_some() && terra.door == i,
            "{id}'s card never rose once its data came"
        );
    }
}

/// A link to a toy (the page's `#<toy id>`) whose data comes late still opens the toy, not just its card.
#[test]
fn a_link_to_a_toy_whose_data_is_late_opens_it() {
    let (mut terra, mut ctx, data, coming) = started_waiting();
    assert!(terra.open_toy("skyglow"));
    let t = frames(&mut terra, &mut ctx, 1.0, 4.0);
    assert!(
        terra.card.is_none(),
        "a card rose for a toy whose data hasn't come"
    );
    arrive(&data, coming);
    frames(&mut terra, &mut ctx, t, 4.0);
    assert!(
        matches!(terra.state, State::Inside),
        "the link's toy never opened once its data came"
    );
}

#[test]
fn under_reduce_motion_the_card_never_slides() {
    let (up, away) = (
        Up {
            t0: 1.0,
            gone: None,
        },
        Up {
            t0: 1.0,
            gone: Some(2.0),
        },
    );
    let mid = |t0: f64| t0 + card::RISE / 2.0;
    assert!((0.1..0.9).contains(&rise(Some(up), mid(1.0), false)));
    assert!((0.1..0.9).contains(&rise(Some(away), mid(2.0), false)));
    assert_eq!(rise(Some(up), 1.0, true), 1.0);
    assert_eq!(rise(Some(away), 2.0, true), 0.0);
}
