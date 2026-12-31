use super::*;

#[test]
fn the_break_arrangement_is_nine_and_nine_round_the_queen_touching() {
    let b = Board::new();
    assert_eq!(b.count(Kind::White), 9);
    assert_eq!(b.count(Kind::Black), 9);
    assert_eq!(b.count(Kind::Queen), 1);
    assert_eq!(b.d[QUEEN].p, [0.0, 0.0]);
    for i in 1..N {
        for j in i + 1..N {
            let (a, c) = (b.d[i].p, b.d[j].p);
            let d = ((a[0] - c[0]).powi(2) + (a[1] - c[1]).powi(2)).sqrt();
            assert!(d >= 2.0 * COIN_R, "{i} and {j} overlap");
        }
        let p = b.d[i].p;
        assert!(
            (p[0] * p[0] + p[1] * p[1]).sqrt() + COIN_R < OUTER_R,
            "within the outer circle"
        );
    }
    // the first row alternates; the Y: straight out from each first-row white is a white
    let first: Vec<_> = (1..N)
        .filter(|&i| {
            let p = b.d[i].p;
            let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
            r > 0.01 && r < 2.5 * COIN_R
        })
        .collect();
    assert_eq!(first.len(), 6);
    assert_eq!(first.iter().filter(|&&i| kind(i) == Kind::White).count(), 3);
}

fn alone(p: [f64; 2], v: [f64; 2]) -> Board {
    let mut b = Board::new();
    for i in 1..N {
        b.lift(i);
    }
    b.strike(p, v);
    b
}

#[test]
fn a_disc_slows_and_stops_and_bare_wood_stops_it_sooner() {
    let mut b = alone([0.0, STRIKER_V], [0.0, 1.0]);
    b.settle(30.0);
    let with = b.d[STRIKER].p[1] - STRIKER_V;
    let mut b = alone([0.0, STRIKER_V], [0.0, 1.0]);
    b.powder = false;
    b.settle(30.0);
    let without = b.d[STRIKER].p[1] - STRIKER_V;
    assert!(
        with > 0.35,
        "on powder it slides most of the way across ({with})"
    );
    assert!(
        without < with * 0.5,
        "without powder far less ({without} vs {with})"
    );
}

#[test]
fn a_cushion_turns_a_disc_back_with_part_of_its_speed() {
    let mut b = alone([0.0, 0.3], [0.0, 1.0]);
    b.hearing = true;
    for _ in 0..240 {
        b.tick();
    }
    let mut hits = Vec::new();
    b.take_hits(&mut hits);
    assert!(hits.iter().any(|h| matches!(h, Hit::Cushion { .. })));
    assert!(b.d[STRIKER].v[1] <= 0.0);
}

#[test]
fn a_straight_shot_pockets_a_carromman_in_line_with_the_pocket() {
    let mut b = Board::new();
    for i in 1..N {
        b.lift(i);
    }
    // a white halfway to the north-east pocket, the striker behind it on the same line
    let w = WHITES.start;
    b.place(w, [0.2, 0.2]);
    let dir = [std::f64::consts::FRAC_1_SQRT_2; 2];
    b.strike([0.1, 0.1], [dir[0] * 2.0, dir[1] * 2.0]);
    b.settle(30.0);
    assert!(!b.d[w].on, "the white fell");
    assert!(b.touched);
    assert_eq!(b.fell[0] as usize, w);
}

#[test]
fn a_stroke_comes_out_the_same_every_time() {
    let run = || {
        let mut b = Board::new();
        b.strike([0.05, STRIKER_V], [0.3, 6.0]);
        b.settle(30.0);
        b.d.map(|d| (d.p, d.on))
    };
    assert_eq!(run(), run());
}

#[test]
fn a_hard_break_scatters_and_everything_comes_to_rest_on_the_board_or_in_a_pocket() {
    let mut b = Board::new();
    b.strike([0.0, STRIKER_V], [0.0, 6.5]);
    b.settle(40.0);
    assert!(!b.moving());
    assert!(b.touched);
    let spread = (1..N)
        .filter(|&i| b.d[i].on)
        .map(|i| (b.d[i].p[0].powi(2) + b.d[i].p[1].powi(2)).sqrt())
        .fold(0.0, f64::max);
    assert!(spread > 0.15, "the break scattered them ({spread})");
    for d in b.d.iter().filter(|d| d.on) {
        assert!(d.p[0].abs() <= HALF && d.p[1].abs() <= HALF);
        assert!(d.p[0].is_finite() && d.p[1].is_finite());
    }
}

#[test]
fn free_near_finds_room_inside_the_outer_circle() {
    let b = Board::new();
    let p = b.free_near([0.0, 0.0], OUTER_R, usize::MAX);
    assert!(b.clear_at(p, COIN_R, usize::MAX));
}
