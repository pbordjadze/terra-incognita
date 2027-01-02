//! The table's tests: the promotion's place, and saving and restoring every state it can be in.
use super::*;
use crate::game::{sq_at, From};

/// The promotion's panel lies right beside the square the piece goes to, inside the board, never over that
/// square, its two faces apart; on a bare board on the chooser's side of it and over no piece; with the
/// pieces as they start, from either seat, every square a piece may promote on (and the rows past the zone).
#[test]
fn the_promotion_has_its_own_place() {
    for size in [
        [390.0, 844.0],
        [1024.0, 1366.0],
        [375.0, 667.0],
        [844.0, 390.0],
    ] {
        let l = Layout::new(size);
        for bare in [false, true] {
            let mut t = Table::new();
            if bare {
                t.game.pos =
                    crate::game::parse_sfen("4k4/9/9/9/9/9/9/9/4K4 b - 1").expect("a position");
            }
            for seat in 0..2 {
                for x in 0..9 {
                    for y in 0..9 {
                        promotion_beside(&t, &l, seat, x, y, size, bare);
                    }
                }
            }
        }
    }
}

fn promotion_beside(
    t: &Table,
    l: &Layout,
    seat: usize,
    x: i32,
    r: i32,
    size: [f64; 2],
    bare: bool,
) {
    // `r` counts the chooser's ranks from the far side: the first three are their zone
    let y = if t.color_of(seat) == Color::Black {
        r
    } else {
        8 - r
    };
    let to = sq_at(x, y).unwrap_or(0);
    let c = Choice {
        plain: Move {
            from: From::Hand(Kind::Silver),
            to,
            promote: false,
        },
        seat,
        piece: Piece::new(Kind::Silver, t.color_of(seat)),
    };
    let (mid, half) = t.choice_panel(l, &c);
    let (hx, hy) = (half[0] + 3.5, half[1] + 3.5);
    let piece = crate::promote::piece_half(l);
    let over = |p: [f64; 2]| {
        (p[0] - mid[0]).abs() < hx + piece[0] - 1e-6 && (p[1] - mid[1]).abs() < hy + piece[1] - 1e-6
    };
    let at = crate::scene::place_at(t, l, Place::Square(to), 0);
    let mine = |p: [f64; 2]| if seat == 0 { p } else { l.mirror(p) };
    assert!(
        !over(at),
        "{size:?} seat {seat} to {to}: over its own square"
    );
    // right beside it: the gap between the panel's frame and the piece under a third of a square
    let gap_x = ((at[0] - mid[0]).abs() - hx - piece[0]).max(0.0);
    let gap_y = ((at[1] - mid[1]).abs() - hy - piece[1]).max(0.0);
    assert!(
        gap_x.max(gap_y) < l.sq[0] * 0.34,
        "{size:?} seat {seat} to {to}: {gap_x} {gap_y} away"
    );
    // inside the board's wood
    let (x0, x1) = (l.grid[0] - l.border, l.grid[0] + l.sq[0] * 9.0 + l.border);
    let (y0, y1) = (l.grid[1] - l.border, l.grid[1] + l.sq[1] * 9.0 + l.border);
    assert!(
        mid[0] - hx >= x0 && mid[0] + hx <= x1 && mid[1] - hy >= y0 && mid[1] + hy <= y1,
        "{size:?} seat {seat} to {to}: off the board"
    );
    if bare {
        for sq in 0..81u8 {
            if t.game.pos.at(sq).is_some() && sq != to {
                let p = crate::scene::place_at(t, l, Place::Square(sq), 0);
                assert!(!over(p), "{size:?} seat {seat} to {to}: over square {sq}");
            }
        }
        // in the zone, on the chooser's side of the square
        if r < 3 {
            assert!(
                mine(mid)[1] > mine(at)[1],
                "{size:?} seat {seat} to {to}: not toward the chooser"
            );
        }
    }
    let [a, b] = t.choice_points(l, &c);
    assert!((a[0] - b[0]).abs() > l.sq[0]);
}

/// Thinks a whole move at once (the tests' clock).
fn at_once(th: &mut Think) -> Option<Move> {
    th.step(u64::MAX / 4)
}

/// The table run on for `secs` seconds from `from`, a frame each 50 ms.
fn run(t: &mut Table, from: f64, secs: f64) -> f64 {
    let mut now = from;
    while now < from + secs {
        now += 0.05;
        t.update(now, &mut at_once);
    }
    now
}

/// A save restored into a fresh table saves the same again, and plays on from the same position.
fn round_trips(t: &Table) {
    let a = t.save();
    let mut fresh = Table::new();
    fresh.restore(&a);
    let b = fresh.save();
    assert_eq!(a, b, "save, restore, save is not a fixed point");
    assert_eq!(fresh.game.pos.hash(), t.game.pos.hash());
    assert_eq!(fresh.game.pos.rules, t.game.pos.rules);
    assert_eq!(fresh.rules, t.rules);
    assert_eq!(fresh.end(), t.end());
    // and restoring it into the table it came from changes nothing
    let mut same = Table::new();
    same.restore(&a);
    same.restore(&b);
    assert_eq!(same.save(), a);
}

