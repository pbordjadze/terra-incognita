//! A page of the chronicle, as it is laid under the camera: the ruled frame and its heading, and inside
//! it the cuttings of the scene, back to front (the sky, the far and near mountains, the ground and the
//! road, the huts, the runners, the quipu, the calls), then the page's margins over all of it, as the
//! frame of a drawing hides what runs past it. Each stage is a page of its own; the arrival is the last.

use crate::figure::{self, Hands, Pose};
use crate::ink::{Cut, Ink, Pen, INK, PAPER};
use crate::letters;
use crate::marks;
use crate::relay::{Phase, Relay, Runner, CORDS, PASS_S, PASS_STANDING_S};
use crate::road::{Kind, Rng, LEN, NORTH_END, SOUTH_END};
use crate::scenery::{self, Frame};

/// A conch blown (or a greeting), drawn as lines from the mouth for a moment.
#[derive(Clone, Copy, Debug)]
pub struct Call {
    pub seat: Option<u8>,
    pub age: f32,
}

/// A friend who left, walking away up the hillside as he fades.
#[derive(Clone, Copy, Debug)]
pub struct Leaver {
    pub seat: u8,
    pub x: f32,
    pub age: f32,
}

/// Everything a page is drawn from.
pub struct Scene<'a> {
    pub relay: &'a Relay,
    pub frame: Frame,
    /// Seconds (the film's clock, for breath and swing).
    pub t: f32,
    pub calls: &'a [Call],
    pub leavers: &'a [Leaver],
    /// How long each seat has been here (a newcomer fades in), by seat.
    pub here_for: &'a [f32; 8],
    /// A word being shown changing, in close-up.
    pub knot: Option<crate::closeup::Knot>,
}

/// How long a call shows.
pub const CALL_S: f32 = 0.9;
/// How long a leaver takes to go.
pub const LEAVE_S: f32 = 2.6;

pub(crate) fn seed_of(seat: Option<u8>) -> f32 {
    seat.map_or(0.37, |s| 1.3 + s as f32 * 2.17)
}

/// Lays the whole page; returns where the close-up lies, if one does.
pub fn page(ink: &mut Ink, sc: &Scene) -> Option<[f32; 3]> {
    let r = sc.relay;
    let f = sc.frame;
    showthrough(ink, &f, r.stage.seed);
    match r.phase {
        Phase::Arrive { t } => arrival(ink, sc, t),
        _ => road(ink, sc),
    }
    marks::names(ink, sc);
    let at = crate::closeup::closeup(ink, sc);
    margins(ink, &f);
    heading(ink, sc);
    marks::caption(ink, sc);
    at
}

/// The writing on the leaf's other side, faint through the paper (most of it lost to the stock).
fn showthrough(ink: &mut Ink, f: &Frame, seed: u64) {
    let mut g = Rng(seed ^ 0xab);
    ink.alpha = 0.22;
    let mut y = f.t + f.h * 0.02;
    while y < f.b {
        let mut x = f.l + g.range(0.0, 20.0);
        while x < f.r - 20.0 {
            let w = g.range(14.0, 60.0) * f.pen;
            let pts: Vec<[f32; 2]> = (0..6)
                .map(|i| {
                    [
                        x + w * i as f32 / 5.0,
                        y + (i as f32 * 2.3 + x).sin() * f.pen * 1.5,
                    ]
                })
                .collect();
            ink.line(&pts, f.pen * 0.8, INK, Pen::hand(x));
            x += w + g.range(8.0, 20.0) * f.pen;
        }
        y += f.h * 0.021;
    }
    ink.alpha = 1.0;
}

