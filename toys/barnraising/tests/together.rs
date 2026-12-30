//! Two phones in one room through the relay in memory (`toy_kit::together::relay`), each stepping the
//! toy's own `Play` at its own frame rate and on its own clock, each player heaving on the calls they
//! hear and driving pegs: both phones must show the bent at the same angle at the same step, and show
//! the same happenings (every heave, peg, bind, slip, stage and bell, by whom) within a moment of each
//! other; a friend who leaves goes on both phones, and the neighbours take their side.
//!
//! `cd toys && cargo test -p barnraising --test together`

use barnraising::game::{Ev, Stage, NONE};
use barnraising::play::Play;
use std::collections::HashMap;
use toy_kit::together::{relay::Relay, Ask, Line, Together};

fn game() -> Together {
    Together::new("barnraising", 4)
}

struct Phone {
    play: Play,
    line: Line,
    fps: f64,
    t0: f64,
    next: f64,
    last: f64,
    /// what this phone showed, and when (real seconds)
    shown: Vec<(f64, Ev)>,
    next_peg: f64,
    /// heaves this player makes this late after the call (seconds)
    late: f64,
    playing: bool,
}

impl Phone {
    fn new(fps: f64, t0: f64, late: f64) -> Phone {
        Phone {
            play: Play::new(),
            line: Line::default(),
            fps,
            t0,
            next: 0.0,
            last: t0,
            shown: vec![],
            next_peg: 0.0,
            late,
            playing: true,
        }
    }

