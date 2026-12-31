//! The board's uniform (`enamel.wgsl`'s header gives the layout): both bulls, the score's dots, the dust.

use crate::canvas::SLOTS;
use crate::duel::{BRACE, ENOUGH, HEAVY};
use crate::game::Game;
use crate::Giraffes;
use toy_kit::rounds::{Outcome, Stage};
use toy_kit::Ctx;

fn f(x: f64) -> f32 {
    if x.is_finite() {
        x as f32
    } else {
        0.0
    }
}

pub fn pack(toy: &Giraffes, ctx: &Ctx) -> [[f32; 4]; SLOTS] {
    let mut s = [[0.0f32; 4]; SLOTS];
    let g = &toy.game;
    let ppp = toy.ppp;
    s[0] = [ctx.width as f32, ctx.height as f32, f(ppp), f(g.t % 1000.0)];
    let (left, code, winner) = match g.stage {
        Stage::Ready => (0.0, 0.0, -1.0),
        Stage::Countdown { left } => (left.ceil(), 1.0, -1.0),
        Stage::Playing { .. } => (0.0, 2.0, -1.0),
        Stage::Point { outcome, .. } => (0.0, 3.0, seat_of(outcome)),
        Stage::Won { outcome, .. } => (0.0, 4.0, seat_of(outcome)),
    };
    s[1] = [left as f32, code, winner, f(g.stood / 1.6)];
    let on = |i: usize| if g.duel.on[i] { 1.0 } else { 0.0 };
    s[2] = [
        if toy.motion { 1.0 } else { 0.0 },
        on(HEAVY),
        on(BRACE),
        f(g.duel.since_blow),
    ];
    // the cue in each half before a match (and while it counts in): your bull, your side
    let cue = matches!(g.stage, Stage::Ready | Stage::Countdown { .. });
    s[3] = [f(g.duel.blow_power), if cue { 1.0 } else { 0.0 }, 0.0, 0.0];
    let geom = g.duel.geom;
    for i in 0..2 {
        let seat = g.seats.seat(i);
        let b = &g.duel.bulls[i];
        let o = seat.to_screen([0.0, 0.0]);
        let x = seat.to_screen([1.0, 0.0]);
        let y = seat.to_screen([0.0, 1.0]);
        let ax = [(x[0] - o[0]) * ppp, (x[1] - o[1]) * ppp];
        let ay = [(y[0] - o[0]) * ppp, (y[1] - o[1]) * ppp];
        let w = b.withers(&geom);
        let walking = (b.walk_to - b.walk).abs() > 0.01;
        let facing = if b.walk_to < b.walk - 0.01 { -1.0 } else { 1.0 };
        let hurt = (b.hurt / ENOUGH).clamp(0.0, 1.0);
        // front legs spread wide to brace, or stood together
        let spread = if walking {
            0.0
        } else if g.duel.braced(i) {
            0.09 + 0.02 * hurt
        } else {
            -0.025
        };
        let k = 4 + i * 8;
        s[k] = [f(o[0] * ppp), f(o[1] * ppp), f(ax[0]), f(ax[1])];
        s[k + 1] = [f(ay[0]), f(ay[1]), f(ppp), f(geom.unit)];
        s[k + 2] = [f(w[0]), f(w[1]), f(b.th), f(hurt)];
        s[k + 3] = [
            f(b.stride % 628.3),
            if walking { 1.0 } else { 0.0 },
            facing,
            f(spread),
        ];
        s[k + 4] = [f(geom.ground), f(geom.deep), f(geom.across), i as f32];
        s[k + 5] = [
            f(b.jolt),
            if b.daze > 0.0 { 1.0 } else { 0.0 },
            if b.tall { 1.0 } else { 0.0 },
            f(recoil(g, i)),
        ];
        let head = seat.to_screen(b.head(&geom));
        let cue = g.thumb(i);
        s[k + 6] = [
            f(head[0] * ppp),
            f(head[1] * ppp),
            f(cue[0] * ppp),
            f(cue[1] * ppp),
        ];
        marks(&mut s, g, ppp, i);
    }
    let (sun, r) = g.sun();
    s[44] = [f(sun[0] * ppp), f(sun[1] * ppp), f(r * ppp), 0.0];
    for (j, p) in g.duel.puffs.iter().take(6).enumerate() {
        s[26 + j] = [f(p.at[0] * ppp), f(p.at[1] * ppp), f(p.age), f(p.size)];
        s[32 + j] = [p.by as f32, if p.good { 1.0 } else { 0.0 }, 0.0, 0.0];
    }
    s
}

/// The score's marks: a row of medallions on the grass in front of bull `i`'s front legs, one filled in its
/// coat's colours for each round it has won; the newest swells as it fills.
fn marks(s: &mut [[f32; 4]; SLOTS], g: &Game, ppp: f64, i: usize) {
    let seat = g.seats.seat(i);
    let geom = g.duel.geom;
    let first = g.m.rules().first_to.clamp(1, 3) as usize;
    let score = g.m.scores().get(i).copied().unwrap_or(0) as usize;
    let r = (0.034 * geom.deep).clamp(8.0, 18.0).min(geom.across * 0.05);
    let age = g.t - g.scored_at[i];
    // the match won: the winner's medallions swell again one after another, each throwing its dots
    let won = matches!(g.stage, Stage::Won { outcome: Outcome::Seat(w), .. } if w == i);
    for j in 0..first {
        let rebeat = won && g.stood >= crate::game::mark_at(j);
        let age = if rebeat {
            g.stood - crate::game::mark_at(j)
        } else if j + 1 == score {
            age
        } else {
            9.0
        };
        let at = seat.to_screen([
            geom.across * 0.5 + (j as f64) * r * 2.9,
            (geom.ground * 0.58).max(r * 1.25),
        ]);
        let fill = if j >= score {
            0.0
        } else if !(0.0..0.7).contains(&age) {
            1.0
        } else {
            // swells past full and settles, with the beat
            let a = age / 0.7;
            let swell = (a * std::f64::consts::PI).sin();
            if rebeat {
                1.0 + 0.45 * swell
            } else {
                (a * 1.6).min(1.0) + 0.3 * swell
            }
        };
        s[20 + i * 3 + j] = [f(at[0] * ppp), f(at[1] * ppp), f(fill), f(r * ppp)];
        s[38 + i * 3 + j] = [f(age.clamp(0.0, 9.0)), i as f32, 0.0, 0.0];
    }
}

/// The struck bull's shudder (radians, back toward its own side): its neck knocked back by the latest blow
/// it took (or a clash) and quivering for half a second, harder for a good blow. Drawn only; the fight doesn't feel it.
fn recoil(g: &Game, i: usize) -> f64 {
    let Some(p) = g.duel.puffs.iter().rev().find(|p| p.by != i) else {
        return 0.0;
    };
    if p.age > 0.8 {
        return 0.0;
    }
    // two heads meeting (`by` 2) jar both necks a little
    let amp = match (p.by, p.good) {
        (2, _) => 0.06,
        (_, true) => 0.2,
        _ => 0.12,
    };
    -amp * (-p.age * 5.0).exp() * (p.age * 24.0).cos()
}

fn seat_of(o: Outcome) -> f32 {
    match o {
        Outcome::Seat(i) => i as f32,
        _ => -1.0,
    }
}
