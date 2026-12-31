//! World mode (together.rs's head; together_world.rs): many lines on the relay in memory, as many phones.

use super::relay::{Phone, Relay};
use super::*;

fn world() -> Together {
    Together::world("cranes", 64)
}

fn allowed() -> Line {
    let mut l = Line::default();
    l.allow_world();
    l
}

/// One frame at `now`: each line's ops to the relay (a line with `open[p]` false has its toy closed), and
/// what the relay delivers back.
fn pump(relay: &mut Relay, lines: &mut [Line], open: &[bool], now: f64) {
    let g = world();
    for (p, l) in lines.iter_mut().enumerate() {
        l.tick(now, open[p].then_some(&g));
        for op in l.take_ops() {
            relay.op(p as Phone, op, now);
        }
    }
    for (p, a) in relay.due(now) {
        lines[p].ask(a, open[p].then_some(&g));
    }
}

fn run(relay: &mut Relay, lines: &mut [Line], open: &[bool], from: f64, to: f64) {
    let mut t = from;
    while t <= to {
        pump(relay, lines, open, t);
        t += 1.0 / 30.0;
    }
}

#[test]
fn the_line_stays_shut_unless_the_world_is_allowed() {
    let mut a = Line::default();
    a.tick(0.0, Some(&world()));
    a.tick(1.0, Some(&world()));
    if WORLD {
        assert_eq!(a.state(), State::Opening);
    } else {
        assert!(
            a.take_ops().is_empty(),
            "without the feature, nothing opens"
        );
        assert_eq!(a.state(), State::Alone);
    }
}

