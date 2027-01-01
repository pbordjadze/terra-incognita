use super::*;
use crate::relay::{JOG, STEP};

fn keeper_and_follower() -> (Relay, Relay) {
    let mut k = Relay::new(0, 4242);
    k.roster(0, &[0, 1]);
    let mut f = Relay::new(0, 1);
    f.roster(1, &[0, 1]);
    (k, f)
}

fn take(net: &mut Net, follower: &mut Relay, msg: &Msg) -> Heard {
    let mut heard = Heard::default();
    let text = serde_json::to_string(msg).unwrap();
    let back: Msg = serde_json::from_str(&text).unwrap();
    net.hear(back, 0, true, false, follower, &mut heard);
    heard
}

#[test]
fn a_follower_takes_the_keepers_world() {
    let (mut k, mut f) = keeper_and_follower();
    let mut net = Net::default();
    for _ in 0..200 {
        k.step(1.0 / 60.0, true, true);
    }
    k.pass_on();
    k.change(2);
    take(&mut net, &mut f, &world_of(&k));
    assert_eq!(f.round, k.round);
    assert_eq!(f.seed, k.seed);
    assert_eq!(f.stage_i, 1);
    assert_eq!(f.stage.name(), k.stage.name());
    assert_eq!(f.changed, k.changed);
    assert_eq!(f.giver.seat, Some(1));
    assert_eq!(f.receiver.seat, Some(0));
    assert!((f.day - k.day).abs() < 0.2);
}

#[test]
fn news_comes_after_the_first_world() {
    let (mut k, mut f) = keeper_and_follower();
    let mut net = Net::default();
    take(&mut net, &mut f, &world_of(&k));
    k.phase = Phase::Pass {
        t: 0.0,
        standing: false,
    };
    k.change(1);
    let h = take(&mut net, &mut f, &world_of(&k));
    assert_eq!(h.pass, Some(1));
    k.pass_on();
    let h = take(&mut net, &mut f, &world_of(&k));
    assert!(h.passed);
}

#[test]
fn a_follower_takes_the_keepers_runners_across_the_stage() {
    let (mut k, mut f) = keeper_and_follower();
    let mut net = Net::default();
    take(&mut net, &mut f, &world_of(&k));
    // the follower is the receiver, out on the road ahead of the hut
    f.receiver.x = LEN + 1.0;
    k.receiver.x = LEN + 0.8;
    k.pass_on();
    take(&mut net, &mut f, &world_of(&k));
    assert_eq!(f.giver.seat, Some(1));
    assert_eq!(f.stage_i, 1);
    assert!((f.giver.x - 0.8).abs() < 0.2, "{}", f.giver.x);
}

#[test]
fn the_keeper_runs_a_friends_runner_by_their_finger() {
    let (mut k, mut f) = keeper_and_follower();
    let mut net = Net::default();
    k.pass_on();
    take(&mut net, &mut f, &world_of(&k));
    // the friend (seat 1) is the giver now; its finger reaches the keeper
    let mut heard = Heard::default();
    net.hear(Msg::Hold { h: true }, 1, false, true, &mut k, &mut heard);
    assert!(k.held(1));
    let x = k.giver.x;
    for _ in 0..60 {
        k.step(STEP, false, true);
    }
    assert!(k.giver.v > JOG * 1.3, "{}", k.giver.v);
    assert!(k.giver.x > x + 1.0);
    // and the follower's guess between worlds runs the same
    let w = world_of(&k);
    take(&mut net, &mut f, &w);
    assert!(f.held(0) == k.held(0));
    let (a, b) = (k.giver.x, f.giver.x);
    for _ in 0..30 {
        k.step(STEP, false, true);
        f.step(STEP, true, false);
    }
    assert!(((k.giver.x - a) - (f.giver.x - b)).abs() < 0.05);
}

#[test]
fn junk_and_mangled_messages_do_nothing() {
    let (k, mut f) = keeper_and_follower();
    let mut net = Net::default();
    let before = (f.round, f.stage_i, f.giver.x);
    for text in [
        "",
        "{",
        "null",
        r#"{"k":"w"}"#,
        r#"{"k":"r","r":0,"s":0,"h":true,"me":{"s":1,"x":1e30,"v":0,"b":0,"st":0,"w":0,"u":0,"o":false}}"#,
        r#"{"k":"r","r":0,"s":0,"h":true,"me":{"s":9,"x":1,"v":0,"b":0,"st":0,"w":0,"u":0,"o":false}}"#,
        r#"{"k":"c","r":0,"s":200,"x":1}"#,
        r#"{"k":"s","i":200,"on":false}"#,
    ] {
        if let Ok(m) = serde_json::from_str::<Msg>(text) {
            let mut heard = Heard::default();
            net.hear(m, 1, true, false, &mut f, &mut heard);
        }
    }
    assert_eq!(before, (f.round, f.stage_i, f.giver.x));
    // a world with its numbers out of range
    let mut w = world_of(&k);
    if let Msg::World { s, .. } = &mut w {
        *s = 99;
    }
    take(&mut net, &mut f, &w);
    assert_eq!(f.stage_i, 0);
    let mut w = world_of(&k);
    if let Msg::World { g, .. } = &mut w {
        g.b = 7.0;
    }
    take(&mut net, &mut f, &w);
    assert_eq!(f.seed, 1);
    // and every world is small enough to send
    assert!(serde_json::to_string(&world_of(&k)).unwrap().len() < MOST_TEXT);
}