/// The page's margins laid over the scene, and its ruled frame.
fn margins(ink: &mut Ink, f: &Frame) {
    let (w, h) = (f.w, f.h);
    ink.fill(&[[0.0, 0.0], [w, 0.0], [w, f.t], [0.0, f.t]], PAPER);
    ink.fill(&[[0.0, f.b], [w, f.b], [w, h], [0.0, h]], PAPER);
    ink.fill(&[[0.0, 0.0], [f.l, 0.0], [f.l, h], [0.0, h]], PAPER);
    ink.fill(&[[f.r, 0.0], [w, 0.0], [w, h], [f.r, h]], PAPER);
    let pen = Pen::hand(5.0);
    let rule = [[f.l, f.t], [f.r, f.t], [f.r, f.b], [f.l, f.b], [f.l, f.t]];
    ink.line(&rule, f.pen * 1.6, INK, pen);
    let o = f.pen * 4.0;
    let outer = [
        [f.l - o, f.t - f.h * 0.085],
        [f.r + o, f.t - f.h * 0.085],
        [f.r + o, f.b + o],
        [f.l - o, f.b + o],
        [f.l - o, f.t - f.h * 0.085],
    ];
    ink.line(&outer, f.pen * 0.9, INK, pen);
}

/// The heading over the frame: where (small), then the runner's title (large); the leaf's number.
fn heading(ink: &mut Ink, sc: &Scene) {
    let f = sc.frame;
    let r = sc.relay;
    let place = match r.phase {
        Phase::Arrive { .. } => {
            if r.north {
                NORTH_END
            } else {
                SOUTH_END
            }
        }
        _ => r.stage.name(),
    };
    let small = f.h * 0.016;
    let big = f.h * 0.034;
    let top = f.t - f.h * 0.077;
    let wp = letters::width(place, small);
    letters::write(
        ink,
        place,
        [(f.w - wp) * 0.5, top],
        small,
        f.pen * 1.2,
        r.stage.seed as u32,
    );
    let title = "CHASQVI";
    let wt = letters::width(title, big);
    letters::write(
        ink,
        title,
        [(f.w - wt) * 0.5, top + small * 1.6],
        big,
        f.pen * 2.4,
        7,
    );
    let n = format!("{}", 352 + r.stage_i * 2);
    letters::write(
        ink,
        &n,
        [
            f.r - letters::width(&n, small * 0.8),
            f.h * 0.012 + small * 0.4,
        ],
        small * 0.8,
        f.pen,
        3,
    );
}

/// A runner's pose from his state.
fn pose(f: &Frame, sc: &Scene, r: &Runner, left: bool, ready: bool, blow: f32, alpha: f32) -> Pose {
    let feet = f.at(r.x, sc.relay.stage.height(r.x), 1.0);
    let t = sc.t;
    Pose {
        feet,
        s: f.k,
        left,
        stride: r.stride,
        v: r.v,
        breath: r.breath,
        spent: r.spent,
        blow,
        stumble: r.stumble > 0.0,
        ready,
        seat: r.seat,
        seed: seed_of(r.seat),
        t,
        alpha,
    }
}

/// How far through blowing a seat's conch is (0 when not), from the calls.
pub(crate) fn blowing(calls: &[Call], seat: Option<u8>) -> (f32, Option<f32>) {
    calls
        .iter()
        .filter(|c| c.seat == seat)
        .map(|c| ((c.age / CALL_S).clamp(0.01, 0.99), Some(c.age / CALL_S)))
        .next()
        .unwrap_or((0.0, None))
}

pub(crate) fn fade(sc: &Scene, seat: Option<u8>) -> f32 {
    seat.map_or(1.0, |s| {
        (sc.here_for.get(s as usize).copied().unwrap_or(9.0) / 0.9).clamp(0.0, 1.0)
    })
}

