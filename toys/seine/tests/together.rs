//! Two phones in one room through the relay in memory (`toy_kit::together::relay`), each stepping the
//! toy's own `Play` at its own frame rate and on its own clock: the friend's phone must show the keeper's
//! haul, its phases, who holds the ropes and every pull's mark at the same moments the keeper's does, and a
//! friend who leaves must be seen going on both.
//!
//! `cd toys && cargo test -p seine --test together`

use seine::crew::{self, Presence};
use seine::game::{self, Phase};
use seine::play::Play;
use toy_kit::together::{relay::Relay, Ask, Line, Together};

fn game_id() -> Together {
    Together::new("seine", 4)
}

struct Phone {
    play: Play,
    line: Line,
    /// frames a second, and the clock's start on this phone (phones' clocks differ)
    fps: f64,
    t0: f64,
    next: f64,
    /// pull on every beat, this far from the song's pull (s)
    pulls: Option<f64>,
    pulled: i32,
    /// frames drawn
    frames: u64,
}

impl Phone {
    fn new(fps: f64, t0: f64) -> Phone {
        Phone {
            play: Play::new(),
            line: Line::default(),
            fps,
            t0,
            next: 0.0,
            pulls: None,
            pulled: -10,
            frames: 0,
        }
    }

    fn now(&self, t: f64) -> f64 {
        self.play.now(self.t0 + t)
    }

