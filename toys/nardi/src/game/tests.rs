//! A test for every rule.

use super::*;

fn short() -> Rules {
    Rules::default()
}

fn long() -> Rules {
    Rules {
        variant: Variant::Long,
        ..Rules::default()
    }
}

/// A board from (side, point, count) in each side's own numbering.
fn board(v: Variant, men: &[(u8, u8, u8)]) -> Position {
    let mut p = Position::empty();
    let mut on = [0u8; 2];
    for &(side, pt, n) in men {
        p.put(v, side, pt, n as i8);
        on[side as usize] += n;
    }
    // the rest are off
    p.off = [CHECKERS - on[0], CHECKERS - on[1]];
    p
}

/// A game at `pos`, `side` to throw.
fn at(r: Rules, pos: Position, side: u8) -> Game {
    let mut g = Game::new(r);
    g.pos = pos;
    g.side = side;
    g.phase = Phase::Roll;
    g.played = [true; 2];
    g
}

struct Rng(u64);
impl Rng {
    fn die(&mut self) -> u8 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % 6) as u8 + 1
    }
    fn pick(&mut self, n: usize) -> usize {
        self.die();
        (self.0 % n as u64) as usize
    }
}

#[test]
fn starts_whole_with_the_right_pips() {
    let s = Position::start(Variant::Short);
    assert!(s.whole());
    assert_eq!(s.pips(Variant::Short, 0), 167);
    assert_eq!(s.pips(Variant::Short, 1), 167);
    let l = Position::start(Variant::Long);
    assert!(l.whole());
    assert_eq!(l.pips(Variant::Long, 0), 360);
    assert_eq!(l.own(Variant::Long, 1, HEAD), 15);
}

#[test]
fn short_goes_opposite_ways_long_the_same_way() {
    // short: black's 24-point is white's 1-point
    assert_eq!(index(Variant::Short, 1, 24), index(Variant::Short, 0, 1));
    // long: the heads lie across the board, black's 24-point on white's 12-point
    assert_eq!(index(Variant::Long, 1, 24), index(Variant::Long, 0, 12));
    // both go the same way: black's next point is white's next too
    assert_eq!(index(Variant::Long, 1, 23), index(Variant::Long, 0, 11));
}

#[test]
fn the_higher_opening_die_starts_and_a_tie_throws_again() {
    let mut g = Game::new(short());
    assert!(g.opening(4, 4));
    assert_eq!(g.phase, Phase::Opening);
    assert!(g.opening(2, 5));
    assert_eq!(g.phase, Phase::Moving);
    assert_eq!(g.side, 1);
    assert_eq!(g.turn.as_ref().unwrap().dice, [2, 5]);
}

#[test]
fn doubles_are_played_four_times_or_twice_with_the_rule_off() {
    let mut g = at(short(), Position::start(Variant::Short), 0);
    g.roll([2, 2]);
    assert_eq!(g.turn.as_ref().unwrap().target, 4);
    let mut r = short();
    r.doubles_four = false;
    let mut g = at(r, Position::start(Variant::Short), 0);
    g.roll([2, 2]);
    assert_eq!(g.turn.as_ref().unwrap().target, 2);
}

#[test]
fn a_lone_checker_is_hit_to_the_bar_and_must_come_in_first() {
    // white on 13, a lone black checker on white's 9 (black's 16)
    let pos = board(Variant::Short, &[(0, 13, 2), (1, 16, 1), (1, 6, 5)]);
    let mut g = at(short(), pos, 0);
    g.roll([4, 1]);
    let s = g.find(13, 9).unwrap();
    assert!(s.hit);
    assert!(g.step(s));
    assert_eq!(g.pos.bar[1], 1);
    g.step(g.find(13, 12).unwrap());
    assert!(g.end_turn());
    g.roll([3, 5]);
    // black on the bar: every legal step comes from it
    assert!(g.legal().iter().all(|s| s.from == BAR));
    assert!(!g.legal().is_empty());
}

