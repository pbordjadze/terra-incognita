use super::*;

fn count(h: &Herd, s: State) -> usize {
    h.b.iter().filter(|a| a.state == s).count()
}

#[test]
fn left_alone_it_crosses_and_waits_again() {
    let mut h = Herd::new(3);
    let mut crossed = 0;
    let mut waits = 0;
    let mut was = h.crossing;
    for _ in 0..(180 * 60) {
        h.run(1.0 / 60.0);
        for e in h.events.drain(..) {
            if let Event::Jump { .. } = e {
                crossed += 1;
            }
        }
        if was && !h.crossing {
            waits += 1;
        }
        was = h.crossing;
        for a in &h.b {
            assert!(a.x.is_finite() && a.z.is_finite() && a.y.is_finite());
        }
    }
    assert!(crossed > 40, "only {crossed} went down in three minutes");
    assert!(waits >= 1, "it never stopped to wait");
    assert!(h.crossings >= 2, "{} crossings", h.crossings);
    assert!(count(&h, State::Plain) > 40);
}

#[test]
fn with_no_following_only_a_few_go() {
    let mut h = Herd::new(5);
    h.on[FOLLOW] = false;
    let mut went = 0;
    for _ in 0..(60 * 60) {
        h.run(1.0 / 60.0);
        went += h
            .events
            .drain(..)
            .filter(|e| matches!(e, Event::Jump { .. }))
            .count();
    }
    let mut f = Herd::new(5);
    let mut went_f = 0;
    for _ in 0..(60 * 60) {
        f.run(1.0 / 60.0);
        went_f += f
            .events
            .drain(..)
            .filter(|e| matches!(e, Event::Jump { .. }))
            .count();
    }
    assert!(went * 3 < went_f, "{went} alone against {went_f} following");
}

#[test]
fn a_held_finger_jumps_and_swims_across() {
    let mut h = Herd::new(7);
    let me = h.me().unwrap();
    h.hold(true);
    let mut states = Vec::new();
    for _ in 0..(40 * 60) {
        h.run(1.0 / 60.0);
        h.events.clear();
        let Some(m) = h.me() else { break };
        if m != me {
            break;
        }
        let s = h.b[m].state;
        if states.last() != Some(&s) {
            states.push(s);
        }
    }
    assert!(states.contains(&State::Down), "{states:?}");
    assert!(states.contains(&State::Swim), "{states:?}");
    assert!(states.contains(&State::Away), "{states:?}");
}

#[test]
fn a_crocodile_never_closes_on_a_persons_animal() {
    let mut h = Herd::new(9);
    for a in &mut h.b {
        if a.state == State::Swim {
            a.enter(State::Gone);
        }
    }
    h.on[FOLLOW] = false;
    let me = h.me().unwrap();
    let home = h.crocs[1].home;
    {
        let a = &mut h.b[me];
        a.x = home[0] - 2.5;
        a.z = home[1];
        a.y = 0.0;
        a.enter(State::Swim);
    }
    for _ in 0..(6 * 60) {
        h.run(1.0 / 60.0);
        let c = h.crocs[1];
        let a = h.b[me];
        if a.state == State::Swim && c.under <= 0.0 {
            // it keeps to its place, whatever the reader's animal does near it
            assert!(
                (c.x - home[0]).hypot(c.z - home[1]) < 3.2,
                "it went for the reader's animal"
            );
        }
    }
}
