use super::*;

fn one(kind: Kind, at: [f64; 2], vel: [f64; 2], spin: f64, rules: Physics) -> Canvas {
    let mut c = Canvas::new(rules);
    c.throw(kind, 0, at, at, vel, spin, [0.03, 0.0], 0.0);
    c.step();
    c
}

#[test]
fn a_small_turn_is_a_rotation() {
    let (c, s) = small_turn(0.1);
    assert!((c - 0.1f64.cos()).abs() < 1e-7 && (s - 0.1f64.sin()).abs() < 1e-7);
    assert!(((c * c + s * s) - 1.0).abs() < 1e-12);
}

#[test]
fn the_sag_pulls_a_top_to_the_middle() {
    let mut c = one(
        Kind::Chudaka,
        [0.75 * R, 0.0],
        [0.0, 0.0],
        250.0,
        Physics::default(),
    );
    let start = len(c.tops[0].pos);
    c.run(0.4);
    assert!(len(c.tops[0].pos) < start * 0.8, "{:?}", c.tops[0].pos);
    // stretched flat, a top set down still stays about where it was
    let flat = Physics {
        sag: false,
        ..Physics::default()
    };
    let mut f = one(Kind::Chudaka, [0.75 * R, 0.0], [0.0, 0.0], 250.0, flat);
    f.run(0.4);
    assert!(
        (len(f.tops[0].pos) - start).abs() < 0.03,
        "{:?}",
        f.tops[0].pos
    );
}

#[test]
fn the_axis_precesses_at_mgl_over_spin() {
    let rules = Physics {
        sag: false,
        friction: false,
    };
    let spin = 300.0;
    let mut c = one(Kind::Chudaka, [0.0, 0.0], [0.0, 0.0], spin, rules);
    let s = Kind::Chudaka.shape();
    let omega = s.mass * G * s.com / (s.is * spin);
    let a0 = c.tops[0].tilt;
    c.run(0.5);
    let a1 = c.tops[0].tilt;
    let turned = (a0[0] * a1[1] - a0[1] * a1[0]).atan2(a0[0] * a1[0] + a0[1] * a1[1]);
    assert!(
        (turned - omega * 0.5).abs() < 0.03,
        "turned {turned}, expected {}",
        omega * 0.5
    );
}

#[test]
fn friction_runs_a_top_down_until_it_falls() {
    let mut c = one(
        Kind::Chudaka,
        [0.0, 0.0],
        [0.0, 0.0],
        250.0,
        Physics::default(),
    );
    c.run(40.0);
    assert_eq!(c.tops[0].state, State::Fallen);
    assert!(c.events.iter().any(|e| matches!(e, Event::Fell { i: 0 })));
    // without friction it spins on and on
    let rules = Physics {
        friction: false,
        ..Physics::default()
    };
    let mut f = one(Kind::Chudaka, [0.0, 0.0], [0.0, 0.0], 250.0, rules);
    f.run(40.0);
    assert_eq!(f.tops[0].state, State::Spinning);
    assert!((f.tops[0].spin - 250.0).abs() < 1e-9);
}

#[test]
fn a_well_wound_top_lasts_ten_to_thirty_seconds() {
    let mut c = one(
        Kind::Chudaka,
        [0.0, 0.0],
        [0.0, 0.0],
        300.0,
        Physics::default(),
    );
    let mut fell = None;
    for k in 0..(60.0 / DT) as usize {
        c.step();
        if c.tops[0].state == State::Fallen {
            fell = Some(k as f64 * DT);
            break;
        }
    }
    let t = fell.expect("it fell");
    assert!((10.0..30.0).contains(&t), "fell at {t}");
}

#[test]
fn a_sleeping_top_rises_and_a_slow_one_falls() {
    let mut fast = one(
        Kind::Chudaka,
        [0.0, 0.0],
        [0.0, 0.0],
        250.0,
        Physics::default(),
    );
    fast.tops[0].tilt = [0.2, 0.0];
    fast.run(1.0);
    assert!(len(fast.tops[0].tilt) < 0.2);
    let slow_spin = Kind::Chudaka.sleeps_above() * 0.6;
    let mut slow = one(
        Kind::Chudaka,
        [0.0, 0.0],
        [0.0, 0.0],
        slow_spin,
        Physics::default(),
    );
    slow.tops[0].tilt = [0.2, 0.0];
    slow.run(0.3);
    assert!(
        len(slow.tops[0].tilt) > 0.2 || slow.tops[0].state == State::Fallen,
        "{:?}",
        slow.tops[0]
    );
}