    /// A finger on the song's pull (as a player would, by ear), once a beat.
    fn finger(&mut self, t: f64) {
        let Some(off) = self.pulls else {
            return;
        };
        let g = &self.play.game;
        if g.ph != Phase::Haul {
            return;
        }
        let (k, d) = game::nearest(g.c);
        if k > self.pulled && d >= off {
            self.pulled = k;
            let local = self.t0 + t;
            self.play.pull(&mut self.line, local);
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
    let g = game_id();
    let mut t = from;
    while t <= to {
        for (i, ph) in p.iter_mut().enumerate() {
            if t + 1e-9 >= ph.next {
                ph.next = t + 1.0 / ph.fps;
                let local = ph.t0 + t;
                ph.line.tick(local, Some(&g));
                ph.finger(t);
                ph.play.step(&mut ph.line, local);
                ph.play.take().for_each(drop);
                ph.frames += 1;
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

/// Two phones, each at its own frame rate and on its own clock, in one room by 3 s.
fn room(fa: f64, fb: f64, ta: f64, tb: f64, relay: &mut Relay) -> [Phone; 2] {
    let g = game_id();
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

/// What a phone shows of the haul that must agree: the net, the phase, who holds each rope.
fn shown(ph: &Phone) -> (u32, Phase, [bool; 4]) {
    let g = &ph.play.game;
    (g.n, g.ph, g.w.map(|s| s.on))
}

#[test]
fn both_phones_haul_the_same_net_at_any_frame_rate() {
    for (fa, fb, ta, tb) in RATES {
        let mut relay = Relay::new(0.12);
        let mut p = room(fa, fb, ta, tb, &mut relay);
        p[0].pulls = Some(0.02);
        p[1].pulls = Some(-0.05);
        let mut changes: [Vec<(f64, u32, Phase)>; 2] = [vec![], vec![]];
        let mut was = [shown(&p[0]), shown(&p[1])];
        let mut worst = 0.0f32;
        let mut apart = 0.0f64;
        let mut worst_c = 0.0f64;
        run(&mut relay, &mut p, 3.0, 160.0, |t, p| {
            for i in 0..2 {
                let s = shown(&p[i]);
                if (s.0, s.1) != (was[i].0, was[i].1) {
                    changes[i].push((t, s.0, s.1));
                }
                was[i] = s;
            }
            if shown(&p[0]) != shown(&p[1]) {
                apart += 0.002;
            } else {
                let dc = (p[0].play.game.c - p[1].play.game.c).abs();
                worst_c = worst_c.max(dc);
                let (a, b) = (p[0].play.game.l, p[1].play.game.l);
                for k in 0..5 {
                    worst = worst.max((a[k] - b[k]).abs());
                }
            }
        });
        let why = format!("{fa}/{fb} fps, clocks {ta}/{tb}");
        assert!(
            changes[0].iter().filter(|c| c.2 == Phase::Catch).count() >= 2,
            "the keeper landed under two nets ({why}): {:?}",
            changes[0]
        );
        assert_eq!(changes[0].len(), changes[1].len(), "{why}: {changes:?}");
        for (a, b) in changes[0].iter().zip(&changes[1]) {
            assert_eq!((a.1, a.2), (b.1, b.2), "{why}");
            assert!(
                (a.0 - b.0).abs() < 0.1,
                "a phase came apart ({why}): {a:?} {b:?}"
            );
        }
        assert!(apart < 1.0, "the phones differed for {apart:.2} s ({why})");
        // (a phone at 20 fps shows a frame up to 50 ms old)
        assert!(
            worst_c < 0.1,
            "the round's clocks differed by {worst_c:.3} s ({why})"
        );
        // (a phone at 20 fps shows a frame up to 50 ms old)
        assert!(
            worst < 0.06,
            "the nets shown differed by {worst:.3} ({why})"
        );
        assert!(p[0].play.game.best >= 8, "{why}: {}", p[0].play.game.best);
    }
}

/// Every mark either phone showed: (seat, when on the shared clock, ms) and the first moment each phone
/// showed it.
fn marks_seen(seen: &mut Vec<(u8, i64, [f64; 2])>, t: f64, p: &[Phone; 2]) {
    for i in 0..2 {
        for m in &p[i].play.game.m {
            let key = (m.t * 1000.0).round() as i64;
            let k = match seen
                .iter()
                .position(|x| x.0 == m.s && (x.1 - key).abs() <= 30)
            {
                Some(k) => k,
                None => {
                    seen.push((m.s, key, [f64::NAN; 2]));
                    seen.len() - 1
                }
            };
            if seen[k].2[i].is_nan() {
                seen[k].2[i] = t;
            }
        }
    }
}

#[test]
fn every_pull_is_marked_on_both_phones() {
    for (fa, fb, ta, tb) in RATES {
        let mut relay = Relay::new(0.12);
        let mut p = room(fa, fb, ta, tb, &mut relay);
        p[0].pulls = Some(0.0);
        p[1].pulls = Some(0.05);
        let mut seen = vec![];
        run(&mut relay, &mut p, 3.0, 40.0, |t, p| {
            marks_seen(&mut seen, t, p)
        });
        let why = format!("{fa}/{fb} fps");
        let by = |s: u8| seen.iter().filter(|m| m.0 == s).count();
        assert!(by(0) >= 8 && by(1) >= 8, "{why}: {seen:?}");
        for m in &seen {
            assert!(
                m.2[0].is_finite() && m.2[1].is_finite(),
                "a mark on one phone only ({why}): {m:?}"
            );
            assert!((m.2[0] - m.2[1]).abs() < 0.3, "{why}: {m:?}");
        }
    }
}

#[test]
fn a_friend_who_leaves_is_seen_going_on_both_phones() {
    for (fa, fb, ta, tb) in RATES {
        let mut relay = Relay::new(0.12);
        let mut p = room(fa, fb, ta, tb, &mut relay);
        run(&mut relay, &mut p, 3.0, 12.0, |_, _| {});
        let why = format!("{fa}/{fb} fps");
        // both phones show both on the ropes
        for ph in &p {
            let n = ph.now(12.0);
            for s in 0..2 {
                assert_eq!(
                    crew::presence(&ph.play.game, s, n),
                    Presence::Coming(1.0),
                    "{why}"
                );
            }
        }
        let net = p[1].play.game.n;
        p[1].line.ask(Ask::Leave, Some(&game_id()));
        let mut going = [None, None];
        run(&mut relay, &mut p, 12.0, 20.0, |t, p| {
            // the keeper sees the friend go; the friend's phone, which left, never sees the keeper's hauler
            // walk off: it is left behind on its own beach
            for (i, s) in [(0usize, 1usize), (1, 0)] {
                let n = p[i].now(t);
                let seen = crew::presence(&p[i].play.game, s, n);
                assert!(
                    !(i == 1 && matches!(seen, Presence::Going(_))),
                    "the phone that left saw its friend walk off ({why}) at {t:.2} s"
                );
                let parted = if i == 0 {
                    matches!(seen, Presence::Going(_))
                } else {
                    matches!(seen, Presence::Behind(_))
                };
                if going[i].is_none() && parted {
                    going[i] = Some(t);
                }
            }
        });
        let (a, b) = (going[0].expect(&why), going[1].expect(&why));
        assert!(a - 12.0 < 0.6 && b - 12.0 < 0.6, "{why}: {going:?}");
        // the friend's phone goes on hauling its net alone, its own place kept
        assert!(p[1].line.keeper(), "{why}");
        assert_eq!(p[1].play.game.n.max(net), p[1].play.game.n, "{why}");
        let n = p[1].now(20.0);
        assert_eq!(
            crew::presence(&p[1].play.game, usize::from(p[1].play.me), n),
            Presence::Coming(1.0),
            "{why}"
        );
    }
}

/// The moments one phone showed something change: (what, when).
type Seen = Vec<((u32, &'static str, u8), f64)>;

fn note(seen: &mut Seen, key: (u32, &'static str, u8), t: f64) {
    if !seen.iter().any(|(k, _)| *k == key) {
        seen.push((key, t));
    }
}

#[test]
fn both_stay_on_the_ropes_and_cheer_and_fill_the_same_basins_through_the_catch() {
    for (fa, fb, ta, tb) in RATES {
        let mut relay = Relay::new(0.12);
        let mut p = room(fa, fb, ta, tb, &mut relay);
        p[0].pulls = Some(0.0);
        p[1].pulls = Some(0.03);
        let why = format!("{fa}/{fb} fps, clocks {ta}/{tb}");
        let mut seen: [Seen; 2] = [vec![], vec![]];
        let mut catches = 0;
        // each frame both phones drew at once: their steps of the shared haul and the basins filled
        let mut frames = [0u64; 2];
        let mut together = 0;
        let mut by_step: Vec<((u32, i64), u8)> = vec![];
        let mut was = Phase::Haul;
        // (the friend has run in and taken the rope by now)
        run(&mut relay, &mut p, 3.0, 4.0, |_, _| {});
        run(&mut relay, &mut p, 4.0, 150.0, |t, p| {
            for (i, ph) in p.iter().enumerate() {
                let g = &ph.play.game;
                let n = ph.now(t);
                // nobody left: both haulers hold their places on both phones the whole time
                for s in 0..2 {
                    assert_eq!(
                        crew::presence(g, s, n),
                        Presence::Coming(1.0),
                        "seat {s} on phone {i} at {t:.2} s ({why}): {:?} {:?}",
                        g.ph,
                        g.w
                    );
                }
                if crew::cheer(g) > 0.5 {
                    note(&mut seen[i], (g.n, "cheer", 0), t);
                }
                for k in 0..g.filled() {
                    note(&mut seen[i], (g.n, "basin", k), t);
                }
                if g.ph == Phase::Set {
                    note(&mut seen[i], (g.n, "empty", 0), t);
                }
            }
            let drew = [p[0].frames != frames[0], p[1].frames != frames[1]];
            frames = [p[0].frames, p[1].frames];
            for ph in p.iter().filter(|_| drew[0] || drew[1]) {
                let g = &ph.play.game;
                if g.ph != Phase::Catch {
                    continue;
                }
                let key = (g.n, g.steps());
                match by_step.iter().find(|(k, _)| *k == key) {
                    Some((_, f)) => assert_eq!(*f, g.filled(), "step {key:?} ({why})"),
                    None => by_step.push((key, g.filled())),
                }
            }
            if drew[0] && drew[1] {
                let (a, b) = (&p[0].play.game, &p[1].play.game);
                let apart = (a.tick() - b.tick()).abs();
                assert!(
                    apart <= 1,
                    "the phones drew {apart} steps apart at {t:.3} s ({why})"
                );
                let (fa, fb) = (a.filled(), b.filled());
                assert!(
                    fa == fb || (apart == 1 && fa.abs_diff(fb) == 1),
                    "basins {fa} and {fb}, {apart} steps apart, at {t:.3} s ({why})"
                );
                if a.ph == Phase::Catch {
                    together += 1;
                }
            }
            let ph = p[0].play.game.ph;
            if ph == Phase::Catch && was != Phase::Catch {
                catches += 1;
            }
            was = ph;
        });
        assert!(catches >= 2, "{why}: {catches} catches");
        assert!(
            together >= 20,
            "{why}: {together} frames drawn together in the catch"
        );
        assert_eq!(seen[0].len(), seen[1].len(), "{why}: {seen:?}");
        for (key, a) in &seen[0] {
            let b = seen[1]
                .iter()
                .find(|(k, _)| k == key)
                .unwrap_or_else(|| panic!("{key:?} on the keeper's phone only ({why})"))
                .1;
            assert!(
                (a - b).abs() < 0.1,
                "{key:?} at {a:.3} s and {b:.3} s ({why})"
            );
        }
        assert!(
            seen[0].iter().filter(|(k, _)| k.1 == "basin").count() >= 16,
            "{why}: {seen:?}"
        );
    }
}