#[test]
fn a_world_toy_joins_by_itself_and_leaves_when_it_closes() {
    let mut a = allowed();
    a.tick(0.0, Some(&world()));
    assert_eq!(
        a.take_ops(),
        vec![Op::Open {
            path: "/v1/world-cranes?most=64".into()
        }]
    );
    a.ask(Ask::Got(r#"{"you":0,"here":[0]}"#.into()), Some(&world()));
    assert_eq!(a.state(), State::Open);
    assert_eq!(a.code(), None, "a world has no code");
    // no controls: start, join and leave do nothing to it
    for ask in [Ask::Start, Ask::Join("BKTW".into()), Ask::Leave] {
        a.ask(ask, Some(&world()));
        assert_eq!(a.state(), State::Open);
    }
    assert!(a.take_ops().is_empty());
    a.tick(1.0, None);
    assert_eq!(a.take_ops(), vec![Op::Close]);
    assert_eq!(a.state(), State::Alone);
}

#[test]
fn forty_strangers_share_one_room_and_the_keeper_hands_over() {
    let n = 41;
    let mut lines: Vec<Line> = (0..n).map(|_| allowed()).collect();
    let mut open = vec![false; n];
    let mut relay = Relay::new(0.05);
    for i in 0..n {
        open[i] = true;
        pump(&mut relay, &mut lines, &open, i as f64 * 0.05);
    }
    run(&mut relay, &mut lines, &open, 2.0, 3.0);
    for (i, l) in lines.iter().enumerate() {
        assert_eq!(l.state(), State::Open, "line {i}");
        assert_eq!(l.here().len(), n);
        assert_eq!(l.keeper(), l.me() == Some(0));
    }
    assert_eq!(lines[5].world_words().as_deref(), Some("40 others here"));
    // the keeper's toy closes: the next lowest keeps the world, and everyone hears it went
    let keeper = lines.iter().position(|l| l.me() == Some(0)).unwrap();
    open[keeper] = false;
    run(&mut relay, &mut lines, &open, 3.0, 4.0);
    let next = lines
        .iter()
        .position(|l| l.keeper() && l.state() == State::Open);
    assert_eq!(next.and_then(|i| lines[i].me()), Some(1));
    assert_eq!(
        lines.iter().filter(|l| l.keeper()).count(),
        2,
        "the new keeper and the one alone"
    );
    assert!(lines[7].take_news().contains(&News::Went(0)));
    // a message reaches all the others, never its sender
    lines[9].send("{\"k\":\"call\"}");
    run(&mut relay, &mut lines, &open, 4.0, 4.5);
    let heard = lines
        .iter_mut()
        .enumerate()
        .map(|(i, l)| i != 9 && l.take().iter().any(|m| m.text.contains("call")))
        .filter(|h| *h)
        .count();
    assert_eq!(heard, n - 2);
    // the one who left opens the toy again: a newcomer takes the lowest free seat, and is no longer keeper
    open[keeper] = true;
    run(&mut relay, &mut lines, &open, 4.5, 5.5);
    assert_eq!(
        lines[keeper].me(),
        Some(0),
        "the lowest free seat is the one it left"
    );
}

#[test]
fn a_world_line_paces_its_sends() {
    let mut a = allowed();
    a.tick(0.0, Some(&world()));
    a.ask(Ask::Got(r#"{"you":0,"here":[0,1]}"#.into()), Some(&world()));
    let _ = a.take_ops();
    for i in 0..100 {
        a.send(format!("{i}"));
    }
    let sent = |a: &mut Line| {
        a.take_ops()
            .iter()
            .filter(|o| matches!(o, Op::Send { text } if text != PING_TEXT))
            .count()
    };
    assert_eq!(sent(&mut a), WORLD_BURST as usize);
    a.tick(1.0, Some(&world()));
    for i in 0..100 {
        a.send(format!("{i}"));
    }
    assert_eq!(
        sent(&mut a),
        WORLD_RATE as usize,
        "a second's worth, no more"
    );
}

#[test]
fn a_refused_world_stays_alone_quietly_until_opened_again() {
    let mut a = allowed();
    a.tick(0.0, Some(&world()));
    a.ask(Ask::Got(r#"{"full":true}"#.into()), Some(&world()));
    assert_eq!(a.state(), State::Full);
    let _ = a.take_ops();
    for t in 1..100 {
        a.tick(t as f64, Some(&world()));
    }
    assert!(
        a.take_ops().is_empty(),
        "no asking again while it stays open"
    );
    assert_eq!(a.world_words(), None);
    a.tick(100.0, None);
    a.tick(101.0, Some(&world()));
    assert!(matches!(a.take_ops().as_slice(), [Op::Open { .. }]));
}

#[test]
fn a_lost_world_tries_again_then_gives_up_quietly() {
    let mut a = allowed();
    a.tick(0.0, Some(&world()));
    a.ask(Ask::Got(r#"{"you":3,"here":[0,3]}"#.into()), Some(&world()));
    a.ask(Ask::Closed, Some(&world()));
    assert_eq!(a.state(), State::Lost);
    let _ = a.take_ops();
    let mut opens = 0;
    let mut t = 0.0;
    while t < 400.0 {
        t += 0.5;
        a.tick(t, Some(&world()));
        for op in a.take_ops() {
            if matches!(op, Op::Open { .. }) {
                opens += 1;
                a.ask(Ask::Closed, Some(&world()));
            }
        }
    }
    assert_eq!(opens, TRIES as usize);
    assert_eq!(a.state(), State::Full, "alone, without a word");
}

#[test]
fn junk_from_the_relay_changes_nothing() {
    let mut a = allowed();
    a.tick(0.0, Some(&world()));
    a.ask(
        Ask::Got(r#"{"you":250,"here":[250]}"#.into()),
        Some(&world()),
    );
    assert_eq!(a.state(), State::Opening, "no seat past the room's");
    a.ask(
        Ask::Got(r#"{"you":199,"here":[0,199,201,255]}"#.into()),
        Some(&world()),
    );
    assert_eq!(a.here(), &[0, 199]);
    for j in ["][", r#"{"here":[1e9]}"#, r#"{"from":2,"m":7}"#, "null", ""] {
        a.ask(Ask::Got(j.into()), Some(&world()));
    }
    assert_eq!(a.here(), &[0, 199]);
    assert!(a.take().is_empty());
}

#[test]
fn a_mailbox_alone_is_seat_zero_and_keeper_and_in_a_room_the_line() {
    let mut a = allowed();
    let mut m = Mailbox::new();
    m.send("x".into());
    m.sync(&mut a);
    assert_eq!(
        (m.me(), m.here(), m.keeper(), m.others()),
        (0, vec![0], true, 0)
    );
    a.tick(0.0, Some(&world()));
    a.ask(Ask::Got(r#"{"you":2,"here":[0,2]}"#.into()), Some(&world()));
    a.ask(Ask::Got(r#"{"from":0,"m":"hi"}"#.into()), Some(&world()));
    m.sync(&mut a);
    assert_eq!(
        (m.me(), m.here(), m.keeper(), m.others()),
        (2, vec![0, 2], false, 1)
    );
    assert_eq!(m.take(), vec![(0, "hi".to_string())]);
    m.send("mine".into());
    m.sync(&mut a);
    assert!(a.take_ops().contains(&Op::Send {
        text: "mine".into()
    }));
}

#[test]
fn the_count_is_plain_and_absent_alone() {
    assert_eq!(others_words(0), None);
    assert_eq!(others_words(1).as_deref(), Some("1 other here"));
    assert_eq!(others_words(12).as_deref(), Some("12 others here"));
    assert_eq!(Together::world("Cranes", 255).most, WORLD_MOST);
}
