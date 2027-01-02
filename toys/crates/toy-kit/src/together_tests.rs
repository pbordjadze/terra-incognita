use super::relay::{Phone, Relay};
use super::*;

fn game() -> Together {
    Together::new("lighthouses", 2)
}

/// Hands each phone's ops to the relay and what the relay delivers back, at `now`.
fn pump(relay: &mut Relay, lines: &mut [&mut Line], now: f64) {
    for (p, l) in lines.iter_mut().enumerate() {
        l.tick(now, Some(&game()));
        for op in l.take_ops() {
            relay.op(p as Phone, op, now);
        }
    }
    for (p, a) in relay.due(now) {
        lines[p].ask(a, Some(&game()));
    }
}

fn run(relay: &mut Relay, lines: &mut [&mut Line], from: f64, to: f64) {
    let mut t = from;
    while t <= to {
        pump(relay, lines, t);
        t += 1.0 / 30.0;
    }
}

#[test]
fn two_phones_meet_by_code_and_talk() {
    let (mut a, mut b) = (Line::default(), Line::default());
    let mut relay = Relay::new(0.08);
    a.tick(1.0, Some(&game()));
    a.ask(Ask::Start, Some(&game()));
    let code = a.code().unwrap().to_string();
    assert_eq!(clean(&code), Some(code.clone()));
    b.ask(Ask::Join(code.to_lowercase()), Some(&game()));
    run(&mut relay, &mut [&mut a, &mut b], 1.0, 2.0);
    assert_eq!(a.state(), State::Open);
    assert_eq!(b.state(), State::Open);
    assert_eq!(a.me(), Some(0));
    assert_eq!(b.me(), Some(1));
    assert_eq!(a.here(), &[0, 1]);
    assert!(a.keeper() && !b.keeper());
    assert!(a.take_news().contains(&News::Came(1)));
    assert_eq!(b.take_news(), vec![News::Joined(1), News::Came(0)]);
    b.send(r#"{"tap":[1,2]}"#);
    run(&mut relay, &mut [&mut a, &mut b], 2.0, 2.5);
    assert_eq!(
        a.take(),
        vec![Msg {
            from: 1,
            text: r#"{"tap":[1,2]}"#.into()
        }]
    );
    assert!(b.take().is_empty(), "no one hears their own");
}

#[test]
fn a_full_room_refuses_and_the_others_carry_on() {
    let (mut a, mut b, mut c) = (Line::default(), Line::default(), Line::default());
    let mut relay = Relay::new(0.05);
    a.ask(Ask::Start, Some(&game()));
    let code = a.code().unwrap().to_string();
    b.ask(Ask::Join(code.clone()), Some(&game()));
    run(&mut relay, &mut [&mut a, &mut b], 0.0, 1.0);
    c.ask(Ask::Join(code), Some(&game()));
    run(&mut relay, &mut [&mut a, &mut b, &mut c], 1.0, 2.0);
    assert_eq!(c.state(), State::Full);
    assert_eq!(a.here(), &[0, 1]);
}

#[test]
fn a_friend_who_drops_is_gone_and_the_next_keeps() {
    let (mut a, mut b) = (Line::default(), Line::default());
    let mut relay = Relay::new(0.05);
    a.ask(Ask::Start, Some(&game()));
    b.ask(Ask::Join(a.code().unwrap().into()), Some(&game()));
    run(&mut relay, &mut [&mut a, &mut b], 0.0, 1.0);
    let _ = (a.take_news(), b.take_news());
    relay.drop_phone(0, 1.0);
    run(&mut relay, &mut [&mut a, &mut b], 1.0, 1.5);
    assert_eq!(b.here(), &[1]);
    assert!(b.keeper(), "the one left keeps the world");
    assert!(b.take_news().contains(&News::Went(0)));
    assert_eq!(a.state(), State::Lost);
    assert_eq!(a.take_news(), vec![News::Parted]);
    // and the dropped phone comes back by itself, to the free seat
    run(&mut relay, &mut [&mut a, &mut b], 1.5, 6.0);
    assert_eq!(a.state(), State::Open);
    assert_eq!(a.here(), &[0, 1]);
}

#[test]
fn a_link_waits_for_its_toy() {
    let mut a = Line::default();
    a.tick(1.0, None);
    a.ask(Ask::Join("bk-tw".into()), None);
    assert_eq!(a.state(), State::Alone);
    a.tick(1.5, Some(&game()));
    assert_eq!(a.state(), State::Opening);
    assert_eq!(
        a.take_ops(),
        vec![Op::Open {
            path: "/v1/lighthouses/BKTW?most=2".into()
        }]
    );
    // the toy put away: the line closes
    a.tick(2.0, None);
    assert_eq!(a.state(), State::Alone);
    assert_eq!(a.take_ops(), vec![Op::Close]);
}

#[test]
fn bad_codes_and_junk_change_nothing() {
    for c in ["", "ABC", "AEIO", "BKTWX", "12 34", "ßßßß"] {
        assert_eq!(clean(c), None, "{c}");
    }
    let mut a = Line::default();
    a.ask(Ask::Start, Some(&game()));
    for junk in [
        "",
        "null",
        "[]",
        "{\"you\":200}",
        "{\"here\":[1,1,1,250]}",
        "{\"from\":0}",
        "\u{0}",
    ] {
        a.ask(Ask::Got(junk.into()), Some(&game()));
    }
    a.ask(
        Ask::Got(r#"{"you":0,"here":[0,0,9,250]}"#.into()),
        Some(&game()),
    );
    assert_eq!(a.here(), &[0]);
    a.send("x".repeat(MOST_TEXT + 1));
    a.send("");
    assert!(a.take_ops().iter().all(|o| !matches!(o, Op::Send { .. })));
}

#[test]
fn a_lent_line_reaches_the_held_toy_and_back() {
    let (mut a, mut b) = (Line::default(), Line::default());
    let mut relay = Relay::new(0.0);
    a.ask(Ask::Start, Some(&game()));
    b.ask(Ask::Join(a.code().unwrap().into()), Some(&game()));
    run(&mut relay, &mut [&mut a, &mut b], 0.0, 0.5);
    let mut inner = Line::default();
    a.lend(&mut inner);
    assert_eq!(inner.me(), Some(0));
    inner.send("hello");
    a.lend(&mut inner);
    run(&mut relay, &mut [&mut a, &mut b], 0.5, 0.7);
    assert_eq!(b.take()[0].text, "hello");
}

#[test]
fn codes_differ() {
    let mut a = Line::default();
    let mut seen = std::collections::BTreeSet::new();
    for i in 0..200 {
        a.tick(i as f64 * 0.37, Some(&game()));
        a.ask(Ask::Start, Some(&game()));
        seen.insert(a.code().unwrap().to_string());
    }
    assert!(seen.len() > 190, "{}", seen.len());
}

#[test]
fn asks_read_as_json() {
    let e = |s: &str| serde_json::from_str::<Ask>(s).unwrap();
    assert_eq!(e(r#""start""#), Ask::Start);
    assert_eq!(e(r#"{"join":"BKTW"}"#), Ask::Join("BKTW".into()));
    assert_eq!(e(r#"{"got":"{}"}"#), Ask::Got("{}".into()));
    assert_eq!(e(r#""closed""#), Ask::Closed);
    assert_eq!(
        serde_json::to_string(&Op::Open {
            path: "/v1/x/BKTW?most=2".into()
        })
        .unwrap(),
        r#"{"op":"open","path":"/v1/x/BKTW?most=2"}"#
    );
    assert_eq!(
        serde_json::to_string(&Op::Close).unwrap(),
        r#"{"op":"close"}"#
    );
}

#[test]
fn a_phone_whose_socket_died_quietly_gets_its_seat_back() {
    let (mut a, mut b) = (Line::default(), Line::default());
    let mut relay = Relay::new(0.05);
    a.ask(Ask::Start, Some(&game()));
    b.ask(Ask::Join(a.code().unwrap().into()), Some(&game()));
    run(&mut relay, &mut [&mut a, &mut b], 0.0, 1.0);
    // b's socket dies with no close reaching the relay: the room of two still holds its seat
    relay.vanish(1, 1.0);
    run(&mut relay, &mut [&mut a, &mut b], 1.0, 8.0);
    assert_ne!(
        b.state(),
        State::Full,
        "a refusal while coming back is tried again"
    );
    assert_eq!(a.here(), &[0, 1], "the relay doesn't know yet");
    // a pings; the dead seat goes quiet, and b's next try takes it
    run(&mut relay, &mut [&mut a, &mut b], 8.0, 70.0);
    assert_eq!(b.state(), State::Open);
    assert_eq!(b.me(), Some(1));
    assert_eq!(a.here(), &[0, 1]);
    assert!(a.take().is_empty(), "pings and pongs are no one's text");
}

#[test]
fn an_open_line_pings_and_the_pong_is_nothing() {
    let mut a = Line::default();
    a.tick(0.0, Some(&game()));
    a.ask(Ask::Start, Some(&game()));
    a.ask(Ask::Got(r#"{"you":0,"here":[0]}"#.into()), Some(&game()));
    let _ = a.take_ops();
    a.tick(PING + 0.5, Some(&game()));
    let ops = a.take_ops();
    assert!(ops.contains(&Op::Send {
        text: PING_TEXT.into()
    }));
    a.ask(Ask::Got("pong".into()), Some(&game()));
    assert!(a.take().is_empty() && a.take_news().iter().all(|n| *n == News::Joined(0)));
}

#[test]
fn a_mistyped_code_says_so_and_an_open_game_ignores_it() {
    let mut a = Line::default();
    a.ask(Ask::Join("AEIO".into()), Some(&game()));
    assert_eq!(
        a.state(),
        State::Full,
        "the frames say: full, or its code is wrong"
    );
    a.ask(Ask::Start, Some(&game()));
    a.ask(Ask::Got(r#"{"you":0,"here":[0]}"#.into()), Some(&game()));
    a.ask(Ask::Join("XX".into()), Some(&game()));
    assert_eq!(a.state(), State::Open);
}

#[test]
fn game_ids_are_the_relays_lowercase() {
    assert_eq!(Together::new("Tides", 2).game, "tides");
    assert_eq!(path("Tides_x", "BKTW", 9), "/v1/tidesx/BKTW?most=8");
}

fn room_game() -> Together {
    Together::room("howl", 12)
}

fn pump_room(relay: &mut Relay, lines: &mut [&mut Line], from: f64, to: f64) {
    let mut t = from;
    while t <= to {
        for (p, l) in lines.iter_mut().enumerate() {
            l.tick(t, Some(&room_game()));
            for op in l.take_ops() {
                relay.op(p as Phone, op, t);
            }
        }
        for (p, a) in relay.due(t) {
            lines[p].ask(a, Some(&room_game()));
        }
        t += 1.0 / 30.0;
    }
}

#[test]
fn a_screen_and_its_pads() {
    let (mut s, mut a, mut b) = (Line::default(), Line::default(), Line::default());
    let mut relay = Relay::new(0.08);
    s.tick(1.0, Some(&room_game()));
    s.ask(Ask::Start, Some(&room_game()));
    assert_eq!(s.role(), Role::Screen);
    let join = s.join().expect("the screen shows how to join");
    assert!(join.url.ends_with(&format!("#howl/{}", join.code)));
    assert!(join.side() >= 21 && join.qr.iter().all(|r| r.len() == join.side()));
    assert!(
        join.dark(0, 0) && !join.dark(-1, 0),
        "a finder pattern's corner"
    );
    let code = s.code().unwrap().to_string();
    a.ask(Ask::Join(code.clone()), Some(&room_game()));
    b.ask(Ask::Join(code), Some(&room_game()));
    pump_room(&mut relay, &mut [&mut s, &mut a, &mut b], 1.0, 2.0);
    assert_eq!((a.role(), b.role()), (Role::Pad, Role::Pad));
    assert!(s.keeper() && !a.keeper() && !b.keeper());
    assert_eq!(a.screen(), s.me());
    assert_eq!(s.pads().count(), 2);
    assert!(a.join().is_none(), "a pad shows no code");
    // a pad speaks to the screen only, the screen to every pad
    a.send("left");
    s.send("dawn");
    pump_room(&mut relay, &mut [&mut s, &mut a, &mut b], 2.0, 2.5);
    assert_eq!(
        s.take().iter().map(|m| &m.text[..]).collect::<Vec<_>>(),
        ["left"]
    );
    assert_eq!(a.take().len(), 1);
    assert_eq!(
        b.take().iter().map(|m| &m.text[..]).collect::<Vec<_>>(),
        ["dawn"]
    );
    // the screen's line drops: the pads wait, and it comes back as the screen
    relay.drop_phone(0, 2.6);
    pump_room(&mut relay, &mut [&mut s, &mut a, &mut b], 2.6, 3.0);
    assert_eq!(a.screen(), None);
    assert_eq!(a.role(), Role::Pad);
    pump_room(&mut relay, &mut [&mut s, &mut a, &mut b], 3.0, 9.0);
    assert_eq!(s.state(), State::Open);
    assert_eq!(s.role(), Role::Screen);
    assert_eq!(a.screen(), s.me());
    assert!(s.keeper());
}

#[test]
fn the_newest_screen_is_the_screen() {
    let (mut s, mut t) = (Line::default(), Line::default());
    let mut relay = Relay::new(0.05);
    s.tick(1.0, Some(&room_game()));
    s.ask(Ask::Start, Some(&room_game()));
    pump_room(&mut relay, &mut [&mut s, &mut t], 1.0, 1.5);
    // (a second device asks to be the screen of the same room)
    t.ask(Ask::Join(s.code().unwrap().to_string()), Some(&room_game()));
    t.as_screen = true;
    t.ops.clear();
    t.ops.push(Op::Open {
        path: screen::path("howl", s.code().unwrap(), 12, true),
    });
    pump_room(&mut relay, &mut [&mut s, &mut t], 1.5, 2.5);
    assert_eq!(t.role(), Role::Screen);
    assert_eq!(s.role(), Role::Pad, "the earlier screen plays as a pad");
    assert!(t.keeper() && !s.keeper());
}

#[test]
fn friends_rooms_are_as_they_were() {
    assert_eq!(
        path("lighthouses", "BCDF", 99),
        "/v1/lighthouses/BCDF?most=8"
    );
    let w: Wire = serde_json::from_str(r#"{"you":1,"here":[0,1]}"#).unwrap();
    assert_eq!(w.screen, None);
    let mut a = Line::default();
    a.tick(1.0, Some(&game()));
    a.ask(Ask::Start, Some(&game()));
    assert_eq!(a.role(), Role::Alone);
    assert!(a.join().is_none());
}
