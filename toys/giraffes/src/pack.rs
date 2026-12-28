//! The board's uniform (`enamel.wgsl`'s header gives the layout): both bulls, the score's dots, the dust.

use crate::canvas::SLOTS;
use crate::duel::{BRACE, ENOUGH, HEAVY};
use crate::Giraffes;
use toy_kit::rounds::{tally, Outcome, Stage};
use toy_kit::Ctx;

fn f(x: f64) -> f32 {
    if x.is_finite() {
        x as f32
    } else {
        0.0
    }
}

pub fn pack(g: &Giraffes, ctx: &Ctx) -> [[f32; 4]; SLOTS] {
    let mut s = [[0.0f32; 4]; SLOTS];
    let ppp = g.ppp;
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
    s[2] = [if g.motion { 1.0 } else { 0.0 }, on(HEAVY), on(BRACE), 0.0];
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
        } else if g.duel.on[BRACE] {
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
        // the score's dots along this player's edge
        let first = g.m.rules().first_to;
        let score = g.m.scores().get(i).copied().unwrap_or(0);
        let r = (geom.ground * 0.26).clamp(5.0, 12.0);
        for (j, d) in tally(seat, score, first, geom.ground * 0.42, r * 3.2)
            .iter()
            .take(3)
            .enumerate()
        {
            s[20 + i * 3 + j] = [
                f(d.at[0] * ppp),
                f(d.at[1] * ppp),
                if d.won { 1.0 } else { 0.0 },
                f(r * ppp),
            ];
        }
    }
    for (j, p) in g.duel.puffs.iter().take(6).enumerate() {
        s[26 + j] = [f(p.at[0] * ppp), f(p.at[1] * ppp), f(p.age), f(p.size)];
    }
    s
}

fn seat_of(o: Outcome) -> f32 {
    match o {
        Outcome::Seat(i) => i as f32,
        _ => -1.0,
    }
}
