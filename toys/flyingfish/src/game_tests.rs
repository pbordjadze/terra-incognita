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

/// A thumb: whether it holds now.
type Thumb = fn(&Game, &mut f64) -> bool;

/// The holder: down the whole time.
fn holder(_: &Game, _: &mut f64) -> bool {
    true
}

/// A player: skims up to speed, lets go, drops the tail in on a crest as it comes down, ducks the bird.
fn crester(g: &Game, taxi: &mut f64) -> bool {
    let f = g.fish;
    let stoop = matches!(g.bird.wing, Wing::Fold { .. } | Wing::Stoop { .. });
    match f.state {
        State::Swim => true,
        State::Taxi { most, .. } => {
            *taxi += 1.0 / 60.0;
            f.vx < 18.0 && *taxi < most * 0.8
        }
        State::Glide => {
            *taxi = 0.0;
            let down = f.vy < 0.0 && g.above() < 0.6;
            stoop || (down && (g.sea.crest(f.x, g.t) > CREST || g.above() < 0.12))
        }
        State::Caught(_) => false,
    }
}

/// The metres a thumb's round runs, with everything on (or the round's cap, 120 s).
fn run(seed: u64, thumb: Thumb) -> f64 {
    let mut g = Game::new(seed);
    g.counts = true;
    let mut taxi = 0.0;
    for _ in 0..60 * 120 {
        if g.over.is_some() {
            break;
        }
        let held = thumb(&g, &mut taxi);
        g.step(1.0 / 60.0, held);
        g.events.clear();
    }
    g.distance()
}

fn median(thumb: Thumb) -> f64 {
    let mut d: Vec<f64> = (1..12).map(|s| run(s, thumb)).collect();
    d.sort_by(f64::total_cmp);
    d[d.len() / 2]
}

#[test]
fn holding_down_does_not_pay() {
    let (hold, play) = (median(holder), median(crester));
    eprintln!("holder {hold:.0} m, crester {play:.0} m");
    assert!(hold * 3.0 < play, "holder {hold:.0} m, crester {play:.0} m");
}

#[test]
fn the_pilot_flies_a_fair_round() {
    let mut d: Vec<f64> = (1..12)
        .map(|s| {
            let mut g = Game::new(s);
            let mut p = crate::pilot::Pilot::new(s);
            for _ in 0..60 * 120 {
                if g.over.is_some() {
                    break;
                }
                let held = p.held(&g, 1.0 / 60.0);
                g.step(1.0 / 60.0, held);
                g.events.clear();
            }
            g.distance()
        })
        .collect();
    d.sort_by(f64::total_cmp);
    eprintln!(
        "pilot {:?}",
        d.iter().map(|x| *x as i64).collect::<Vec<_>>()
    );
    assert!(d[d.len() / 2] > 60.0);
}

/// With the dolphinfish off a round still ends: a fish left in the water, or held down sculling and tiring
/// and never flying, dives away, and its distance is the best; one that flies on is not stopped.
#[test]
fn without_the_dolphinfish_a_round_still_ends() {
    for hold in [false, true] {
        let mut g = Game::new(4);
        g.on[MAHI] = false;
        g.counts = true;
        for _ in 0..60 * 8 {
            g.step(1.0 / 60.0, hold);
        }
        assert!(g.over.is_some(), "held {hold}: {:?}", g.fish.state);
        assert!(g.events.contains(&Event::Dived), "held {hold}");
        assert!(
            g.best > 1.0 && g.best <= g.distance(),
            "held {hold}: {}",
            g.best
        );
    }
    let mut g = Game::new(4);
    g.on[MAHI] = false;
    g.on[BIRD] = false;
    let mut taxi = 0.0;
    for _ in 0..60 * 30 {
        let held = crester(&g, &mut taxi);
        g.step(1.0 / 60.0, held);
    }
    assert!(g.over.is_none() && g.distance() > 200.0, "{}", g.distance());
}

/// Without its taxi the fish still leaves the water when it leaps: a hop, not a flight.
#[test]
fn without_its_taxi_it_leaps_clear() {
    let mut g = Game::new(5);
    g.on[TAXI] = false;
    g.on[MAHI] = false;
    g.on[BIRD] = false;
    let (mut top, mut x0, mut x1) = (f64::MIN, None, 0.0);
    for i in 0..60 * 3 {
        g.step(1.0 / 60.0, i < 3);
        if g.fish.state == State::Glide {
            top = top.max(g.above());
            x0.get_or_insert(g.fish.x);
            x1 = g.fish.x;
        }
    }
    let hop = x1 - x0.unwrap_or(x1);
    eprintln!("leap: {top:.2} m high, {hop:.1} m long");
    assert!(top > 0.3 && hop > 2.0 && hop < 15.0, "{top} {hop}");
}