/// The stage being run.
fn road(ink: &mut Ink, sc: &Scene) {
    let r = sc.relay;
    let f = sc.frame;
    let st = &r.stage;
    let seed = st.seed as f32 * 1e-7;
    scenery::sky(ink, &f, r.day / crate::relay::DAY_S, r.daylight(), seed);
    let (far_base, far_tall) = match st.kind {
        Kind::Puna => (1.0, 1.6),
        Kind::Bridge => (1.6, 3.4),
        Kind::Valley | Kind::Springs => (1.2, 2.0),
        _ => (1.4, 2.8),
    };
    // each layer a cutting of its own, its shadow on the one behind
    let lay = Cut::layer(f.pen, seed);
    if st.kind == Kind::Volcano {
        crate::places::volcano(ink, &f, sc.t);
    }
    let snowy = matches!(
        st.kind,
        Kind::Puna | Kind::Bridge | Kind::Terraces | Kind::Volcano
    );
    ink.cut(lay, |ink| {
        scenery::range(ink, &f, 0.12, far_base, far_tall, st.seed ^ 1, snowy);
    });
    let mid_tall = if st.kind == Kind::Puna { 0.9 } else { 1.4 };
    let mid = ink.cut(lay, |ink| {
        scenery::range(ink, &f, 0.38, 0.4, mid_tall, st.seed ^ 2, false)
    });
    if st.kind == Kind::Puna {
        crate::places::qollqas(ink, &f, &mid, 0.38, st.seed);
    }
    let (nf, dp) = marks::ahead(&f);
    if !r.last() {
        ink.cut(lay, |ink| marks::rise(ink, &f, &nf, dp));
    }
    ink.cut(lay, |ink| scenery::ground(ink, &f, st, sc.t, r.giver.sway));
    if st.kind == Kind::Volcano {
        crate::places::llamas(ink, &f, |x| st.height(x), r.giver.x, sc.t);
    }
    let post = Cut::figure(f.k * 0.6, seed);
    ink.cut(post, |ink| scenery::huts(ink, &f, -0.9, 0.0, seed + 1.0));
    if r.last() {
        ink.cut(post, |ink| gate(ink, &f, LEN + 0.6));
    } else {
        let far_post = Cut::figure(nf.k * 0.6, seed);
        ink.cut(far_post, |ink| {
            scenery::huts(ink, &nf, LEN + 0.9, 0.0, seed + 2.0)
        });
    }
    bystanders(ink, sc, &nf);
    if let Some(rest) = &r.resting {
        let p = pose(&f, sc, rest, false, false, 0.0, fade(sc, rest.seat));
        figure::runner(ink, &p);
        marks::name(ink, rest.seat, p.feet, p.s, p.alpha);
    }
    let mut rh = None;
    if !r.last() {
        let rc = &r.receiver;
        let (blow, _) = blowing(sc.calls, rc.seat);
        let ready = r.called && !rc.out;
        let mut p = pose(&nf, sc, rc, !rc.out, ready, blow, fade(sc, rc.seat));
        // run out ahead, he stays at the frame's edge, in sight, until the giver closes on him
        p.feet[0] = p.feet[0].min(f.r - 0.3 * p.s);
        let h = figure::runner(ink, &p);
        marks::name(ink, rc.seat, p.feet, p.s, p.alpha);
        call_of(ink, sc, rc.seat, &h, !rc.out, p.s);
        rh = Some(h);
    }
    let g = &r.giver;
    let (blow, _) = blowing(sc.calls, g.seat);
    let p = pose(&f, sc, g, false, false, blow, fade(sc, g.seat));
    let gh = figure::runner(ink, &p);
    marks::name(ink, g.seat, p.feet, p.s, p.alpha);
    call_of(ink, sc, g.seat, &gh, false, p.s);
    // the quipu, in the giver's hand, passing to the receiver's as the words are given
    let hand = match (r.phase, rh) {
        (Phase::Pass { t, standing }, Some(h)) => {
            let long = if standing { PASS_STANDING_S } else { PASS_S };
            let s = ((t / long - 0.3) / 0.5).clamp(0.0, 1.0);
            let s = s * s * (3.0 - 2.0 * s);
            [
                gh.front[0] + (h.front[0] - gh.front[0]) * s,
                gh.front[1] + (h.front[1] - gh.front[1]) * s,
            ]
        }
        _ => gh.front,
    };
    let swing = (g.stride * std::f32::consts::TAU).sin() * (g.v / 2.0).min(1.0);
    figure::quipu(ink, hand, f.k, &r.knots, &r.changed, swing, 4.0);
    if st.kind == Kind::Puna {
        crate::places::snow(ink, &f, sc.t);
    }
}

