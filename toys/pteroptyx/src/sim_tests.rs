use super::*;

fn opening() -> World {
    World::new(crate::opening())
}

fn tap(tick: u64, seq: u32, x: f32) -> Input {
    let (x, y) = What::q([x, 0.42]);
    Input {
        tick,
        key: Key::Seq(seq),
        seat: 1,
        what: What::Tap { x, y, late: 40 },
    }
}

fn hash(w: &mut World) -> u64 {
    let mut s = Snap::default();
    s.take(w.tick, &w.river, &w.bank);
    s.hash
}

#[test]
fn an_input_heard_late_leaves_the_same_river_as_one_heard_on_time() {
    let mut a = opening();
    let mut b = opening();
    a.advance(1000);
    b.advance(1000);
    // a hears of taps as they are played; b a third of a second after each
    let taps = [tap(1010, 0, 0.2), tap(1050, 1, 0.5), tap(1090, 2, 0.8)];
    for k in 1001..=1300u64 {
        for t in taps.iter().filter(|t| t.tick == k) {
            assert!(a.add(*t));
        }
        for t in taps.iter().filter(|t| t.tick + 40 == k) {
            assert!(b.add(*t));
        }
        a.advance(k);
        b.advance(k);
    }
    assert_eq!(hash(&mut a), hash(&mut b));
}

#[test]
fn a_guess_taken_back_for_the_keepers_copy_ends_where_the_keeper_is() {
    let mut keeper = opening();
    let mut me = opening();
    keeper.advance(600);
    me.advance(600);
    let (x, y) = What::q([0.3, 0.4]);
    me.add(Input {
        tick: 610,
        key: Key::Mine(1),
        seat: 1,
        what: What::Tap { x, y, late: 0 },
    });
    let numbered = Input {
        tick: 630,
        key: Key::Seq(0),
        seat: 1,
        what: What::Tap { x, y, late: 170 },
    };
    for k in 601..=900u64 {
        if k == 630 {
            keeper.add(numbered);
        }
        if k == 650 {
            me.forget(1, 1);
            me.add(numbered);
        }
        keeper.advance(k);
        me.advance(k);
    }
    assert_eq!(hash(&mut keeper), hash(&mut me));
}

#[test]
fn a_whole_river_taken_from_the_keeper_keeps_step_with_it() {
    let mut keeper = World::new(River::new(2, 99));
    keeper.advance(5000);
    keeper.advance(5300);
    let snap = keeper.round_now().clone();
    let bytes = snap.bytes();
    let mut me = opening();
    me.advance(70);
    let later = tap(5310, 0, 0.6);
    keeper.add(later);
    let got = Snap::from_bytes(snap.tick, &bytes).unwrap();
    assert!(me.install(got, &[later]));
    for k in 5301..=5500u64 {
        keeper.advance(k);
        me.advance(k);
    }
    assert_eq!(hash(&mut keeper), hash(&mut me));
    assert_eq!(me.river.night, 2);
}

#[test]
fn a_far_clock_is_taken_without_playing_to_it() {
    let mut w = opening();
    w.advance(10);
    w.advance(10_000_000);
    assert_eq!(w.tick, 10_000_000);
    assert!(!w.add(tap(9_000_000, 0, 0.5)));
    w.advance(0);
    assert_eq!(w.tick, 0);
}

#[test]
fn nights_roll_on_as_ticks() {
    let mut w = World::new(River::new(0, 5));
    w.run((HZ as f32 * (crate::river::NIGHT_S + crate::river::DAY_S + 1.0)) as u32);
    assert_eq!(w.river.night, 1);
    assert_eq!(w.river.seed, next_seed(5));
}

#[test]
fn a_snap_at_the_end_of_time_is_taken_without_wrapping() {
    let mut keeper = World::new(River::new(0, 7));
    keeper.advance(500);
    let bytes = keeper.round_now().bytes();
    let mut me = opening();
    me.advance(10);
    let far = u64::MAX - 5;
    assert!(me.install(Snap::from_bytes(far, &bytes).unwrap(), &[]));
    me.advance(u64::MAX);
    me.advance(10);
}
