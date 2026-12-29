//! What a round scores by how it is played: an idle thumb (one tap and nothing), a masher (eight taps a
//! second on one spot of the crown), and a real player (shake, then tip). Effort must clearly win.
//! `cargo test -p olives --release --test scores -- --nocapture` prints each.
use olives::harvest::Harvest;

/// Runs the harvest `secs` with `f` choosing each step's shake and tilt, returning the first player's
/// crate (olives) and when it was set on the cart.
fn round(secs: f32, mut f: impl FnMut(&mut Harvest, f32) -> (f32, f32)) -> (u16, f32) {
    let mut h = Harvest::new(1);
    let mut t = 0.0;
    while t < secs {
        let (level, slope) = f(&mut h, t);
        h.step(1.0 / 120.0, level, slope);
        t += 1.0 / 120.0;
        if let Some(m) = h.marks.first() {
            return (m.held.iter().sum(), t);
        }
    }
    (0, t)
}

#[test]
fn effort_wins() {
    // the picker already working the tree; one tap takes it, then nothing
    let mut tapped = false;
    let idle = round(80.0, |h, t| {
        if t > 14.0 && !tapped {
            tapped = true;
            h.play();
            h.strike([0.0, 2.6]);
        }
        (0.0, 0.0)
    });
    // one tap as the toy opens, then nothing
    let mut first = false;
    let opened = round(80.0, |h, t| {
        if t > 0.5 && !first {
            first = true;
            h.play();
            h.strike([0.0, 2.6]);
        }
        (0.0, 0.0)
    });
    let mut next = 1.0;
    let mash = round(80.0, |h, t| {
        if t >= next {
            next += 0.125;
            h.play();
            h.strike([0.0, 2.6]);
        }
        (0.0, 0.0)
    });
    let played = round(80.0, |_, t| match t {
        t if (1.0..5.0).contains(&t) => (1.2, 0.0),
        t if (5.0..10.0).contains(&t) => (2.6, 0.0),
        t if (11.0..16.0).contains(&t) => (0.0, 0.4),
        _ => (0.0, 0.0),
    });
    println!("idle {idle:?} opened {opened:?} mash {mash:?} played {played:?}");
    assert!(idle.0 < 30, "an untouched tree keeps its olives: {idle:?}");
    assert!(
        opened.0 < 40,
        "an untouched tree keeps its olives: {opened:?}"
    );
    assert!(played.0 > 2 * mash.0.max(1), "{played:?} vs {mash:?}");
    assert!(played.1 < 25.0, "{played:?}");
}

#[test]
fn the_films_two_players() {
    let mut h = Harvest::new(1);
    let mut t = 0.0f32;
    while t < 46.0 {
        let level = if (1.0..5.0).contains(&t) {
            1.2
        } else if (6.0..11.0).contains(&t) {
            2.6
        } else if (30.0..33.5).contains(&t) {
            1.0
        } else {
            0.0
        };
        let slope = if (12.0..18.0).contains(&t) || t > 35.0 {
            0.45
        } else {
            0.0
        };
        if level > 0.0 || slope > 0.0 {
            h.lean();
        }
        h.step(1.0 / 120.0, level, slope);
        t += 1.0 / 120.0;
        if (t * 120.0).round() as i32 % 240 == 0 {
            let mine = h.olives().iter().filter(|o| o.mine).count();
            println!(
                "{t:.0} {:?} playing {} tree {:?} net {:?} crate {:?} mine {mine}",
                h.phase,
                h.playing,
                h.count(olives::tree::At::Tree),
                h.count(olives::tree::At::Net),
                h.crate_held
            );
        }
    }
    println!("{:?}", h.marks);
}