/// The ones waiting their turn by the next hut's door, and friends who left walking off up the hill.
fn bystanders(ink: &mut Ink, sc: &Scene, nf: &Frame) {
    let r = sc.relay;
    let f = sc.frame;
    // the ones waiting their turn, by the next hut's door
    for (i, s) in r.waiting().iter().enumerate() {
        let w = Runner {
            seat: Some(*s),
            x: LEN + 1.5 + i as f32 * 0.45,
            breath: 1.0,
            ..Runner::default()
        };
        let (blow, _) = blowing(sc.calls, Some(*s));
        let p = pose(nf, sc, &w, true, false, blow, fade(sc, Some(*s)));
        let h = figure::runner(ink, &p);
        marks::name(ink, Some(*s), p.feet, p.s, p.alpha);
        call_of(ink, sc, Some(*s), &h, true, p.s);
    }
    for l in sc.leavers {
        // up the hill and away, smaller and fainter
        let a = (l.age / LEAVE_S).clamp(0.0, 1.0);
        let x = l.x + a * 1.4;
        // one gone from the next hut goes from there, as it is drawn
        let lf = if l.x > LEN - 1.0 { nf } else { &f };
        let mut p = pose(
            lf,
            sc,
            &Runner {
                seat: Some(l.seat),
                x,
                v: 0.6,
                stride: sc.t * 0.6,
                breath: 1.0,
                ..Runner::default()
            },
            false,
            false,
            0.0,
            1.0 - a,
        );
        p.feet[1] -= a * lf.k * 0.9;
        p.s *= 1.0 - 0.45 * a;
        figure::runner(ink, &p);
        marks::name(ink, Some(l.seat), p.feet, p.s, p.alpha);
    }
}

/// The lines of a call at a runner's mouth (or the conch's), if that seat is calling.
pub(crate) fn call_of(ink: &mut Ink, sc: &Scene, seat: Option<u8>, h: &Hands, left: bool, k: f32) {
    if let (_, Some(age)) = blowing(sc.calls, seat) {
        let dir = if left { -1.0 } else { 1.0 };
        let at = [h.mouth[0] + dir * k * 0.2, h.mouth[1] - k * 0.01];
        // a friend's call is drawn larger: it is the sign they did something
        let big = if seat.is_some_and(|s| s != sc.relay.me) {
            1.5
        } else {
            1.0
        };
        figure::call(ink, at, left, k * big, age, seed_of(seat));
    }
}

/// The city's wall of fitted stones and its doorway, where the last stage ends.
fn gate(ink: &mut Ink, f: &Frame, x: f32) {
    let base = f.at(x, 0.0, 1.0);
    let w = f.k * 2.6;
    let h = f.k * 1.3;
    stones(ink, f, [base[0], base[1] - h, base[0] + w, base[1]], 11);
    let d = [base[0] + f.k * 0.25, base[1]];
    ink.fill(
        &[
            d,
            [d[0] + f.k * 0.5, d[1]],
            [d[0] + f.k * 0.42, d[1] - f.k * 0.85],
            [d[0] + f.k * 0.08, d[1] - f.k * 0.85],
        ],
        INK,
    );
}