    /// A player's touch, as they would: a heave as the call comes, a peg now and then.
    fn touch(&mut self, t: f64, first: bool) {
        if !self.playing {
            return;
        }
        let g = &self.play.game;
        match g.stage {
            Stage::Raise => {
                let (_, d) = barnraising::game::Game::call_near(g.clock);
                if (f64::from(d) - self.late).abs() < 0.6 / self.fps.min(60.0) + 0.02 {
                    self.play.heave(&mut self.line);
                }
            }
            Stage::Peg if t >= self.next_peg && g.since > 0.3 => {
                let open: Vec<usize> = g.open_pegs().collect();
                let pick = if first { open.first() } else { open.last() };
                if let Some(&i) = pick {
                    self.play.peg(&mut self.line, i);
                    self.next_peg = t + 0.45;
                }
            }
            _ => {}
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
                ph.touch(t, i == 0);
                let dt = local - ph.last;
                ph.last = local;
                ph.play.update(&mut ph.line, local, dt);
                let evs: Vec<Ev> = ph.play.take_events().collect();
                for e in evs {
                    if !matches!(e, Ev::Call(_)) {
                        ph.shown.push((t, e));
                    }
                }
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

fn room(fa: f64, fb: f64, ta: f64, tb: f64, relay: &mut Relay) -> [Phone; 2] {
    let g = game();
    let mut p = [Phone::new(fa, ta, 0.03), Phone::new(fb, tb, 0.12)];
    run(relay, &mut p, 0.0, 0.5, |_, _| {});
    p[0].line.ask(Ask::Start, Some(&g));
    run(relay, &mut p, 0.5, 1.0, |_, _| {});
    let code = p[0].line.code().unwrap().to_string();
    p[1].line.ask(Ask::Join(code), Some(&g));
    run(relay, &mut p, 1.0, 3.0, |_, _| {});
    assert!(p[0].line.keeper() && !p[1].line.keeper());
    assert!(p[1].line.with_friends());
    for ph in p.iter_mut() {
        ph.shown.clear();
    }
    p
}

const RATES: [(f64, f64, f64, f64); 4] = [
    (60.0, 30.0, 0.0, 517.25),
    (24.0, 60.0, 1000.0, 3.5),
    (120.0, 20.0, 40.0, 40.0),
    (30.0, 120.0, 86_400.0, 0.0),
];

/// A happening as both phones should show it.
fn key(e: &Ev) -> (u8, u8, u8) {
    match *e {
        Ev::Heave { by, side, good, .. } => (1, by, side * 2 + u8::from(good)),
        Ev::Peg { i, by } => (2, i, by),
        Ev::Bind { side } => (3, side, 0),
        Ev::Slip => (4, 0, 0),
        Ev::Stood => (5, 0, 0),
        Ev::Brace => (6, 0, 0),
        Ev::Stage(s) => (7, s.code(), 0),
        Ev::Bell => (8, 0, 0),
        Ev::Day => (9, 0, 0),
        Ev::Call(_) => (0, 0, 0),
    }
}

/// Every happening one phone showed, matched to the other's: the same ones, in the same order of kind,
/// each within `most` seconds.
fn same_happenings(a: &[(f64, Ev)], b: &[(f64, Ev)], until: f64, most: f64, why: &str) {
    let a: Vec<_> = a.iter().filter(|x| x.0 < until).collect();
    let mut used = vec![false; b.len()];
    for (t, e) in &a {
        let k = key(e);
        let m = b
            .iter()
            .enumerate()
            .position(|(j, (tb, eb))| !used[j] && key(eb) == k && (tb - t).abs() < most);
        let Some(j) = m else {
            panic!("{e:?} at {t:.2} on one phone only ({why})");
        };
        used[j] = true;
    }
    let extra: Vec<_> = b
        .iter()
        .zip(&used)
        .filter(|((t, _), u)| !**u && *t < until - most)
        .collect();
    assert!(
        extra.is_empty(),
        "shown on one phone only: {extra:?} ({why})"
    );
}

#[test]
fn both_phones_raise_the_same_frame_at_any_frame_rate() {
    for (fa, fb, ta, tb) in RATES {
        let mut relay = Relay::new(0.12);
        let mut p = room(fa, fb, ta, tb, &mut relay);
        let mut kept: HashMap<u64, [f32; 2]> = HashMap::new();
        let (mut frames, mut close, mut worst) = (0u32, 0u32, 0.0f32);
        let mut stages: [Vec<(u32, u8, u8)>; 2] = [vec![], vec![]];
        run(&mut relay, &mut p, 3.0, 120.0, |_, p| {
            let k = &p[0].play.game;
            kept.insert(k.total, k.th);
            let f = &p[1].play.game;
            if let Some(th) = kept.get(&f.total) {
                frames += 1;
                let d = (th[0] - f.th[0]).abs().max((th[1] - f.th[1]).abs());
                worst = worst.max(d);
                if d < 0.5 {
                    close += 1;
                }
            }
            for i in 0..2 {
                let g = &p[i].play.game;
                let s = (g.day, g.bent, g.stage.code());
                if stages[i].last() != Some(&s) {
                    stages[i].push(s);
                }
            }
        });
        let why = format!("{fa}/{fb} fps, clocks {ta}/{tb}");
        assert!(frames > 1000, "{why}");
        assert!(
            f64::from(close) / f64::from(frames) > 0.9,
            "the bent's angle agreed at only {close} of {frames} steps ({why})"
        );
        assert!(
            worst < 8.0,
            "the bent's angles differed by {worst:.1}° ({why})"
        );
        assert!(stages[0].len() > 10, "{why}: {:?}", stages[0]);
        // the same stages in the same order (the follower a moment behind at the run's end)
        let n = stages[0].len().min(stages[1].len());
        assert!(stages[0].len().abs_diff(stages[1].len()) <= 1, "{why}");
        assert_eq!(stages[0][..n], stages[1][..n], "{why}");
        // a peg both players struck at once is the keeper's: the friend's own strike on it is theirs alone
        let contested = |t: f64, i: u8| {
            p[0].shown.iter().any(|(tk, e)| {
                matches!(e, Ev::Peg { i: j, by: 0 } if *j == i) && (tk - t).abs() < 0.6
            })
        };
        let friend: Vec<(f64, Ev)> = p[1]
            .shown
            .iter()
            .copied()
            .filter(|&(t, e)| !matches!(e, Ev::Peg { i, by: 1 } if contested(t, i)))
            .collect();
        let keeper: Vec<(f64, Ev)> = p[0].shown.clone();
        same_happenings(&keeper, &friend, 119.0, 0.6, &why);
        same_happenings(&friend, &keeper, 119.0, 0.6, &why);
        let heaves = |ph: &Phone, by: u8| {
            ph.shown
                .iter()
                .filter(|(_, e)| matches!(e, Ev::Heave { by: b, .. } if *b == by))
                .count()
        };
        assert!(heaves(&p[0], 1) > 10 && heaves(&p[1], 0) > 10, "{why}");
        let pegs = |ph: &Phone, by: u8| {
            ph.shown
                .iter()
                .filter(|(_, e)| matches!(e, Ev::Peg { by: b, .. } if *b == by))
                .count()
        };
        assert!(pegs(&p[0], 1) > 0 && pegs(&p[1], 0) > 0, "{why}");
    }
}

#[test]
fn a_friend_leaving_goes_on_both_phones_and_the_neighbours_take_their_side() {
    for (fa, fb, ta, tb) in RATES {
        let mut relay = Relay::new(0.12);
        let mut p = room(fa, fb, ta, tb, &mut relay);
        run(&mut relay, &mut p, 3.0, 30.0, |_, _| {});
        assert_eq!(p[0].play.crews, vec![0, 1]);
        let g = game();
        p[1].line.ask(Ask::Leave, Some(&g));
        run(&mut relay, &mut p, 30.0, 32.0, |_, _| {});
        let why = format!("{fa}/{fb} fps");
        assert_eq!(p[0].play.crews, vec![0], "{why}");
        // the friend keeps their seat's colour and side alone, and both see the other's crew go
        assert_eq!(p[1].play.me, 1, "{why}");
        assert_eq!(p[1].play.my_side(), 1, "{why}");
        for (i, gone) in [(0usize, 1u8), (1, 0)] {
            assert!(
                p[i].play
                    .yard
                    .iter()
                    .any(|c| c.seat == gone && c.went.is_some()),
                "{why}: phone {i} didn't see seat {gone} go"
            );
        }
        // both frames go on, each alone, and stand
        let bents = [p[0].play.game.bent, p[1].play.game.bent];
        p[1].playing = true;
        run(&mut relay, &mut p, 32.0, 90.0, |_, _| {});
        for i in 0..2 {
            let g = &p[i].play.game;
            assert!(
                g.bent != bents[i] || g.day > 0 || g.stage != Stage::Raise,
                "{why}: phone {i} stuck"
            );
            assert!(g.pegs.iter().all(|&x| x == NONE || x < 10));
        }
    }
}

/// Both phones at the same moment of real time: the same bent at the same stage (but for a moment at each
/// change), its angle within a few degrees, through a whole raising to the rafters and the picture.
#[test]
fn both_phones_show_the_same_frame_at_the_same_moment_to_the_rafters() {
    for (fa, fb, ta, tb) in RATES {
        let mut relay = Relay::new(0.12);
        let mut p = room(fa, fb, ta, tb, &mut relay);
        let why = format!("{fa}/{fb} fps, clocks {ta}/{tb}");
        let (mut apart, mut longest, mut since) = (0.0f64, 0.0f64, None::<f64>);
        let (mut worst, mut photo, mut plates) = (0.0f32, [false; 2], [None::<f64>; 2]);
        let (mut raising, mut near) = (0u32, 0u32);
        // the keeper's angles over the slower phone's last frame (a phone shows the frame it last drew)
        let frame = 1.0 / fa.min(fb);
        let mut recent: std::collections::VecDeque<(f64, [f32; 2])> = Default::default();
        run(&mut relay, &mut p, 3.0, 75.0, |t, p| {
            let key = |g: &barnraising::game::Game| (g.day, g.bent, g.stage.code());
            let (a, b) = (&p[0].play.game, &p[1].play.game);
            recent.push_back((t, a.th));
            while recent.front().is_some_and(|r| t - r.0 > frame) {
                recent.pop_front();
            }
            if key(a) == key(b) {
                if let Some(s) = since.take() {
                    longest = longest.max(t - s);
                }
                if a.stage == Stage::Raise {
                    let d = (a.th[0] - b.th[0]).abs().max((a.th[1] - b.th[1]).abs());
                    worst = worst.max(d);
                    raising += 1;
                    let off = |th: &[f32; 2]| (th[0] - b.th[0]).abs().max((th[1] - b.th[1]).abs());
                    near += u32::from(recent.iter().any(|r| off(&r.1) < 2.0));
                }
            } else {
                apart += 0.002;
                since.get_or_insert(t);
            }
            for (i, g) in [a, b].iter().enumerate() {
                if g.stage == Stage::Plates && plates[i].is_none() {
                    plates[i] = Some(t);
                }
                photo[i] |= g.stage == Stage::Photo;
            }
        });
        assert!(photo[0] && photo[1], "{why}: the picture not reached");
        let (Some(pa), Some(pb)) = (plates[0], plates[1]) else {
            panic!("{why}: the rafters not reached");
        };
        assert!((pa - pb).abs() < 0.2, "{why}: rafters {pa:.2} and {pb:.2}");
        assert!(
            longest < 0.15,
            "{why}: the phones disagreed for {longest:.2} s"
        );
        assert!(
            apart < 1.5,
            "{why}: the phones disagreed for {apart:.2} s in all"
        );
        assert!(
            worst < 8.0,
            "{why}: the bent's angles differed by {worst:.1}°"
        );
        let k = f64::from(near) / f64::from(raising.max(1));
        assert!(
            k > 0.94,
            "{why}: the bent's angle within 2° only {k:.3} of the time"
        );
        eprintln!("{why}: apart {apart:.2} s, longest {longest:.2} s, within 2° {k:.3}, worst {worst:.1}°");
    }
}