#[test]
fn with_hitting_off_a_lone_checker_holds_its_point() {
    let pos = board(Variant::Short, &[(0, 13, 2), (1, 16, 1), (1, 6, 5)]);
    let mut r = short();
    r.hitting = false;
    let mut g = at(r, pos, 0);
    g.roll([4, 1]);
    assert!(g.find(13, 9).is_none());
}

#[test]
fn two_checkers_hold_a_point() {
    let pos = board(Variant::Short, &[(0, 13, 2), (1, 16, 2), (1, 6, 5)]);
    let mut g = at(short(), pos, 0);
    g.roll([4, 2]);
    assert!(g.find(13, 9).is_none());
    assert!(g.find(13, 11).is_some());
}

#[test]
fn a_closed_board_keeps_the_bar_out_and_the_turn_ends() {
    // black holds white's 19 to 24 (black's 1 to 6); white has one on the bar
    let mut pos = board(
        Variant::Short,
        &[
            (0, 6, 14),
            (1, 1, 2),
            (1, 2, 2),
            (1, 3, 2),
            (1, 4, 2),
            (1, 5, 2),
            (1, 6, 2),
        ],
    );
    pos.bar[0] = 1;
    pos.off[0] = 0;
    assert!(pos.whole());
    let mut g = at(short(), pos, 0);
    g.roll([6, 3]);
    assert!(g.legal().is_empty());
    assert!(g.turn_done());
    assert!(g.end_turn());
    assert_eq!(g.side, 1);
}

#[test]
fn bearing_off_exact_or_from_the_highest_point() {
    let pos = board(Variant::Short, &[(0, 3, 2), (0, 2, 1), (1, 20, 2)]);
    let mut g = at(short(), pos, 0);
    g.roll([6, 3]);
    let l = g.legal();
    // a 6 takes the highest (the 3-point); a 3 takes the 3-point exactly
    assert!(l.contains(&Step {
        from: 3,
        to: OFF,
        die: 6,
        hit: false
    }));
    assert!(l.contains(&Step {
        from: 3,
        to: OFF,
        die: 3,
        hit: false
    }));
    // a 6 may not bear off the 2-point while the 3-point is held
    assert!(!l.contains(&Step {
        from: 2,
        to: OFF,
        die: 6,
        hit: false
    }));
}

#[test]
fn no_bearing_off_until_all_are_home() {
    let pos = board(Variant::Short, &[(0, 3, 2), (0, 8, 1), (1, 20, 2)]);
    let mut g = at(short(), pos, 0);
    g.roll([3, 1]);
    assert!(g.legal().iter().all(|s| s.to != OFF));
}

#[test]
fn both_dice_must_be_used_if_they_can_be() {
    // white on 10 and 7 (the rest on its 1-point), black holding white's 4 and 3. Only the 7 can play the 6
    // (to 1); were it to play the 1 instead (to 6), the 6 could not be played. So the 1 goes from 10.
    let pos = board(
        Variant::Short,
        &[
            (0, 10, 1),
            (0, 7, 1),
            (0, 1, 13),
            (1, 21, 2),
            (1, 22, 2),
            (1, 6, 11),
        ],
    );
    let mut g = at(short(), pos, 0);
    g.roll([6, 1]);
    let l = g.legal();
    assert!(l.contains(&Step {
        from: 10,
        to: 9,
        die: 1,
        hit: false
    }));
    assert!(l.contains(&Step {
        from: 7,
        to: 1,
        die: 6,
        hit: false
    }));
    assert!(!l.iter().any(|s| s.from == 7 && s.to == 6));
    // with the rule off, it may
    let mut r = short();
    r.forced = false;
    let mut g = at(r, pos, 0);
    g.roll([6, 1]);
    assert!(g.legal().iter().any(|s| s.from == 7 && s.to == 6));
}

#[test]
fn if_only_one_die_can_be_played_it_is_the_larger() {
    // white on 13 alone: a 6 (to 7) or a 2 (to 11), but not both (7 then 5 and 11 then 5 blocked)
    let pos = board(
        Variant::Short,
        &[(0, 13, 1), (0, 1, 14), (1, 20, 2), (1, 22, 2), (1, 16, 2)],
    );
    let mut g = at(short(), pos, 0);
    g.roll([6, 4]);
    let t = g.turn.as_ref().unwrap();
    assert_eq!(t.target, 1);
    assert!(t.larger_only);
    assert!(g.legal().iter().all(|s| s.die == 6));
}

