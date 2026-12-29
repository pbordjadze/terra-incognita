//! The chase's tests: the hunters take what they should and miss what they should.
use super::*;

#[test]
fn left_alone_the_dolphinfish_takes_it() {
    let mut g = Game::new(1);
    for _ in 0..600 {
        g.step(1.0 / 60.0, false);
    }
    assert_eq!(g.fish.state, State::Caught(By::Mahi));
}

#[test]
fn a_taxi_and_release_flies_tens_of_metres() {
    let mut g = Game::new(2);
    g.on[BIRD] = false;
    g.on[MAHI] = false;
    for _ in 0..60 {
        g.step(1.0 / 60.0, true);
    }
    let x0 = g.fish.x;
    let mut flew = 0.0;
    for _ in 0..600 {
        g.step(1.0 / 60.0, false);
        if g.fish.state == State::Glide {
            flew = g.fish.x - x0;
        }
    }
    assert!(flew > 25.0 && flew < 90.0, "{flew}");
}

/// Flies on and on, its tail dropped in each time it comes down; `duck` holds while the bird stoops.
fn fly_on(seed: u64, duck: bool) -> Option<By> {
    let mut g = Game::new(seed);
    g.on[MAHI] = false;
    let mut taxi = 0.0;
    for _ in 0..60 * 40 {
        let f = g.fish;
        let stoop = matches!(g.bird.wing, Wing::Fold { .. } | Wing::Stoop { .. });
        let held = match f.state {
            // ducking: held down through the whole stoop, on the water if need be
            State::Glide | State::Taxi { .. } if duck && stoop => true,
            State::Swim => true,
            State::Taxi { .. } => {
                taxi += 1.0 / 60.0;
                taxi < 0.5
            }
            State::Glide => {
                taxi = 0.0;
                f.vy < 0.0 && g.above() < 0.5
            }
            State::Caught(by) => return Some(by),
        };
        g.step(1.0 / 60.0, held);
        let events = std::mem::take(&mut g.events);
        for e in events {
            if std::env::var_os("FF_DEBUG").is_some() {
                eprintln!(
                    "{:6.2} {e:?} h {:.2} {:?} bird {:?}",
                    g.t,
                    g.above(),
                    g.fish.state,
                    g.bird.wing
                );
            }
        }
    }
    None
}

#[test]
fn the_frigatebird_takes_a_fish_that_flies_on_high() {
    let taken = (1..9)
        .filter(|&s| fly_on(s, false) == Some(By::Bird))
        .count();
    assert!(taken >= 7, "{taken} of 8");
}

#[test]
fn a_fish_that_ducks_its_stoop_gets_away() {
    let taken = (1..9)
        .filter(|&s| fly_on(s, true) == Some(By::Bird))
        .count();
    // (one flying very high when the bird folds can be too high to get down in time)
    assert!(taken <= 2, "{taken} of 8");
}

#[test]
fn nothing_runs_away() {
    let mut g = Game::new(3);
    let mut r = Rng::new(9);
    for i in 0..20_000 {
        let held = r.unit() > 0.5;
        g.step(r.range(0.0, 0.1), held);
        if g.over.is_some_and(|o| o > 1.0) {
            g.reset();
        }
        assert!(
            g.fish.y.is_finite() && g.fish.y.abs() < 40.0,
            "{i} {:?}",
            g.fish
        );
        assert!(g.splashes.len() <= MAX_SPLASHES);
        g.events.clear();
    }
}
