//! Two phones in one room through the relay in memory (`toy_kit::together::relay`), each stepping the
//! game at its own frame rate and on its own clock: each person's weaver must be where its owner put it
//! on both phones, the genet at one height, and the dawn's new chamber opened at one moment.
//!
//! `cd toys && cargo test -p weavers --test together`

use toy_kit::together::{relay::Relay, Ask, Line, Together};
use weavers::day::{self, Phase};
use weavers::game::{Event, Game};
use weavers::nest;

fn room_kind() -> Together {
    Together::new("weavers", 4)
}

struct Phone {
    game: Game,
    line: Line,
    fps: f64,
    /// this phone's clock at the run's start (phones' clocks differ)
    t0: f64,
    next: f64,
    /// the new chambers this phone drew, and when (the shared clock, as the picture times it)
    opened: Vec<(usize, f64)>,
    /// whether the genet was seen driven off
    fell: bool,
}

impl Phone {
    fn new(fps: f64, t0: f64) -> Phone {
        let mut game = Game::new();
        // a nest thick enough that every bird sleeps warm, so dawn opens a chamber
        for c in &mut game.nest.cells {
            c.n = nest::SLOTS as u8;
        }
        Phone {
            game,
            line: Line::default(),
            fps,
            t0,
            next: 0.0,
            opened: vec![],
            fell: false,
        }
    }

    fn local(&self, t: f64) -> f64 {
        self.t0 + t
    }
}