#[test]
fn a_leaning_top_wanders_in_loops() {
    let rules = Physics {
        sag: false,
        ..Physics::default()
    };
    let mut c = one(Kind::Chudaka, [0.0, 0.0], [0.0, 0.0], 280.0, rules);
    c.tops[0].tilt = [0.12, 0.0];
    c.run(0.5);
    let moved = len(c.tops[0].pos);
    assert!(moved > 0.002, "the tip rolled it {moved}");
    assert!(moved < 0.08, "but in loops, not away: {moved}");
}

#[test]
fn a_top_over_the_rim_is_off() {
    let mut c = one(
        Kind::Takao,
        [0.85 * R, 0.0],
        [1.5, 0.0],
        250.0,
        Physics::default(),
    );
    c.run(0.5);
    assert_eq!(c.tops[0].state, State::Off);
    assert!(
        c.events.iter().any(|e| matches!(e, Event::Over { i: 0 })),
        "{:?}",
        c.events
    );
}

#[test]
fn a_throw_landing_past_the_canvas_misses() {
    let mut c = Canvas::new(Physics::default());
    c.throw(
        Kind::Takao,
        0,
        [0.0, 0.2],
        [0.0, -0.16],
        [0.0, -0.3],
        250.0,
        [0.02, 0.0],
        0.2,
    );
    c.run(0.3);
    assert_eq!(c.tops[0].state, State::Off);
    assert!(c.events.iter().any(|e| matches!(e, Event::Missed { i: 0 })));
}

fn clash(kind_a: Kind, kind_b: Kind, spin_b: f64) -> Canvas {
    clash_turned(kind_a, kind_b, spin_b, 0.0)
}

/// Top a thrown at a still top b, b's face turned `turn` (rad) to begin with.
fn clash_turned(kind_a: Kind, kind_b: Kind, spin_b: f64, turn: f64) -> Canvas {
    let rules = Physics {
        sag: false,
        ..Physics::default()
    };
    let mut c = Canvas::new(rules);
    c.throw(
        kind_a,
        0,
        [-0.05, 0.0],
        [-0.05, 0.0],
        [0.5, 0.0],
        280.0,
        [0.005, 0.0],
        0.0,
    );
    c.throw(
        kind_b,
        1,
        [0.0, 0.0],
        [0.0, 0.0],
        [0.0, 0.0],
        spin_b,
        [0.005, 0.0],
        0.0,
    );
    c.tops[1].turn = turn;
    c.run(0.1);
    c
}

#[test]
fn tops_strike_and_their_spins_grind() {
    let c = clash(Kind::Chudaka, Kind::Chudaka, 280.0);
    assert!(c.events.iter().any(|e| matches!(e, Event::Clash { .. })));
    // spun the same way, the rims run against each other: both lose spin, and the struck one is flung
    assert!(c.tops[1].spin < 279.0 && c.tops[0].spin < 279.0);
    assert!(len(c.tops[1].vel) > 0.1);
    // spun opposite ways, the rims run together and grind far less
    let o = clash(Kind::Chudaka, Kind::Chudaka, -280.0);
    let lost_same = 280.0 - c.tops[1].spin;
    let lost_opposite = 280.0 - o.tops[1].spin.abs();
    assert!(lost_opposite < lost_same, "{lost_opposite} vs {lost_same}");
}

#[test]
fn a_slow_top_is_knocked_over_and_a_low_one_holds() {
    let slow = clash(Kind::Takao, Kind::Takao, 40.0);
    assert_eq!(slow.tops[1].state, State::Fallen, "{:?}", slow.tops[1]);
    // the same blow on a filed-down pecha, spinning well, moves its axis less (on the whole: how square
    // the corners meet changes each blow, so over the ways the struck top may be turned)
    let lean = |kind: Kind| {
        (0..12)
            .map(|k| {
                let c = clash_turned(Kind::Chudaka, kind, 160.0, k as f64 * 0.37);
                len(c.tops[1].tilt) + c.tops[1].nut
            })
            .sum::<f64>()
    };
    let (low, tall) = (lean(Kind::Pecha), lean(Kind::Takao));
    assert!(low < tall, "{low} vs {tall}");
}

#[test]
fn the_same_throws_come_out_the_same() {
    let run = || {
        let mut c = clash(Kind::Chudaka, Kind::Pecha, 200.0);
        c.run(5.0);
        c.tops.clone()
    };
    assert_eq!(run(), run());
}

#[test]
fn the_angle_and_sine_are_close_to_the_library_s() {
    for k in 0..64 {
        let a = -3.1 + k as f64 * 0.097;
        let (y, x) = (a.sin() * 2.0, a.cos() * 2.0);
        assert!((angle(y, x) - y.atan2(x)).abs() < 2e-3, "{a}");
        let s = (k as f64 - 32.0) / 40.0;
        assert!((sine(s) - s.sin()).abs() < 1e-6, "{s}");
    }
}
