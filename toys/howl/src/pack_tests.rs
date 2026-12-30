use super::*;

fn run(n: &mut Night, from: f64, to: f64) {
    let mut t = from;
    while t < to {
        t += 1.0 / 30.0;
        n.step(t, 1.0 / 30.0);
    }
}

#[test]
fn the_night_opens_howling_and_goes_round() {
    let mut n = Night::new(7);
    assert_eq!(n.wolves.len(), PACK);
    run(&mut n, 0.0, 3.0);
    assert!(
        n.wolves.iter().any(|w| w.voice.sounding()),
        "the opening is a chorus"
    );
    run(&mut n, 3.0, 120.0);
    assert!(n.rounds >= 2, "rounds go by: {}", n.rounds);
}

#[test]
fn the_place_keeps_off_its_own_notes() {
    let mut n = Night::new(3);
    let mut near = 0;
    let mut both = 0;
    let mut t = 0.0;
    while t < 60.0 {
        t += 1.0 / 30.0;
        n.step(t, 1.0 / 30.0);
        let s: Vec<f32> = n
            .wolves
            .iter()
            .filter(|w| w.voice.level > 0.5)
            .map(|w| w.voice.pitch)
            .collect();
        if s.len() >= 2 {
            both += 1;
            if voice::cents(s[0], s[1]) < UNISON {
                near += 1;
            }
        }
    }
    assert!(both > 30 && near * 5 < both, "{near} of {both} in unison");
    // with the rule off they come together
    n.on[0] = false;
    let (mut near, mut both) = (0, 0);
    while t < 140.0 {
        t += 1.0 / 30.0;
        n.step(t, 1.0 / 30.0);
        let s: Vec<f32> = n
            .wolves
            .iter()
            .filter(|w| w.voice.level > 0.5 && w.voice.since > 1.5)
            .map(|w| w.voice.pitch)
            .collect();
        if s.len() >= 2 {
            both += 1;
            if voice::cents(s[0], s[1]) < UNISON * 2.0 {
                near += 1;
            }
        }
    }
    assert!(both > 10 && near * 2 > both, "{near} of {both} together");
}

#[test]
fn phones_come_and_go_and_the_place_makes_room() {
    let mut n = Night::new(5);
    for s in 1..=4 {
        n.arrive(Who::Pad(s));
    }
    run(&mut n, 0.0, 5.0);
    let place = n.wolves.iter().filter(|w| w.who == Who::Place).count();
    assert_eq!(place, 0, "four phones: the place's wolves walk off");
    assert_eq!(n.wolves.iter().filter(|w| w.number == 3).count(), 1);
    n.heard(2, Some(0.4));
    run(&mut n, 5.0, 6.0);
    assert!(n.wolf(Who::Pad(2)).is_some_and(|w| w.voice.sounding()));
    run(&mut n, 6.0, 8.0);
    assert!(
        n.wolf(Who::Pad(2)).is_some_and(|w| !w.voice.on),
        "no word: the howl ends"
    );
    n.went(1);
    run(&mut n, 8.0, 12.0);
    n.arrive(Who::Pad(1));
    assert_eq!(
        n.wolf(Who::Pad(1)).map(|w| w.number),
        Some(1),
        "back within the while: the same wolf"
    );
    n.went(1);
    run(&mut n, 12.0, 30.0);
    assert!(n.wolves.iter().all(|w| w.who != Who::Pad(1)));
    for s in 0..40 {
        n.arrive(Who::Pad(s));
    }
    assert!(n.wolves.iter().filter(|w| w.who != Who::Place).count() <= PLAYERS);
}

#[test]
fn a_big_sounding_chorus_draws_an_answer() {
    let mut packs = 0;
    for seed in 1..40 {
        let mut n = Night::new(seed);
        n.opening = false;
        n.joined = true;
        let a = n.decide(5.0);
        if a == Answer::Pack {
            packs += 1;
        }
        n.on[2] = false;
        assert_eq!(n.decide(9.0), Answer::None);
    }
    assert!(packs > 25);
}

#[test]
fn doing_nothing_never_beats_trying() {
    // alone, after the opening: no touch, no answer, however long the night goes
    let mut n = Night::new(11);
    n.arrive(Who::Here);
    run(&mut n, 0.0, 60.0);
    assert!(!n.opening, "the opening round is over");
    let before = n.rounds;
    let mut answered = 0;
    let mut t = 60.0;
    while t < 260.0 {
        t += 1.0 / 30.0;
        n.step(t, 1.0 / 30.0);
        if matches!(n.phase, Phase::Heard { answer, .. } if answer != Answer::None) {
            answered += 1;
        }
        assert!(
            n.wolves.iter().all(|w| !w.voice.sounding() || n.t < 62.0),
            "the place's wolves don't howl for you"
        );
    }
    assert!(n.rounds > before && answered == 0, "{answered}");
    // and howling (two held, bent notes, as a phone and you would) draws the pack across
    let mut packs = 0;
    for seed in 1..12 {
        let mut n = Night::new(seed);
        n.arrive(Who::Here);
        n.arrive(Who::Pad(1));
        run(&mut n, 0.0, 60.0);
        let mut t = 60.0;
        let mut heard = false;
        let mut began: Option<f64> = None;
        while t < 150.0 && !heard {
            t += 1.0 / 30.0;
            if began.is_none() && n.joined {
                began = Some(t);
            }
            let s = began.map_or(0.0, |b| (t - b) as f32);
            let howl = !matches!(n.phase, Phase::Heard { .. }) && s < 6.0;
            let bend = 0.06 * (t as f32 * 2.0).sin();
            if let Some(w) = n.wolf(Who::Here) {
                if howl {
                    w.voice.hold(0.3 + bend);
                } else {
                    w.voice.release();
                }
            }
            n.heard(1, howl.then_some(0.7 - bend));
            n.step(t, 1.0 / 30.0);
            heard = matches!(
                n.phase,
                Phase::Heard {
                    answer: Answer::Pack,
                    ..
                }
            );
        }
        packs += heard as u32;
    }
    assert!(packs >= 7, "{packs} of 11 drew the pack");
}

#[test]
fn a_token_touch_does_not_draw_the_pack() {
    // a phone's quick plain tap while the place's wolves sing along: rarely the pack across, far less often
    // than two players holding and bending (above)
    let mut packs = 0;
    for seed in 1..24 {
        let mut n = Night::new(seed);
        n.arrive(Who::Pad(1));
        run(&mut n, 0.0, 60.0);
        let mut t = 60.0;
        let mut tapped: Option<f64> = None;
        let mut heard = false;
        while t < 120.0 && !heard {
            t += 1.0 / 30.0;
            let chorus = matches!(n.phase, Phase::Chorus { .. } | Phase::Call { .. });
            if tapped.is_none() && chorus {
                tapped = Some(t);
            }
            let on = tapped.is_some_and(|a| t - a < 0.5);
            n.heard(1, on.then_some(0.5));
            n.step(t, 1.0 / 30.0);
            heard = matches!(
                n.phase,
                Phase::Heard {
                    answer: Answer::Pack,
                    ..
                }
            );
        }
        packs += heard as u32;
    }
    assert!(packs <= 3, "{packs} of 23 token taps drew the pack");
}