/// A wall of fitted stones (Inca masonry: many-sided blocks fitted close) in the box (l, t, r, b).
fn stones(ink: &mut Ink, f: &Frame, b: [f32; 4], seed: u64) {
    let mut g = Rng(seed);
    ink.fill(
        &[[b[0], b[1]], [b[2], b[1]], [b[2], b[3]], [b[0], b[3]]],
        PAPER,
    );
    let pen = Pen::hand(seed as f32);
    let course = (b[3] - b[1]) / 4.0;
    for row in 0..4 {
        let y0 = b[1] + row as f32 * course;
        let mut x = b[0] - g.range(0.0, course);
        while x < b[2] {
            let w = course * g.range(0.9, 1.7);
            let j = |g: &mut Rng| g.range(-0.12, 0.12) * course;
            let pts = [
                [x + j(&mut g), y0 + j(&mut g)],
                [x + w * 0.5, y0 + j(&mut g) * 0.5],
                [x + w + j(&mut g), y0 + j(&mut g)],
                [x + w + j(&mut g), y0 + course + j(&mut g)],
                [x + j(&mut g), y0 + course + j(&mut g)],
            ];
            let c: Vec<[f32; 2]> = pts
                .iter()
                .map(|p| [p[0].clamp(b[0], b[2]), p[1].clamp(b[1], b[3])])
                .collect();
            let mut rim = c.clone();
            rim.push(c[0]);
            ink.line(&rim, f.pen * 1.1, INK, pen);
            x += w;
        }
    }
    ink.line(&[[b[0], b[1]], [b[2], b[1]]], f.pen * 1.6, INK, pen);
}

/// The arrival: the message brought in, its quipu held up between the runner and the keeper of quipus,
/// those who ran it beside him, and the rounds before hung on a rod above.
fn arrival(ink: &mut Ink, sc: &Scene, t: f32) {
    let r = sc.relay;
    let f = sc.frame;
    let k = f.k;
    let fw = f.r - f.l;
    let by_day = r.result().is_none_or(|(_, d)| d);
    let day = if by_day { 0.5 } else { 1.3 };
    let sky = Frame {
        cam: [0.0, 0.0],
        ..f
    };
    scenery::sky(ink, &sky, day, if by_day { 1.0 } else { 0.0 }, 2.0);
    let floor = f.t + (f.b - f.t) * 0.72;
    ink.cut(Cut::layer(f.pen, 3.0), |ink| {
        stones(ink, &f, [f.l, floor - k * 1.7, f.r, floor], r.seed as u64)
    });
    ink.fill(&[[f.l, floor], [f.r, floor], [f.r, f.b], [f.l, f.b]], PAPER);
    ink.line(
        &[[f.l, floor], [f.r, floor]],
        f.pen * 2.2,
        INK,
        Pen::hand(1.0),
    );
    square(ink, &f, floor, r.seed as u64);
    hung(ink, sc, t);
    // the runner, and those who ran with him behind
    let feet_y = floor;
    let runner_x = f.l + fw * 0.3;
    let mut others: Vec<u8> = r
        .here
        .iter()
        .copied()
        .filter(|s| Some(*s) != r.giver.seat)
        .collect();
    others.truncate(3);
    for (i, s) in others.iter().enumerate() {
        let p = Pose {
            feet: [runner_x - k * (0.3 + 0.28 * i as f32), feet_y - k * 0.06],
            s: k * 0.92,
            seat: Some(*s),
            seed: seed_of(Some(*s)),
            breath: 1.0,
            blow: if (0.6..2.2).contains(&t) {
                ((t - 0.6) / 1.6).clamp(0.01, 0.99)
            } else {
                0.0
            },
            alpha: 1.0,
            t: sc.t,
            ..Pose::default()
        };
        figure::runner(ink, &p);
        marks::name(ink, p.seat, p.feet, p.s, 1.0);
    }
    let p = Pose {
        feet: [runner_x, feet_y],
        s: k,
        seat: r.giver.seat,
        seed: seed_of(r.giver.seat),
        breath: 0.5,
        ready: t > 1.0,
        blow: if t < 1.0 { t.clamp(0.01, 0.99) } else { 0.0 },
        alpha: 1.0,
        t: sc.t,
        ..Pose::default()
    };
    let h = figure::runner(ink, &p);
    marks::name(ink, p.seat, p.feet, p.s, 1.0);
    let keeper_at = [f.l + fw * 0.74, feet_y];
    keeper(ink, &f, keeper_at, k);
    // the quipu, held up and opened between them, large
    let lift = ((t - 1.0) / 1.2).clamp(0.0, 1.0);
    let lift = lift * lift * (3.0 - 2.0 * lift);
    let name = p.seat.map(|s| marks::over(sc, s, p.feet, p.s));
    let held = held_up(&f, name, keeper_at);
    ink.keep_off(figure::quipu_reach(held, k * HELD));
    let head = [
        keeper_at[0] - 0.11 * k,
        keeper_at[1] - KEEPER_HEAD * k,
        keeper_at[0] + 0.07 * k,
        keeper_at[1] - 0.69 * k,
    ];
    ink.keep_off(head);
    ink.keep_clear(head);
    let at = [
        h.front[0] + (held[0] - h.front[0]) * lift,
        h.front[1] + (held[1] - h.front[1]) * lift,
    ];
    figure::quipu(
        ink,
        at,
        k * (1.0 + (HELD - 1.0) * lift),
        &r.knots,
        &r.changed,
        0.0,
        9.0,
    );
}

