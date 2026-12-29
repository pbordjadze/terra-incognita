//! The fight without pictures: the two bulls left to fight alone for a minute under each setting of the
//! rules, counting blows, good blows, clashes and bulls that gave up. `cargo test --release -p giraffes
//! --test sim -- --nocapture` prints them; the test holds that a minute of the bulls alone has good blows
//! and ends rounds with every rule on, and that no number in the fight goes bad.
use giraffes::duel::{Duel, Heard, Mind, ENOUGH};
use toy_kit::seats::Seats;

fn run(on: [bool; 3], seconds: f64) -> (u32, u32, u32, u32) {
    let seats = Seats::facing(2, [393.0, 852.0]);
    let mut d = Duel::new(seats.seat(0).size());
    d.on = on;
    let (mut blows, mut good, mut clashes, mut gives) = (0, 0, 0, 0);
    let dt = 1.0 / 60.0;
    let mut t = 0.0;
    while t < seconds {
        d.step([seats.seat(0), seats.seat(1)], dt, [Mind::Strong; 2]);
        for h in d.heard.drain(..) {
            match h {
                Heard::Blow { power, .. } => {
                    blows += 1;
                    if std::env::var("POWERS").is_ok() {
                        print!("{power:.2} ");
                    }
                    if power >= 1.0 {
                        good += 1;
                    }
                }
                Heard::Clash { .. } => clashes += 1,
                Heard::Gives { .. } => gives += 1,
                Heard::Step { .. } => {}
            }
        }
        if let Some(l) = d.beaten() {
            d.give_up(l);
        }
        if d.bulls.iter().any(|b| b.walk < -2.9) {
            d.new_round();
        }
        for b in &d.bulls {
            assert!(b.th.is_finite() && b.om.is_finite() && b.sway.is_finite());
            assert!(b.hurt <= ENOUGH + 2.0);
        }
        t += dt;
    }
    (blows, good, clashes, gives)
}

#[test]
fn alone() {
    for on in [
        [true; 3],
        [false, true, true],
        [true, false, true],
        [true, true, false],
    ] {
        let (b, g, c, gv) = run(on, 60.0);
        println!("rules {on:?}: {b} blows ({g} good), {c} clashes, {gv} gave up");
    }
    let (_, g, _, gv) = run([true; 3], 60.0);
    assert!(g >= 3 && gv >= 1);
}