#[test]
fn a_save_restores_to_itself_through_a_game() {
    let mut t = Table::new();
    let mut now = 0.0;
    for i in 0..40 {
        now = run(&mut t, now, 1.0);
        round_trips(&t);
        // switches thrown now and then, some of them back again between the same moves
        if i % 7 == 3 {
            let mut r = t.rules;
            r.drops = !r.drops;
            t.set_rules(r);
            round_trips(&t);
        }
        if i % 11 == 5 {
            let mut r = t.rules;
            r.two_pawns = !r.two_pawns;
            t.set_rules(r);
            r.two_pawns = !r.two_pawns;
            t.set_rules(r);
            round_trips(&t);
        }
    }
    assert!(t.game.moves().len() > 10 || t.games > 1, "the toy played");
}

/// A game played with drops, then the drops switched off, restores to the same position (replayed
/// with every rule as it was when each move was made).
#[test]
fn the_switches_are_restored_where_they_were_thrown() {
    let mut t = Table::new();
    for l in ["7g7f", "3c3d", "8h2b+", "3a2b", "B*4e"] {
        let m = Move::from_line(&mut t.game.pos.clone(), l).expect("a move");
        t.commit(m, 0.0, false);
    }
    t.set_rules(Rules {
        drops: false,
        ..Rules::default()
    });
    for l in ["9c9d", "4e3d"] {
        let m = Move::from_line(&mut t.game.pos.clone(), l).expect("a move");
        t.commit(m, 0.0, false);
    }
    assert_eq!(t.game.moves().len(), 7);
    t.set_rules(Rules {
        drops: false,
        forced: false,
        ..Rules::default()
    });
    round_trips(&t);
    let mut r = Table::new();
    r.restore(&t.save());
    assert_eq!(r.game.switches().len(), 2);
    assert!(!r.rules.drops && !r.rules.forced && r.rules.two_pawns);
    // the pawn the bishop took left the game: drops were off by then
    assert_eq!(r.game.pos.hands, t.game.pos.hands);
}

/// A mate restores as a game that is over: it is heard as over, waits for a touch, and a touch begins
/// the next with the sides swapped; the toy never thinks in it.
#[test]
fn a_finished_game_restores_finished() {
    let mut t = Table::new();
    // fool's mate is not to be had in shogi; a quick one the toy finds instead
    let won = r#"{"lines": ["7i6h", "4c4d", "7g7f", "7a6b", "8h4d", "1c1d", "3i4h", "2a1c", "1g1f", "3a4b", "1f1e", "1a1b", "1e1d", "2c2d", "1d1c+", "1b1c", "P*1d", "9c9d", "1d1c+", "9a9c", "1c2b", "6c6d", "2b2c", "P*4f", "2c3c", "6a5b", "3c4b", "5a4b", "4d2b+", "P*3f", "B*3c", "4b4c", "3c4d+", "4c4b", "4d3c"], "rules": {"drops": true, "two_pawns": true, "forced": true}, "bottom": "Black", "human": [true, false], "strength": [1, 0], "games": 3}"#;
    t.restore(won);
    assert!(
        matches!(
            t.end(),
            Some(End::Mate {
                winner: Color::Black
            })
        ),
        "{:?}",
        t.end()
    );
    assert!(t.ended.is_some() && t.mode == Mode::Play);
    round_trips(&t);
    let n = t.game.moves().len();
    let now = run(&mut t, 0.0, 3.0);
    assert_eq!(t.game.moves().len(), n, "nothing is played after the end");
    let l = Layout::new([390.0, 844.0]);
    t.down(&l, 1, [195.0, 800.0], 0, now);
    assert_eq!(t.games, 4);
    assert!(t.end().is_none() && t.ended.is_none());
    assert_eq!(
        t.bottom,
        Color::White,
        "the sides swapped: the toy plays first"
    );
    assert_eq!(t.human, [true, false]);
}

/// The toy thinking when the rules are switched starts again under the new ones, and plays a move they
/// allow.
#[test]
fn the_toy_thinks_again_after_a_switch() {
    let mut t = Table::new();
    let l = Layout::new([390.0, 844.0]);
    // a person takes seat 0 and plays; the toy answers
    t.down(&l, 1, [195.0, 800.0], 0, 0.0);
    let m = Move::from_line(&mut t.game.pos.clone(), "7g7f").expect("a move");
    t.commit(m, 1.0, false);
    // the toy begins to think, a slice
    t.update(2.0, &mut |th: &mut Think| th.step(50));
    t.set_rules(Rules {
        drops: false,
        two_pawns: false,
        forced: false,
    });
    let n = t.game.moves().len();
    run(&mut t, 2.0, 2.0);
    assert_eq!(t.game.moves().len(), n + 1, "the toy answered");
    assert_eq!(t.game.pos.rules, t.rules);
}