/// How large the quipu is held up at the arrival, in figure heights.
pub(crate) const HELD: f32 = 3.0;

/// Where the quipu is held up at the arrival: clear of the runner's name to its right, and its cords
/// ending over the keeper's head, where his hand reaches for them, so he stays a man receiving it.
pub(crate) fn held_up(f: &Frame, name: Option<[f32; 4]>, keeper: [f32; 2]) -> [f32; 2] {
    let k = f.k;
    let s = k * HELD;
    let gap = k * 0.05;
    let left = name.map_or(f.l + (f.r - f.l) * 0.38, |b| b[2] + gap);
    let head_top = keeper[1] - KEEPER_HEAD * k;
    let reach = figure::quipu_reach([0.0, 0.0], s);
    [
        left - reach[0],
        (f.t + (f.b - f.t) * 0.3).min(head_top - gap - reach[3]),
    ]
}

/// The top of the keeper's head over his feet, in figure heights.
pub(crate) const KEEPER_HEAD: f32 = 0.83;

/// The square's paving, its courses running away from the wall, and the bank in front.
fn square(ink: &mut Ink, f: &Frame, floor: f32, seed: u64) {
    let k = f.k;
    let mut g = Rng(seed ^ 0x5a);
    for c in 1..4 {
        let y = floor + c as f32 * k * 0.12;
        ink.line(&[[f.l, y], [f.r, y]], f.pen * 0.9, INK, Pen::hand(c as f32));
        let mut x = f.l + g.range(0.0, k * 0.3);
        while x < f.r {
            ink.line(
                &[[x, y - k * 0.12], [x + g.range(-0.02, 0.02) * k, y]],
                f.pen * 0.7,
                INK,
                Pen::hand(x),
            );
            x += k * g.range(0.18, 0.34);
        }
    }
    crate::fore::bank(
        ink,
        &Frame {
            cam: [0.0, 0.0],
            ..*f
        },
        seed,
    );
}

/// The rounds before: their quipus hung from a rod, a sun or a moon over each.
fn hung(ink: &mut Ink, sc: &Scene, t: f32) {
    let r = sc.relay;
    let f = sc.frame;
    let k = f.k;
    let fw = f.r - f.l;
    // the rounds before: their quipus hung from a rod, a sun or a moon over each
    let rod_y = f.t + (f.b - f.t) * 0.08;
    ink.line(
        &[[f.l + fw * 0.06, rod_y], [f.r - fw * 0.06, rod_y]],
        f.pen * 2.4,
        INK,
        Pen::hand(2.0),
    );
    let n = r.tally.len().max(1);
    for (i, tl) in r.tally.iter().enumerate() {
        let x = f.l + fw * (0.12 + 0.76 * (i as f32 + 0.5) / n.max(5) as f32);
        let whole = tl & 1 != 0;
        let mut changed = [false; CORDS];
        if !whole {
            changed[i % CORDS] = true;
        }
        let shown = i + 1 < r.tally.len() || t > 2.6;
        if shown {
            figure::quipu(
                ink,
                [x - k * 0.06, rod_y],
                k * 0.9,
                &[3, 1, 4, 1, 5],
                &changed,
                0.0,
                i as f32,
            );
            let c = [x, rod_y - k * 0.08];
            if tl & 2 != 0 {
                ink.circle(c, k * 0.035, f.pen, INK, Pen::hand(i as f32));
            } else {
                ink.dot(c, k * 0.035, INK);
            }
        }
    }
}