/// Run both phones from `from` to `to` (seconds of real time), each frame when its own rate says,
/// handing their words through the relay; `each` sees both phones after every frame.
fn run(
    relay: &mut Relay,
    p: &mut [Phone; 2],
    from: f64,
    to: f64,
    mut each: impl FnMut(f64, &mut [Phone; 2]),
) {
    let g = room_kind();
    let mut t = from;
    while t <= to {
        for (i, ph) in p.iter_mut().enumerate() {
            if t + 1e-9 >= ph.next {
                ph.next = t + 1.0 / ph.fps;
                let local = ph.local(t);
                ph.line.tick(local, Some(&g));
                ph.game.run(local, 1.0 / ph.fps, &mut ph.line);
                let (d, now) = (ph.game.d(), ph.game.now());
                for e in ph.game.events.drain(..) {
                    match e {
                        Event::Opened(k) => {
                            let late = (d - day::OPENS).clamp(0.0, 3.0);
                            ph.opened.push((k, now - late));
                        }
                        Event::Genet(day::RaidNews::Fell) => ph.fell = true,
                        _ => {}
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
    let g = room_kind();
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

/// Where person `owner`'s weaver is on phone `ph` (its own, or its friend's), if it is there.
fn bird(ph: &Phone, owner: u8) -> Option<([f64; 2], bool)> {
    let g = &ph.game;
    if g.me.owner == owner {
        return Some((g.me.at, g.me.asleep));
    }
    g.friends
        .iter()
        .find(|f| f.owner == owner)
        .map(|f| (f.at, f.asleep))
}

#[derive(Default)]
struct Tally {
    n: u32,
    birds_apart: u32,
    worst_bird: f64,
    genet_n: u32,
    genet_apart: u32,
    worst_genet: f64,
    climbed: bool,
}

/// Phone `who` taps the nest by its own chamber, the genet, or the sky.
fn tap(ph: &mut Phone, who: usize, what: &str) {
    let at = match what {
        "nest" => {
            let d = nest::door(nest::ORDER[2 + who]);
            [d[0], d[1] + 0.04]
        }
        "genet" => ph.game.genet.head().unwrap_or([0.3, 1.2]),
        _ => [0.3 - 0.5 * who as f64, 1.25],
    };
    ph.game.tap(at, &mut ph.line);
}

/// One moment's comparison of the two phones, tallied; `heard` says whether every tap's word has had
/// time to arrive, `pecked` whether a person's peck is still on its way round.
fn compare(tl: &mut Tally, p: &[Phone; 2], heard: bool, pecked: bool) {
    tl.n += 1;
    for owner in [1u8, 2] {
        if !heard {
            continue;
        }
        if let (Some((a, sa)), Some((b, sb))) = (bird(&p[0], owner), bird(&p[1], owner)) {
            let gap = nest::dist2(a, b).sqrt();
            if gap > 0.06 || sa != sb {
                tl.birds_apart += 1;
            }
            tl.worst_bird = tl.worst_bird.max(gap);
        }
    }
    let (ga, gb) = (&p[0].game.genet, &p[1].game.genet);
    if (ga.about() || gb.about()) && !pecked {
        tl.genet_n += 1;
        tl.climbed |= ga.phase == Phase::Climbing;
        match (ga.head(), gb.head()) {
            (Some(a), Some(b)) if ga.phase == gb.phase => {
                let gap = nest::dist2(a, b).sqrt();
                tl.worst_genet = tl.worst_genet.max(gap);
                if gap > 0.03 {
                    tl.genet_apart += 1;
                }
            }
            _ => tl.genet_apart += 1,
        }
    }
}

#[test]
fn both_phones_show_the_same_birds_genet_and_dawn() {
    for (fa, fb, ta, tb) in RATES {
        let mut relay = Relay::new(0.12);
        let mut p = room(fa, fb, ta, tb, &mut relay);
        let why = format!("{fa}/{fb} fps, clocks {ta}/{tb}");
        let mut tl = Tally::default();
        // the taps: each person thatches, visits, and pecks the genet when it is up
        let plan: [(f64, usize, &str); 10] = [
            (4.0, 0, "nest"),
            (4.3, 1, "nest"),
            (6.0, 1, "sky"),
            (7.5, 0, "nest"),
            (8.2, 1, "nest"),
            (9.0, 0, "sky"),
            (11.0, 0, "genet"),
            (11.4, 1, "genet"),
            (12.2, 1, "genet"),
            (31.0, 1, "sky"),
        ];
        let mut next = 0;
        // a tap's word takes a while to reach the other phone (here 0.12 s each way through the relay,
        // and a frame either end): until it has, only the tapper's phone can know
        let heard = |t: f64| plan.iter().all(|&(at, _, _)| !(at..at + 0.45).contains(&t));
        run(&mut relay, &mut p, 3.0, 50.0, |t, p| {
            while next < plan.len() && t >= plan[next].0 {
                let (_, who, what) = plan[next];
                tap(&mut p[who], who, what);
                next += 1;
            }
            // compare the phones only once both have drawn a frame at this moment
            if (t * 500.0).round() as i64 % 10 != 0 {
                return;
            }
            // a person's peck (its weaver's flight to the genet, then its word to the keeper and the
            // keeper's back) is known on one phone first
            let pecked = plan
                .iter()
                .any(|&(at, _, w)| w == "genet" && (at..at + 1.0).contains(&t));
            compare(&mut tl, p, heard(t), pecked);
        });
        let birds = tl.birds_apart as f64 / (2 * tl.n) as f64;
        eprintln!(
            "{why}: birds {:.2}% worst {:.3}; genet {}/{} worst {:.3}",
            birds * 100.0,
            tl.worst_bird,
            tl.genet_apart,
            tl.genet_n,
            tl.worst_genet
        );
        assert!(
            birds < 0.01,
            "the birds were apart {:.1}% of the time, worst {:.3} ({why})",
            birds * 100.0,
            tl.worst_bird
        );
        assert!(tl.climbed && tl.genet_n > 100, "no genet came ({why})");
        let genet = tl.genet_apart as f64 / tl.genet_n as f64;
        assert!(
            genet < 0.02,
            "the genet was apart {:.1}% of the time, worst {:.3} ({why})",
            genet * 100.0,
            tl.worst_genet
        );
        assert!(
            p[0].fell && p[1].fell,
            "the genet driven off on both ({why})"
        );
        // the dawn: the same chamber opened on both, drawn from the same moment
        assert_eq!(p[0].opened.len(), 1, "{why}: {:?}", p[0].opened);
        assert_eq!(p[1].opened.len(), 1, "{why}: {:?}", p[1].opened);
        let ((ka, wa), (kb, wb)) = (p[0].opened[0], p[1].opened[0]);
        assert_eq!(ka, kb, "{why}");
        assert!(
            (wa - wb).abs() < 0.08,
            "the dawn came apart: {wa} {wb} ({why})"
        );
        assert_eq!(p[0].game.nest.open, p[1].game.nest.open, "{why}");
        assert_eq!(p[0].game.round, p[1].game.round, "{why}");
        assert!((p[0].game.d() - p[1].game.d()).abs() < 0.05, "{why}");
    }
}

/// After a friend leaves, both phones (each alone now) give the same chamber to the colony and keep a
/// person's weaver in the same other one, whoever left: the keeper or the one who joined.
#[test]
fn a_friend_gone_leaves_the_same_chamber_to_the_colony_on_both_phones() {
    let g = room_kind();
    for leaver in [1usize, 0] {
        for (fa, fb, ta, tb) in RATES {
            let mut relay = Relay::new(0.12);
            let mut p = room(fa, fb, ta, tb, &mut relay);
            let why = format!("phone {leaver} left; {fa}/{fb} fps, clocks {ta}/{tb}");
            run(&mut relay, &mut p, 3.0, 6.0, |_, _| {});
            p[leaver].line.ask(Ask::Leave, Some(&g));
            run(&mut relay, &mut p, 6.0, 12.0, |_, _| {});
            assert!(
                !p[0].line.with_friends() && !p[1].line.with_friends(),
                "{why}"
            );
            let (a, b) = (&p[0].game, &p[1].game);
            assert_eq!(a.colony_in(), b.colony_in(), "{why}");
            assert_eq!(a.colony_in().count_ones(), 1, "{why}");
            assert_eq!(a.my_chamber(), b.my_chamber(), "{why}");
            assert_eq!(a.colony_in() & (1 << a.my_chamber()), 0, "{why}");
            // the friend's weaver gone from both
            assert!(a.friends.is_empty() && b.friends.is_empty(), "{why}");
            // and that night every chamber is judged, the colony's warm like the rest
            run(&mut relay, &mut p, 12.0, day::HOLD + 2.0, |_, _| {});
            assert_eq!(p[0].game.last, p[1].game.last, "{why}");
            let (warm, of) = p[0].game.last.unwrap();
            assert_eq!(warm, of, "{why}");
            assert_eq!(of, p[0].game.nest.colony(), "{why}");
        }
    }
}