/// A switch that leaves the side to move no way out of check ends the game, as a mate.
#[test]
fn a_switch_can_end_the_game() {
    let mut t = Table::new();
    let rules = Rules {
        two_pawns: false,
        ..Rules::default()
    };
    t.set_rules(rules);
    let mut p = crate::game::parse_sfen("4k4/9/9/9/5PPP1/9/3PPP3/3PK3r/3NNN3 b P 1").expect("sfen");
    p.rules = rules;
    t.game = Game::from_position(p);
    assert!(t.end().is_none(), "a pawn may block, two on a file");
    t.set_rules(Rules::default());
    assert!(matches!(
        t.end(),
        Some(End::Mate {
            winner: Color::White
        })
    ));
    assert!(t.ended.is_some(), "the table knows it is over");
}

/// After a game against the toy, the next is begun by a touch from either side; a person at the toy's
/// side takes it by moving its piece on its turn, and the toy stops playing it.
#[test]
fn a_second_player_takes_the_toys_side_in_the_next_game() {
    let mut t = Table::new();
    let l = Layout::new([390.0, 844.0]);
    t.down(&l, 1, [195.0, 800.0], 0, 0.0);
    assert_eq!(t.human, [true, false]);
    t.set_rules(t.rules);
    // the game is over (resigned, as it were: mated by a restore)
    let mut won: serde_json::Value = serde_json::from_str(&t.save()).expect("json");
    won["lines"] = serde_json::json!(["7g7f", "3c3d", "8h2b+", "3a2b", "B*4e"]);
    t.restore(&won.to_string());
    t.ended = Some(0.0);
    // a touch at the far side after the end begins the next game
    t.down(&l, 2, l.mirror([195.0, 800.0]), 1, 3.0);
    assert!(t.ended.is_none());
    let first = t.seat_of(Color::Black);
    // the far seat's pieces moved on its turn: it is a person's now
    let far = t.color_of(1);
    let now = if first == 1 {
        3.0
    } else {
        run(&mut t, 3.0, 3.0)
    };
    assert_eq!(t.game.pos.side, far);
    let mut pos = t.game.pos.clone();
    let m = pos.legal_moves()[0];
    let from = match m.from {
        From::Board(s) => s,
        From::Hand(_) => unreachable!("no hands at the start"),
    };
    let (x, y) = xy(from);
    let (vx, vy) = view(t.bottom, x, y);
    let at = l.cell(vx, vy);
    t.down(&l, 3, at, 1, now + 1.0);
    assert_eq!(t.human, [true, true]);
    let n = t.game.moves().len();
    run(&mut t, now + 1.0, 3.0);
    assert_eq!(
        t.game.moves().len(),
        n,
        "the toy doesn't move a person's side"
    );
}

/// A touch on the toy's piece while it is not the toy's move doesn't take its side: someone playing alone
/// may touch the other pieces to look at them.
#[test]
fn a_touch_off_its_turn_leaves_the_toy_its_side() {
    let mut t = Table::new();
    let l = Layout::new([390.0, 844.0]);
    t.down(&l, 1, [195.0, 800.0], 0, 0.0);
    assert_eq!(t.human, [true, false]);
    assert_eq!(t.seat_of(t.game.pos.side), 0);
    let far = t.color_of(1);
    let sq = (0..81u8)
        .find(|&s| t.game.pos.at(s).is_some_and(|p| p.color == far))
        .expect("a far piece");
    let (x, y) = xy(sq);
    let (vx, vy) = view(t.bottom, x, y);
    t.down(&l, 2, l.cell(vx, vy), 1, 0.5);
    assert_eq!(t.human, [true, false]);
    // but the toy waits a moment on its turn for whoever touched it: they lift its piece and it is theirs
    let mut pos = t.game.pos.clone();
    let m = pos.legal_moves()[0];
    t.play_or_choose(m, 1.0, true);
    let now = run(&mut t, 1.0, 1.5);
    assert_eq!(
        t.game.moves().len(),
        1,
        "the toy waits for the one who touched its piece"
    );
    let mut pos = t.game.pos.clone();
    let reply = pos.legal_moves()[0];
    let From::Board(from) = reply.from else {
        unreachable!("no hands at the start")
    };
    let (x, y) = xy(from);
    let (vx, vy) = view(t.bottom, x, y);
    t.down(&l, 3, l.cell(vx, vy), 1, now);
    assert_eq!(t.human, [true, true]);
}

/// Touched off its turn and then left, the toy plays its move a moment late, and no later.
#[test]
fn a_touch_off_its_turn_only_delays_the_toy() {
    let mut t = Table::new();
    let l = Layout::new([390.0, 844.0]);
    t.down(&l, 1, [195.0, 800.0], 0, 0.0);
    let far = t.color_of(1);
    let sq = (0..81u8)
        .find(|&s| t.game.pos.at(s).is_some_and(|p| p.color == far))
        .expect("a far piece");
    let (x, y) = xy(sq);
    let (vx, vy) = view(t.bottom, x, y);
    t.down(&l, 2, l.cell(vx, vy), 1, 0.5);
    let mut pos = t.game.pos.clone();
    let m = pos.legal_moves()[0];
    t.play_or_choose(m, 1.0, true);
    run(&mut t, 1.0, 8.0);
    assert_eq!(t.human, [true, false]);
    assert_eq!(
        t.game.moves().len(),
        2,
        "the toy moved once the moment passed"
    );
}