/// The keeper of the quipus, seated on his low stool, reading.
fn keeper(ink: &mut Ink, f: &Frame, feet: [f32; 2], k: f32) {
    let pen = Pen::hand(11.0);
    let w = f.pen;
    // the stool
    ink.fill(
        &[
            [feet[0] - 0.12 * k, feet[1]],
            [feet[0] + 0.12 * k, feet[1]],
            [feet[0] + 0.1 * k, feet[1] - 0.2 * k],
            [feet[0] - 0.1 * k, feet[1] - 0.2 * k],
        ],
        PAPER,
    );
    ink.line(
        &[
            [feet[0] - 0.12 * k, feet[1]],
            [feet[0] - 0.1 * k, feet[1] - 0.2 * k],
            [feet[0] + 0.1 * k, feet[1] - 0.2 * k],
            [feet[0] + 0.12 * k, feet[1]],
        ],
        w * 1.4,
        INK,
        pen,
    );
    // his mantle over him, seated, and his legs folded out before
    let body = [
        [feet[0] - 0.2 * k, feet[1] - 0.2 * k],
        [feet[0] + 0.16 * k, feet[1] - 0.2 * k],
        [feet[0] + 0.1 * k, feet[1] - 0.66 * k],
        [feet[0] - 0.1 * k, feet[1] - 0.68 * k],
    ];
    ink.fill(&body, PAPER);
    let mut rim = body.to_vec();
    rim.push(body[0]);
    ink.line(&rim, w * 1.3, INK, pen);
    for i in 1..4 {
        let x = feet[0] - 0.16 * k + i as f32 * 0.07 * k;
        ink.line(
            &[[x, feet[1] - 0.25 * k], [x + 0.03 * k, feet[1] - 0.6 * k]],
            w * 0.7,
            INK,
            pen,
        );
    }
    ink.line(
        &[
            [feet[0] - 0.22 * k, feet[1] - 0.22 * k],
            [feet[0] - 0.42 * k, feet[1] - 0.05 * k],
            [feet[0] - 0.5 * k, feet[1]],
        ],
        w * 3.0,
        INK,
        pen,
    );
    // his head, turned toward the quipu
    let c = [feet[0] - 0.01 * k, feet[1] - 0.76 * k];
    ink.dot(c, 0.07 * k, PAPER);
    ink.circle(c, 0.07 * k, w * 1.2, INK, pen);
    ink.line(
        &[
            [c[0] - 0.06 * k, c[1] - 0.01 * k],
            [c[0] - 0.09 * k, c[1] + 0.02 * k],
            [c[0] - 0.06 * k, c[1] + 0.03 * k],
        ],
        w,
        INK,
        pen,
    );
    ink.dot([c[0] - 0.035 * k, c[1] - 0.015 * k], w * 1.1, INK);
    ink.line(
        &[
            [c[0] - 0.07 * k, c[1] - 0.05 * k],
            [c[0] + 0.07 * k, c[1] - 0.05 * k],
        ],
        w * 2.0,
        INK,
        pen,
    );
    // his arm out to take the quipu
    ink.line(
        &[
            [feet[0] - 0.08 * k, feet[1] - 0.58 * k],
            [feet[0] - 0.3 * k, feet[1] - 0.72 * k],
            [feet[0] - 0.42 * k, feet[1] - 0.88 * k],
        ],
        w * 6.0,
        INK,
        pen,
    );
    ink.line(
        &[
            [feet[0] - 0.08 * k, feet[1] - 0.58 * k],
            [feet[0] - 0.3 * k, feet[1] - 0.72 * k],
            [feet[0] - 0.42 * k, feet[1] - 0.88 * k],
        ],
        w * 3.5,
        PAPER,
        Pen::steady(),
    );
}
