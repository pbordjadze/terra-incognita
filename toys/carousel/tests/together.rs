//! Two phones in one room through the relay in memory (`toy_kit::together::relay`), each stepping the
//! toy's own `Play` at its own frame rate: the friend's phone must show the keeper's boil, slaps and round
//! at the same moment the keeper's does.
//!
//! `cd toys && cargo test -p carousel --test together`

use carousel::play::Play;
use toy_kit::together::{relay::Relay, Ask, Line, Together};

fn game() -> Together {
    Together::new("carousel", 4)
}

struct Phone {
    play: Play,
    line: Line,
    /// frames a second, and the clock's start on this phone (phones' clocks differ)
    fps: f64,
    t0: f64,
    next: f64,
}

impl Phone {
    fn new(fps: f64, t0: f64) -> Phone {
        Phone {
            play: Play::new(3.0),
            line: Line::default(),
            fps,
            t0,
            next: 0.0,
        }
    }
}

/// Run both phones from `from` to `to` (seconds of real time), each frame when its own rate says,
/// handing their words through the relay; `each` sees both phones after every frame.
fn run(
    relay: &mut Relay,
    p: &mut [Phone; 2],
    from: f64,
    to: f64,
    mut each: impl FnMut(f64, &[Phone; 2]),
) {
    let g = game();
    let mut t = from;
    while t <= to {
        for (i, ph) in p.iter_mut().enumerate() {
            if t + 1e-9 >= ph.next {
                ph.next = t + 1.0 / ph.fps;
                let local = ph.t0 + t;
                ph.line.tick(local, Some(&g));
                ph.play.step(&mut ph.line, local);
                for op in ph.line.take_ops() {
                    relay.op(i, op, t);
                }
            }
        }
        for (i, a) in relay.due(t) {
            p[i].line.ask(a, Some(&g));
        }
        each(t, p);
        t += 0.002;
    }
}

fn now(ph: &Phone, t: f64) -> f64 {
    ph.play.now(ph.t0 + t)
}

/// Two phones, each at its own frame rate and on its own clock, in one room by 3 s.
fn room(fa: f64, fb: f64, ta: f64, tb: f64, relay: &mut Relay) -> [Phone; 2] {
    let g = game();
    let mut p = [Phone::new(fa, ta), Phone::new(fb, tb)];
    run(relay, &mut p, 0.0, 0.5, |_, _| {});
    p[0].line.ask(Ask::Start, Some(&g));
    run(relay, &mut p, 0.5, 1.0, |_, _| {});
    let code = p[0].line.code().unwrap().to_string();
    p[1].line.ask(Ask::Join(code), Some(&g));
    run(relay, &mut p, 1.0, 3.0, |_, _| {});
    assert!(p[0].line.keeper() && !p[1].line.keeper());
    assert!(p[1].line.with_friends());
    p
}

const RATES: [(f64, f64, f64, f64); 4] = [
    (60.0, 30.0, 0.0, 517.25),
    (24.0, 60.0, 1000.0, 3.5),
    (120.0, 20.0, 40.0, 40.0),
    (30.0, 120.0, 86_400.0, 0.0),
];

#[test]
fn both_phones_boil_together_at_any_frame_rate() {
    for (fa, fb, ta, tb) in RATES {
        let mut relay = Relay::new(0.12);
        let mut p = room(fa, fb, ta, tb, &mut relay);
        // two rounds: the boil each time breaks on both phones at once
        let mut rises: [Vec<f64>; 2] = [vec![], vec![]];
        let mut was = [false; 2];
        let mut worst = 0.0f64;
        run(&mut relay, &mut p, 3.0, 200.0, |t, p| {
            let b = [
                p[0].play.sea.boiling(now(&p[0], t)),
                p[1].play.sea.boiling(now(&p[1], t)),
            ];
            for i in 0..2 {
                if b[i] > 0.5 && !was[i] {
                    rises[i].push(t);
                }
                was[i] = b[i] > 0.5;
            }
            worst = worst.max((b[0] - b[1]).abs());
        });
        let why = format!("{fa}/{fb} fps, clocks {ta}/{tb}: {rises:?}");
        assert!(rises[0].len() >= 2, "the keeper boiled under twice ({why})");
        assert_eq!(rises[0].len(), rises[1].len(), "{why}");
        for (a, b) in rises[0].iter().zip(&rises[1]) {
            assert!((a - b).abs() < 0.1, "the boil came apart ({why})");
        }
        assert!(
            worst < 0.1,
            "the boils differed by {worst:.2} at once ({why})"
        );
        assert_eq!(p[0].play.sea.round, p[1].play.sea.round, "{why}");
        assert_eq!(p[0].play.sea.phase, p[1].play.sea.phase, "{why}");
    }
}

#[test]
fn a_friends_slap_shows_on_both_phones() {
    for (fa, fb, ta, tb) in RATES {
        let mut relay = Relay::new(0.12);
        let mut p = room(fa, fb, ta, tb, &mut relay);
        run(&mut relay, &mut p, 3.0, 20.0, |_, _| {});
        // the friend slaps, as its tap does
        let n = now(&p[1], 20.0);
        let me = p[1].play.me;
        let a = p[1].play.sea.orcas[me].a;
        p[1].play.sea.orcas[me].slap = n;
        p[1].play.net.slap(&mut p[1].line, a, n);
        let mut seen: [Option<f64>; 2] = [None, None];
        run(&mut relay, &mut p, 20.0, 22.0, |t, p| {
            for i in 0..2 {
                if seen[i].is_none()
                    && p[i]
                        .play
                        .sea
                        .slaps
                        .iter()
                        .any(|s| s.id != 0 && s.by as usize == me)
                {
                    seen[i] = Some(t);
                }
            }
        });
        let why = format!("{fa}/{fb} fps: {seen:?}");
        let (k, f) = (seen[0].expect(&why), seen[1].expect(&why));
        assert!(k - 20.0 < 0.4 && f - 20.0 < 0.6, "{why}");
        let ks: Vec<_> = p[0]
            .play
            .sea
            .slaps
            .iter()
            .filter(|s| s.id != 0)
            .map(|s| (s.id, s.n))
            .collect();
        let fs: Vec<_> = p[1]
            .play
            .sea
            .slaps
            .iter()
            .filter(|s| s.id != 0)
            .map(|s| (s.id, s.n))
            .collect();
        assert_eq!(ks, fs, "{why}");
    }
}