#[test]
fn long_nardi_never_hits_and_one_checker_holds_a_point() {
    // black's lone checker on its 20, which is white's 8
    let pos = board(
        Variant::Long,
        &[(0, 12, 2), (0, 24, 13), (1, 20, 1), (1, 24, 14)],
    );
    assert_eq!(index(Variant::Long, 1, 20), index(Variant::Long, 0, 8));
    let mut g = at(long(), pos, 0);
    g.roll([4, 1]);
    assert!(g.find(12, 8).is_none());
}

#[test]
fn long_nardi_takes_one_from_the_head_a_turn() {
    let mut g = at(long(), Position::start(Variant::Long), 0);
    g.roll([5, 2]);
    g.step(g.find(24, 19).unwrap());
    // the second may not leave the head: only the one moved goes on
    assert!(g.legal().iter().all(|s| s.from != HEAD));
}

#[test]
fn long_nardi_first_turn_six_six_takes_two_from_the_head() {
    let mut g = Game::new(long());
    g.side = 0;
    g.phase = Phase::Roll;
    g.roll([6, 6]);
    assert_eq!(g.turn.as_ref().unwrap().limit, 2);
    assert_eq!(g.turn.as_ref().unwrap().target, 2);
    // a later 6-6 takes one
    let mut g = at(long(), Position::start(Variant::Long), 0);
    g.roll([6, 6]);
    assert_eq!(g.turn.as_ref().unwrap().limit, 1);
}

#[test]
fn long_nardi_no_wall_of_six_with_no_one_past_it() {
    // white holds its 18 to 22; a step to 17 would make six in a row. Black's checkers are all behind the
    // wall (black's 24 = white's 12, black moving on from there toward white's 1 is past; behind is white's 13+)
    let pos = board(
        Variant::Long,
        &[
            (0, 22, 1),
            (0, 21, 1),
            (0, 20, 1),
            (0, 19, 1),
            (0, 18, 1),
            (0, 24, 2),
            (0, 23, 8),
            (1, 24, 15),
        ],
    );
    // white's 17..22 is black's 5..10; black's head (24) is behind it: no one past
    let mut g = at(long(), pos, 0);
    g.roll([1, 6]);
    assert!(g.find(23, 17).is_none());
    // one black checker past the wall (black's 3, white's 15) lets it be built
    let mut pos2 = pos;
    pos2.put(Variant::Long, 1, 24, -1);
    pos2.put(Variant::Long, 1, 3, 1);
    let mut g = at(long(), pos2, 0);
    g.roll([1, 6]);
    assert!(g.find(23, 17).is_some());
    // with the rule off it may be built anyway
    let mut r = long();
    r.six_block = false;
    let mut g = at(r, pos, 0);
    g.roll([1, 6]);
    assert!(g.find(23, 17).is_some());
}

#[test]
fn a_mars_scores_two() {
    let pos = board(Variant::Short, &[(0, 1, 1), (1, 20, 15)]);
    let mut p = pos;
    p.off[1] = 0;
    let mut g = at(short(), p, 0);
    g.roll([1, 2]);
    g.step(g.find(1, OFF).unwrap());
    assert_eq!(
        g.phase,
        Phase::Over {
            winner: 0,
            points: 2
        }
    );
    let mut p = board(Variant::Short, &[(0, 1, 1), (1, 20, 14)]);
    p.off[1] = 1;
    let mut g = at(short(), p, 0);
    g.roll([1, 2]);
    g.step(g.find(1, OFF).unwrap());
    assert_eq!(
        g.phase,
        Phase::Over {
            winner: 0,
            points: 1
        }
    );
}

