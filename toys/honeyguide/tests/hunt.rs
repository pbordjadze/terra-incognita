//! The hunt's rules at work, without pictures: a hunter alone who follows the bird and smokes before he
//! cuts gets a comb; one who never moves or calls is left by the bird; with the smoke switched off, a cut
//! only angers the bees. (`cargo test -p honeyguide`)

use honeyguide::hunt::{Phase, SMOKE};
use honeyguide::play::Play;
use toy_kit::together::Line;

const SEED: u32 = 0x00A5_5A11;

/// Plays `secs` seconds, following the bird and working the nest when `work`; returns the play.
fn run(secs: f64, work: bool, setup: impl Fn(&mut Play, &mut Line)) -> (Play, bool) {
    let mut p = Play::new(SEED);
    let mut line = Line::default();
    setup(&mut p, &mut line);
    let dt = 1.0 / 60.0;
    let (mut t, mut next, mut held, mut angered) = (0.0, 0.0, false, false);
    while t < secs {
        p.update(&mut line, t, dt);
        angered |= p.world.stinging();
        if work && t >= next {
            next = t + 0.5;
            act(&mut p, t, &mut held);
        }
        t += dt;
    }
    (p, angered)
}

fn act(p: &mut Play, t: f64, held: &mut bool) {
    let w = p.world;
    let nest = w.nest_x();
    match w.phase {
        Phase::Found if (p.me.x - nest).abs() < 2.0 => {
            if w.smoke < 0.8 && !*held && w.on[SMOKE] {
                p.down(nest, t);
                *held = true;
            } else if *held && (w.smoke >= 0.8 || !w.on[SMOKE]) {
                p.up(nest);
                *held = false;
            } else if !*held {
                p.down(nest, t);
                p.up(nest);
            }
        }
        Phase::Found => {
            p.down(nest, t);
            p.up(nest);
        }
        Phase::Guide => {
            let (b, _) = p.bird();
            let x = b.pos(w.clock).0[0] + 1.0;
            p.down(x, t);
            p.up(x);
        }
        _ => {
            if *held {
                p.up(p.me.x);
                *held = false;
            } else if w.phase == Phase::Search {
                p.down(p.me.x, t);
                *held = true;
            }
        }
    }
}

#[test]
fn a_hunter_who_follows_and_smokes_gets_a_comb() {
    let (p, _) = run(60.0, true, |_, _| {});
    assert!(p.world.combs >= 1, "combs {}", p.world.combs);
}

#[test]
fn a_bird_left_unfollowed_gives_up() {
    // (it gives up in under half a minute; another may come unasked later)
    let (p, _) = run(30.0, false, |_, _| {});
    assert_eq!(p.world.combs, 0);
    assert_eq!(p.world.phase, Phase::Search);
}

#[test]
fn without_the_smoke_a_cut_angers_the_bees() {
    let (p, angered) = run(60.0, true, |p, line| p.switch(line, SMOKE, false));
    assert_eq!(p.world.combs, 0);
    assert!(angered);
}
