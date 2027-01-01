use super::*;

fn scrambled(night: u32) -> River {
    let mut r = River::new(night, 7);
    let mut rng = Rng(3);
    for f in r.flies.iter_mut() {
        f.phase = rng.f();
        f.out = 0.0;
    }
    r
}

fn run(r: &mut River, seconds: f32) {
    for _ in 0..(seconds * 60.0) as usize {
        r.step(1.0 / 60.0);
    }
}

#[test]
fn a_tree_falls_into_one_rhythm_in_a_few_seconds() {
    let mut r = scrambled(0);
    run(&mut r, 6.0);
    for t in 0..r.trees.len() {
        assert!(r.tree_order(t) > 0.85, "tree {t}: {}", r.tree_order(t));
    }
}

#[test]
fn trees_apart_keep_their_own_rhythms() {
    let mut r = River::new(2, 11);
    run(&mut r, 20.0);
    assert!(
        r.order < ONE,
        "the river fell into one by itself: {}",
        r.order
    );
    assert!(r.won_at.is_none());
}

#[test]
fn without_nudges_a_tree_comes_apart() {
    let mut r = River::new(0, 5);
    for f in r.flies.iter_mut() {
        f.out = 0.0;
    }
    run(&mut r, 4.0);
    let before = r.tree_order(0);
    r.on[0] = false;
    run(&mut r, 8.0);
    assert!(
        r.tree_order(0) < before - 0.2,
        "{before} → {}",
        r.tree_order(0)
    );
}

#[test]
fn seeing_the_whole_river_makes_it_one_by_itself() {
    let mut r = River::new(1, 9);
    r.on[1] = false;
    run(&mut r, 12.0);
    assert!(r.order > ONE, "{}", r.order);
}

/// A steady tapper: on each of tree 0's flashes, a tap in the tree that agrees least with it.
fn tapper_wins(night: u32, seed: u64) -> Option<f32> {
    let mut r = River::new(night, seed);
    let mut was = 0.0;
    let mut rng = Rng(seed);
    for f in 0..(NIGHT_S * 60.0) as usize {
        r.step(1.0 / 60.0);
        let p = r.patches();
        let lead = p[0].0;
        if was > 0.8 && lead < 0.2 {
            let worst = (1..r.trees.len())
                .max_by(|a, b| {
                    toward(p[a * PATCHES_A_TREE].0, lead)
                        .abs()
                        .total_cmp(&toward(p[b * PATCHES_A_TREE].0, lead).abs())
                })
                .unwrap_or(0);
            let ids: Vec<usize> = (0..r.flies.len())
                .filter(|i| r.flies[*i].tree as usize == worst)
                .collect();
            let c = r.flies[ids[(rng.bits() as usize) % ids.len()]].p;
            r.pulse(c, 0.0);
        }
        was = lead;
        if r.won_at.is_some() {
            return Some(f as f32 / 60.0);
        }
    }
    None
}

#[test]
fn a_steady_tapper_brings_the_river_together_before_dawn() {
    for night in 0..3 {
        let at = tapper_wins(night, 21 + night as u64);
        assert!(at.is_some(), "night {night} not won");
        println!("night {night}: won at {:.1} s", at.unwrap_or(0.0));
    }
}

#[test]
fn junk_never_breaks_it() {
    let mut r = River::new(0, 1);
    r.pulse([f32::NAN, 0.3], 0.0);
    r.pulse([0.5, 0.3], f32::INFINITY);
    r.agree(&[(999, 0.3), (0, f32::NAN)], 5.0);
    run(&mut r, 1.0);
    assert!(r
        .flies
        .iter()
        .all(|f| f.phase.is_finite() && (0.0..1.0).contains(&f.phase)));
}

#[test]
fn a_night_ends_and_has_bounded_flies() {
    for n in 0..6 {
        let r = River::new(n, n as u64);
        assert!(
            r.flies.len() <= MOST_FLIES && r.flies.len() > 300,
            "{}",
            r.flies.len()
        );
        assert!(r.trees.len() <= MOST_TREES);
    }
}

/// The tapper's nights over many seeds (`cargo test --release -p pteroptyx --lib spread -- --ignored --nocapture`).
#[test]
#[ignore]
fn spread_of_nights() {
    for night in 0..4 {
        let mut times = Vec::new();
        for seed in 0..12 {
            times.push(tapper_wins(night, seed).map_or(-1.0, |t| (t * 10.0).round() / 10.0));
        }
        let start: Vec<f32> = (0..12).map(|s| River::new(night, s).order).collect();
        println!("night {night}: {times:?}");
        let _ = start;
    }
}

#[test]
fn the_river_keeps_the_same_time_at_any_frame_rate() {
    let beats = |hz: f32| {
        let mut r = River::new(0, 3);
        let mut n = 0;
        for _ in 0..(20.0 * hz) as usize {
            r.step(1.0 / hz);
            n += r.tree_flashes[0];
        }
        n as f32 / r.tree_flies[0] as f32
    };
    let (a, b) = (beats(24.0), beats(120.0));
    assert!(
        (a - b).abs() / b < 0.02,
        "{a} flashes each at 24 Hz, {b} at 120 Hz"
    );
    assert!(
        (b / 20.0 * PERIOD - 1.0).abs() < 0.05,
        "a flash every {} s",
        20.0 / b
    );
}

#[test]
#[ignore]
fn time_a_lay_out() {
    let mut r = River::new(0, 1);
    for n in 0..5 {
        let t = std::time::Instant::now();
        r.lay_out(n, 77 + n as u64);
        println!("night {n}: {} flies, {:?}", r.flies.len(), t.elapsed());
        let t = std::time::Instant::now();
        for _ in 0..60 {
            r.step(1.0 / 60.0);
        }
        println!("  a second of steps {:?}", t.elapsed());
    }
}