/// A whole game, each side playing a random legal play: its lines, and the game.
fn random_game(r: Rules, seed: u64) -> Game {
    let mut rng = Rng(seed);
    let mut g = Game::new(r);
    while g.phase == Phase::Opening {
        g.opening(rng.die(), rng.die());
    }
    for _ in 0..2000 {
        match g.phase {
            Phase::Over { .. } => break,
            Phase::Roll => {
                g.roll([rng.die(), rng.die()]);
            }
            _ => {}
        }
        while g.phase == Phase::Moving && !g.turn_done() {
            let l = g.legal();
            assert!(g.step(l[rng.pick(l.len())]));
        }
        if g.phase == Phase::Moving {
            assert!(g.end_turn());
        }
        assert!(g.pos.whole());
    }
    g
}

#[test]
fn whole_games_end_and_come_back_from_their_lines() {
    for (i, r) in [short(), long()].into_iter().enumerate() {
        for seed in 1..12u64 {
            let g = random_game(r, seed * 7919 + i as u64);
            assert!(matches!(g.phase, Phase::Over { .. }), "{r:?} {seed}");
            let lines = g.to_lines();
            let back = Game::from_lines(r, &lines).expect("restores");
            assert_eq!(back.pos, g.pos);
            assert_eq!(back.phase, g.phase);
            assert_eq!(back.to_lines(), lines);
        }
    }
}

#[test]
fn a_junk_or_illegal_line_is_refused() {
    let mut g = Game::new(short());
    g.opening(6, 5);
    assert!(Move::from_line("65:24/18,18/13", &g).is_some());
    for bad in [
        "65:24/17,18/13",
        "65:24/18",
        "66:24/18,18/12",
        "xx",
        "",
        "65:bar/20,6/1",
        "77:-",
        "65:24/18,13/8,8/3",
        "o:31",
    ] {
        assert!(Move::from_line(bad, &g).is_none(), "{bad}");
    }
    assert!(Game::from_lines(short(), &["o:65".into(), "65:24/18,18/14".into()]).is_none());
}

#[test]
fn every_play_is_whole_and_distinct() {
    let pos = Position::start(Variant::Short);
    let ps = plays(&pos, &short(), 0, [3, 3], false);
    assert!(ps.iter().all(|p| p.steps.len() == 4));
    let mut ends: Vec<_> = ps.iter().map(|p| p.end).collect();
    let n = ends.len();
    ends.dedup();
    assert_eq!(ends.len(), n);
    // the opening 3-1 has the known count of distinct plays from the start: 16
    let ps = plays(&pos, &short(), 0, [3, 1], false);
    assert_eq!(ps.len(), 16);
}

#[test]
fn turns_round_trip_as_text() {
    let m = Move::Turn {
        dice: [6, 4],
        steps: vec![(BAR, 21), (13, 7), (6, OFF)],
    };
    assert_eq!(m.to_line(), "64:bar/21,13/7,6/off");
    assert_eq!(Move::parse(&m.to_line()), Some(m));
    assert_eq!(Move::parse("o:35"), Some(Move::Opening([3, 5])));
    assert_eq!(
        Move::parse("52:-"),
        Some(Move::Turn {
            dice: [5, 2],
            steps: vec![]
        })
    );
}

/// Prints a kept game a turn or two from a mars, for the plan that shows a game's end
/// (`plans/end.json`'s `restore`): `cargo test -p nardi --release near_a_mars -- --ignored --nocapture`.
#[test]
#[ignore]
fn near_a_mars() {
    for seed in 1..400u64 {
        let g = random_game(short(), seed);
        let Phase::Over { winner, points: 2 } = g.phase else {
            continue;
        };
        let lines = g.to_lines();
        for n in (1..lines.len()).rev() {
            let Some(p) = Game::from_lines(short(), &lines[..n]) else {
                continue;
            };
            let w = winner as usize;
            if p.phase == Phase::Roll && p.side == winner && (12..=13).contains(&p.pos.off[w]) {
                assert_eq!(p.pos.off[1 - w], 0);
                let saved = serde_json::json!({
                    "v": 1, "rules": short(), "next": short(), "strength": 1,
                    "humans": [false, false], "points": [3, 2], "lines": &lines[..n],
                });
                println!("{saved}");
                return;
            }
        }
    }
    panic!("no mars found");
}
