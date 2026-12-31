//! The game without pictures: a go left alone always ends and the next begins; every switch off still
//! ends a go; what's saved comes back; junk restores nothing.
use barkspider::play::{Phase, Play, CATCH_S, DARK_S, DAY_S, TURN_S};

fn play_out(mut p: Play) -> (Play, f64) {
    let mut t = 0.0;
    while !p.turned() && t < DAY_S + CATCH_S + DARK_S + TURN_S + 30.0 {
        p.run(1.0 / 30.0);
        p.events.clear();
        t += 1.0 / 30.0;
    }
    (p, t)
}

#[test]
fn a_go_left_alone_ends() {
    for n in 0..6 {
        for seed in 0..4 {
            let (p, t) = play_out(Play::new(n, 77 + seed, Vec::new(), [true; 3]));
            assert!(
                p.turned(),
                "go {n} seed {seed} still {:?} after {t:.0} s",
                p.phase
            );
            assert!(
                t < DAY_S + DARK_S + TURN_S + 2.0,
                "go {n} seed {seed} took {t:.0} s"
            );
            let next = p.next();
            assert_eq!(next.n, n + 1);
            assert_ne!(next.seed, p.seed);
        }
    }
}

#[test]
fn every_switch_off_still_ends() {
    for off in 0..3 {
        let mut on = [true; 3];
        on[off] = false;
        let (p, _) = play_out(Play::new(1, 5, Vec::new(), on));
        assert!(p.turned(), "switch {off} off: still {:?}", p.phase);
    }
}

#[test]
fn the_opening_has_a_line_out() {
    let p = Play::new(0, 0xDA_2010, Vec::new(), [true; 3]);
    let l = p.line.as_ref().expect("a line on the wind");
    assert!(l.p.len() > 4, "the line is {} pieces", l.p.len());
    assert_eq!(p.phase, Phase::Perch);
}

#[test]
fn junk_restores_nothing() {
    for s in [
        "",
        "bark2",
        "bark2 x y z",
        "bark2 1 2 NaN 4 -",
        "bark2 99999 1 0.5 4 m",
        "nonsense 1 2 3 4 5 6",
    ] {
        assert!(barkspider::keep_restore(s).is_none(), "{s:?} restored");
    }
}

#[test]
fn a_web_comes_back() {
    let mut p = Play::new(0, 0xDA_2010, Vec::new(), [true; 3]);
    let mut t = 0.0;
    while p.phase != Phase::Catch && t < 200.0 {
        p.run(1.0 / 30.0);
        p.events.clear();
        t += 1.0 / 30.0;
    }
    assert_eq!(p.phase, Phase::Catch, "no web in {t:.0} s");
    let saved = barkspider::keep_save(&p);
    let q = barkspider::keep_restore(&saved).expect("restored");
    assert_eq!(q.phase, Phase::Catch);
    assert_eq!(q.n, p.n);
    assert!(q.web.is_some());
}

#[test]
fn a_go_ends_in_one_of_its_endings_before_the_page_turns() {
    use barkspider::play::Ev;
    for seed in 0..6 {
        let mut p = Play::new(0, 300 + seed, Vec::new(), [true; 3]);
        let mut ending = None;
        let mut t = 0.0;
        while !p.turned() && t < 200.0 {
            p.run(1.0 / 30.0);
            for e in p.events.drain(..) {
                if matches!(e, Ev::Won | Ev::Dusk | Ev::Tear) && ending.is_none() {
                    ending = Some(e);
                }
            }
            t += 1.0 / 30.0;
        }
        let e = ending.unwrap_or_else(|| panic!("seed {seed}: the page turned with no ending"));
        if e == Ev::Won {
            assert!(
                p.got.len() >= p.want,
                "won with {} of {}",
                p.got.len(),
                p.want
            );
        }
    }
}

#[test]
fn the_catch_so_far_comes_back() {
    let mut p = Play::new(2, 41, Vec::new(), [true; 3]);
    p.got = vec![barkspider::web::Sort::Mayfly; 3];
    let q = barkspider::keep_restore(&barkspider::keep_save(&p)).expect("restored");
    assert_eq!(q.got.len(), 3);
    assert_eq!(q.want, Play::wanted(2));
}
