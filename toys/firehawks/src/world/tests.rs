use super::*;

/// The toy's own pilot flies most of a few minutes without being burnt: the fire leaves a way through.
#[test]
fn the_fire_leaves_a_way_through() {
    let mut deaths = 0;
    let mut metres = 0.0;
    for seed in 1..=6u64 {
        let mut w = World::new(seed, 6.0);
        w.run.thumb(0.0, true);
        for _ in 0..(60 * 120) {
            if w.run.pilot == Pilot::Thumb {
                let x = w.pilot();
                w.run.thumb(x, false);
            }
            w.step(1.0 / 60.0);
            if !w.run.going() {
                deaths += 1;
                metres += w.run.dist;
                // fly again at once
                for _ in 0..40 {
                    w.step(1.0 / 60.0);
                }
                w.run.thumb(0.0, true);
            }
        }
        assert!(w.fire.caught > 50, "the fire should spread (seed {seed})");
    }
    eprintln!(
        "deaths in 12 min of flying: {deaths}, metres per death {}",
        metres / deaths.max(1) as f64
    );
    // the aimed sticks make it a game: even the pilot that sees every flame is burnt every 15-20 s
    assert!(deaths <= 28, "the pilot died {deaths} times in 12 minutes");
}

#[test]
fn prey_is_flushed_and_caught() {
    let mut w = World::new(3, 6.0);
    let mut took = 0;
    for _ in 0..(60 * 60) {
        w.step(1.0 / 60.0);
        took += w
            .events
            .drain(..)
            .filter(|e| matches!(e, Event::Near { .. }))
            .count();
    }
    eprintln!("took {took}");
    assert!(took > 5, "the pilot caught {took} grasshoppers in a minute");
}

/// A thumb that never steers is burnt soon: kites drop fire on the line it holds.
#[test]
fn holding_one_line_is_burnt_soon() {
    let mut runs = Vec::new();
    for seed in 1..=4u64 {
        let mut w = World::new(seed, 6.0);
        w.run.thumb(0.0, true);
        let mut since = 0.0;
        for _ in 0..(60 * 120) {
            w.step(1.0 / 60.0);
            since += 1.0 / 60.0;
            if !w.run.going() {
                runs.push(since);
                since = 0.0;
                for _ in 0..40 {
                    w.step(1.0 / 60.0);
                }
                w.run.thumb(0.0, true);
            }
        }
    }
    let mean = runs.iter().sum::<f64>() / runs.len().max(1) as f64;
    let quick = runs.iter().filter(|s| **s < 1.5).count();
    eprintln!(
        "held still: {} runs, {mean:.1} s a run, {quick} under 1.5 s",
        runs.len()
    );
    assert!(mean < 10.0, "a still thumb lasts {mean:.1} s a run");
    assert!(
        quick * 10 <= runs.len(),
        "{quick} runs ended within 1.5 s of their start"
    );
}

/// Moving at all beats holding still: a thumb that swipes to a new line now and then, blind to the fire,
/// lasts at least as long as one that never moves (the sticks fall on a line held); seeing the fire
/// (the pilot, `the_fire_leaves_a_way_through`) is what makes runs long.
#[test]
fn moving_beats_holding_still() {
    let mean_run = |swipe: bool| {
        let mut runs = Vec::new();
        for seed in 1..=4u64 {
            let mut w = World::new(seed, 6.0);
            let mut rng = crate::rng::Rng::new(seed);
            w.run.thumb(0.0, true);
            let (mut since, mut next) = (0.0, 0.0);
            for _ in 0..(60 * 120) {
                if swipe {
                    next -= 1.0 / 60.0;
                    if next <= 0.0 {
                        w.run.thumb(rng.signed() * 5.0, false);
                        next = 0.4 + rng.unit() * 0.8;
                    }
                }
                w.step(1.0 / 60.0);
                since += 1.0 / 60.0;
                if !w.run.going() {
                    runs.push(since);
                    since = 0.0;
                    for _ in 0..40 {
                        w.step(1.0 / 60.0);
                    }
                    w.run.thumb(0.0, true);
                }
            }
        }
        let quick = runs.iter().filter(|s| **s < 2.0).count();
        eprintln!("{} runs, {quick} under 2 s", runs.len());
        runs.iter().sum::<f64>() / runs.len().max(1) as f64
    };
    let (still, swiping) = (mean_run(false), mean_run(true));
    eprintln!("a run: still {still:.1} s, swiping blind {swiping:.1} s");
    assert!(
        swiping > still,
        "swiping {swiping:.1} s against still {still:.1} s"
    );
}
