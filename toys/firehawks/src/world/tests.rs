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
