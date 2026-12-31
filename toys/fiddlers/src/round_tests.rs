//! The round's end and a turned screen, on the whole toy. Needs a GPU (Mesa's lavapipe will do).
use super::*;

fn toy() -> (Ctx, Fiddlers) {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let assets = toy_kit::DirAssets(toy_kit::check::assets_dir("fiddlers"));
    let mut ctx = Ctx::new(gpu, Box::new(assets), 390 * 3, 844 * 3, 3.0);
    let mut toy = Fiddlers::new(&mut ctx).expect("the toy");
    while !toy.warm(&mut ctx) {}
    (ctx, toy)
}

/// Runs the toy's clock from `from` to `to` in tenths of a second; gives back `to`.
fn run(ctx: &mut Ctx, toy: &mut Fiddlers, from: f64, to: f64) -> f64 {
    let mut t = from;
    while t < to {
        t += 0.1;
        toy.update(ctx, t, 0.1);
    }
    t
}

fn down(t: f64) -> PointerEvent {
    PointerEvent {
        id: 7,
        phase: Touch::Down,
        x: 195.0,
        y: 800.0,
        t,
    }
}

/// A low tide no finger played ends with the beach's crab chosen: a finger down as the water comes doesn't
/// start the next round and cut her moment short (it did: the draw put the match back to waiting at once).
#[test]
fn the_beachs_own_result_stands_against_a_stray_finger() {
    let (mut ctx, mut toy) = toy();
    let mut t = run(&mut ctx, &mut toy, 0.0, 0.5);
    toy.game.touch(t);
    toy.run_round();
    assert!(toy.game.playing());
    t = run(&mut ctx, &mut toy, t, t + ROUND_S + 0.2);
    assert!(
        matches!(toy.ended, Some((_, None))),
        "the beach keeps her: {:?}",
        toy.ended
    );
    t = run(&mut ctx, &mut toy, t, t + 0.5);
    toy.touch_down(&mut ctx, 0, &down(t));
    assert!(toy.ended.is_some(), "a stray finger ended the result");
    assert!(!toy.game.playing(), "a stray finger started the next round");
    // once the result has stood, a touch starts the next round, as after a seat's win
    t = run(&mut ctx, &mut toy, t, t + WON_PAUSE);
    toy.touch_down(&mut ctx, 0, &down(t));
    assert!(toy.game.playing());
    assert!(toy.ended.is_none());
}

/// A screen turned mid-round keeps its seats and score, and so the beach's own count, which a seat must
/// beat by `MARGIN`.
#[test]
fn a_turn_of_the_screen_keeps_the_beachs_count() {
    let (mut ctx, mut toy) = toy();
    let mut t = run(&mut ctx, &mut toy, 0.0, 0.5);
    toy.game.touch(t);
    toy.run_round();
    t = run(&mut ctx, &mut toy, t, t + 2.0);
    toy.beach.visits.iter_mut().for_each(|v| *v = 5);
    let hush = toy.beach.hush();
    let (best, _) = toy.beach.beach_best();
    assert_eq!(best, 5);
    (ctx.width, ctx.height) = (ctx.height, ctx.width);
    toy.resize(&mut ctx);
    assert_eq!(toy.game.players(), 4);
    assert_eq!(toy.beach.beach_best().0, best, "the beach's count was lost");
    assert!((toy.beach.hush() - hush).abs() < 1e-3, "the hush moved");
    run(&mut ctx, &mut toy, t, t + 0.2);
    assert!(toy.game.playing());
}
