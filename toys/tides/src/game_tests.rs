//! The game's tests (`game.rs`): a follower's flood, a guide left alone, the tides alone.

use super::*;

/// A phone that joins mid-flood and follows the keeper's tide paints the same water: its bay laid at the
/// keeper's moon, its flood caught up and then kept on the same tide.
#[test]
fn followers_flood_alike() {
    let mut keeper = Game::new(19.0, 1);
    let mut line = Line::default();
    let dt = 1.0 / 30.0;
    for _ in 0..(15 * 30) {
        keeper.step(&mut line, dt);
    }
    let mut friend = Game::new(22.0, 1);
    for i in 0..(24 * 30) {
        if i % 15 == 0 {
            friend.follow(World {
                r: keeper.round,
                t: keeper.tau,
                m: keeper.age,
                s: keeper.seed,
                p: 0,
                l: keeper.laid,
                o: 7,
            });
        }
        keeper.step(&mut line, dt);
        friend.step(&mut line, dt);
    }
    let differ = (0..crate::bay::NU * crate::bay::NV)
        .filter(|&c| keeper.bay.wet[c] != friend.bay.wet[c])
        .count();
    let wet = keeper.bay.wet.iter().filter(|w| **w).count();
    assert!(differ * 500 < wet, "{differ} of {wet} cells differ");
}

/// A guide led out past the Sée and then left alone goes back to pull out a walker stuck behind.
#[test]
fn led_then_left() {
    let mut g = Game::new(19.541_666, 1);
    g.mine = Party::new(lane(1));
    g.seat = 1;
    let mut line = Line::default();
    let dt = 1.0 / 24.0;
    let lerp =
        |a: [f32; 2], b: [f32; 2], f: f32| [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
    // the plans' anchors: the Sée's channel where the walk meets it, east of the walk, the Mount's foot
    let ford = (0..crate::bay::NV)
        .map(|j| [0.1, crate::bay::V0 + (j as f32 + 0.5) * crate::bay::dv()])
        .find(|p| p[1] > 1.0 && crate::bay::cell(*p).is_some_and(|c| g.bay.river[c] > 0.2))
        .unwrap_or([0.1, 2.2]);
    let (east, mount) = ([-0.5, 1.6], [0.3, 5.68]);
    let start = g.mine.guide;
    for i in 0..(45 * 24) {
        let t = i as f32 * dt;
        let at = if (4.0..7.0).contains(&t) {
            Some(lerp(start, east, (t - 4.0) / 3.0))
        } else if (8.0..12.0).contains(&t) {
            Some(lerp(east, ford, (t - 8.0) / 4.0))
        } else if (14.0..23.0).contains(&t) {
            Some(lerp(ford, mount, (t - 14.0) / 9.0))
        } else {
            None
        };
        if let Some(p) = at {
            g.lead(p, false);
        }
        g.step(&mut line, dt);
    }
    // left alone after leading, the guide has gone back for whoever the sand took
    assert!(
        !g.mine
            .walkers
            .iter()
            .any(|w| matches!(w.state, State::Stuck(..))),
        "{:?}",
        g.mine.walkers.iter().map(|w| w.state).collect::<Vec<_>>()
    );
}

/// Left alone, at springs, at the mean and at neaps: who gets across in the first tides.
#[test]
fn tides_alone() {
    for age in [0.0, 5.0, 7.4, 19.0, 19.541_666] {
        let mut g = Game::new(age, 1);
        let mut line = Line::default();
        let mut rounds = 0;
        for i in 0..(400 * 30) {
            let ev = g.step(&mut line, 1.0 / 24.0);
            if age == 0.0 && i % 150 == 0 && i < 2000 {
                let w: Vec<String> = g
                    .mine
                    .walkers
                    .iter()
                    .map(|w| format!("{:?}@{:.2},{:.2}", w.state, w.at[0], w.at[1]))
                    .collect();
                println!(
                    "t={} tau={:.2} g={:.2},{:.2} tgt={:?} d={:.2} {:?}",
                    i / 30,
                    g.tau,
                    g.mine.guide[0],
                    g.mine.guide[1],
                    g.mine.target,
                    g.bay.at(g.mine.guide).0,
                    w
                );
            }
            if ev.new_round {
                rounds += 1;
            }
        }
        println!(
            "age {age}: {rounds} tides, across {} of mine, {} of the bay's, range {:.1}",
            g.across,
            g.own_across,
            g.range()
        );
    }
}

/// A friend who drops and comes back takes their party back from the bay (it isn't kept twice, nor its lights
/// counted twice), and my own party walks on from what I last sent them, as it does on their phone.
#[test]
fn a_friend_back_is_one_party() {
    let mut g = Game::new(19.0, 1);
    let mut ev = Events::default();
    let them = Party::new(lane(1));
    let msg = |p: &Party, a: u32| PartyMsg {
        g: wire::metres(p.guide),
        k: p.walkers
            .iter()
            .map(|w| {
                let [x, y] = wire::metres(w.at);
                [x, y, wire::code(w.state)]
            })
            .collect(),
        a,
        n: 1,
    };
    g.sent = Some(msg(&g.mine, 0));
    g.heard(1, &msg(&them, 2), &mut ev);
    g.part_from(|_| true);
    assert_eq!((g.friends.len(), g.left.len()), (0, 1));
    assert!(
        g.mine.idle > IDLE,
        "my party walks on by itself, as theirs does"
    );
    // back: the room says they came before their first message
    g.friend(1);
    g.heard(1, &msg(&them, 2), &mut ev);
    assert_eq!((g.friends.len(), g.left.len()), (1, 0));
    assert_eq!(g.lights(), 2);
}
