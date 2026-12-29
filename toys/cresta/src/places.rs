//! What stands along the run and tells its stretches apart: the poles at its lips that streak past the
//! rider, the start's hut at Top and Junction's, St Moritz's chalets on the open slope below the village,
//! the watchers in their places (Junction, Shuttlecock behind its hay, Bulpetts, the finish), the finish
//! line's banner and the board by it where the time is brushed as the rider crosses.
//!
//! Anything near the camera is drawn with the trail the brush leaves in moving it from where it lay the
//! exposure before (`View::was`): the sand dragged thin between its two places, as it is on the table when a
//! shape is pushed along between frames. The faster the rider, the longer the trail.

use crate::eye::{lip, on_run, Eye};
use crate::run::{Course, CORNERS, END, JUNCTION, LENGTH, SHUTTLECOCK};
use crate::scene::{grey, quad, tint, DARK, HAY};
use toy_kit::paint::Painter;

/// The players' sand for the finish's banner (the club's red).
const BANNER: [f32; 3] = [0.8, 0.26, 0.2];
/// A pole every so many metres along each lip.
pub const POLES: f64 = 6.0;
/// The finish's board: across the run's end, up the slope past the line where riders stop (m from Top).
const BOARD_AT: f64 = END - 3.0;

/// What the drawing needs beyond the run: the eye, the eye of the exposure before (for the brush's trail),
/// the watchers' mood, and the time on the finish's board.
pub struct View<'a> {
    pub eye: &'a Eye,
    pub was: Option<&'a Eye>,
    pub mood: Mood,
}

/// How the watchers stand: `warn` (waving the rider down before Shuttlecock), `cock` (cheering a faller
/// who stands and waves), `finish` (cheering at the finish), the rider's place, the clock (s).
#[derive(Clone, Copy, Default)]
pub struct Mood {
    pub warn: f32,
    pub cock: f32,
    pub finish: f32,
    pub rider: f64,
    pub t: f64,
    /// the time to brush on the finish's board, and how far written (0..1)
    pub time: Option<(f64, f32)>,
}

/// A watcher's group: where they stand and what moves them.
#[derive(Clone, Copy, PartialEq)]
pub enum Group {
    Junction,
    Shuttlecock,
    Bulpetts,
    Finish,
}

#[derive(Clone, Copy)]
pub struct Watcher {
    pub s: f64,
    /// m out from the lip, and which side (0 left, 1 right)
    pub out: f64,
    pub side: usize,
    pub group: Group,
    pub phase: f64,
}

/// Where the watchers stand: groups of them along the run (seeded `r`).
pub fn watchers(mut unit: impl FnMut() -> f64) -> Vec<Watcher> {
    let cock = CORNERS[SHUTTLECOCK];
    let bulpetts = CORNERS[6];
    let mut w = Vec::new();
    let mut add = |s0: f64, s1: f64, side: usize, group: Group, rows: usize, every: f64| {
        let mut s = s0;
        while s < s1 {
            for row in 0..rows {
                if unit() < 0.75 {
                    w.push(Watcher {
                        s: s + unit() * every,
                        out: 2.6 + row as f64 * 1.4 + unit() * 0.8,
                        side,
                        group,
                        phase: unit() * std::f64::consts::TAU,
                    });
                }
            }
            s += every;
        }
    };
    add(JUNCTION - 14.0, JUNCTION + 8.0, 0, Group::Junction, 2, 1.4);
    add(
        cock.1 + 4.0,
        cock.1 + cock.2 + 6.0,
        1,
        Group::Shuttlecock,
        3,
        1.3,
    );
    add(
        bulpetts.1 - 6.0,
        bulpetts.1 + 12.0,
        0,
        Group::Bulpetts,
        2,
        1.5,
    );
    add(LENGTH - 8.0, LENGTH + 6.0, 0, Group::Finish, 2, 1.4);
    add(END - 44.0, END - 2.0, 0, Group::Finish, 2, 1.2);
    add(END - 44.0, END - 6.0, 1, Group::Finish, 2, 1.2);
    w.sort_by(|a, b| a.s.total_cmp(&b.s));
    w
}

/// A stick of something standing on the snow from `a` to `b` (world m), `r` m thick: drawn where it is,
/// with the brush's trail from where it was the exposure before when it is close.
pub fn stick(p: &mut Painter, v: &View, a: [f64; 3], b: [f64; 3], r: f64, tone: [f32; 4]) {
    let (Some((pa, za)), Some((pb, _))) = (v.eye.see(a), v.eye.see(b)) else {
        return;
    };
    // close enough to stand across much of the sheet, it is let go gently toward the bare glass, so none
    // sweeps dark across the view as it passes
    let sheet = (v.eye.centre[1] / 0.42) as f32;
    let len = ((pa[0] - pb[0]).powi(2) + (pa[1] - pb[1]).powi(2)).sqrt();
    let keep = ((0.4 * sheet - len) / (0.22 * sheet)).clamp(0.0, 1.0);
    if keep <= 0.02 {
        return;
    }
    let toward = |t: [f32; 4], k: f32| {
        [
            t[0] + (0.93 - t[0]) * k,
            t[1] + (0.93 - t[1]) * k,
            t[2] + (0.93 - t[2]) * k,
            1.0,
        ]
    };
    let tone = toward(tone, 1.0 - keep);
    if keep > 0.6 {
        if let Some(w) = v.was {
            if let (Some((qa, _)), Some((qb, _))) = (w.see(a), w.see(b)) {
                let long = ((pa[0] - qa[0]).powi(2) + (pa[1] - qa[1]).powi(2)).sqrt();
                let size = v.eye.centre[0] as f32 * 2.0;
                if long > 1.5 && long < size * 0.22 {
                    quad(p, [qa, pa, qb, pb], toward(tone, 0.72));
                }
            }
        }
    }
    p.line(pa, pb, (v.eye.px(za) * r as f32).max(0.6), 0.9, tone);
}

/// The poles at the lips between `sa` and `sb`: none where Shuttlecock's hay is.
pub fn poles(p: &mut Painter, c: &Course, v: &View, sa: f64, sb: f64) {
    let cock = CORNERS[SHUTTLECOCK];
    let mut k = (sa / POLES).ceil();
    while k * POLES < sb {
        let s = k * POLES;
        k += 1.0;
        if !(-2.0..LENGTH + 40.0).contains(&s) {
            continue;
        }
        for side in [0, 1] {
            if side == 1 && s > cock.1 - 4.0 && s < cock.1 + cock.2 + 6.0 {
                continue;
            }
            let sign = if side == 1 { 1.0 } else { -1.0 };
            let u = lip(c, s, side) + sign * 0.45;
            let h = c.banks(s)[side] + 0.05;
            stick(
                p,
                v,
                on_run(c, s, u, h),
                on_run(c, s, u, h + 1.25),
                0.045,
                grey(0.16),
            );
        }
    }
}

/// A hut or a chalet beside the run at `s`, `u` m across (its long side to the run): walls in a thin film,
/// a roof of deep sand, its windows dark.
pub fn house(p: &mut Painter, c: &Course, v: &View, s: f64, u: f64, long: f64, tall: f64) {
    let side = usize::from(u > 0.0);
    let base = c.banks(s)[side].min(1.0) * 0.5;
    let pt = |ds: f64, h: f64| v.eye.see(on_run(c, s + ds, u, base + h)).map(|q| q.0);
    let (Some(a0), Some(a1), Some(b0), Some(b1)) = (
        pt(-long * 0.5, 0.0),
        pt(long * 0.5, 0.0),
        pt(-long * 0.5, tall),
        pt(long * 0.5, tall),
    ) else {
        return;
    };
    quad(p, [a0, a1, b0, b1], grey(0.7));
    let roof = tall * 0.55;
    if let (Some(e0), Some(e1)) = (pt(-long * 0.6, tall - 0.1), pt(long * 0.6, tall - 0.1)) {
        if let (Some(r0), Some(r1)) = (pt(-long * 0.5, tall + roof), pt(long * 0.5, tall + roof)) {
            quad(p, [e0, e1, r0, r1], grey(0.22));
        }
    }
    let n = (long / 2.2).round().max(1.0) as usize;
    for i in 0..n {
        let ds = -long * 0.5 + long * (i as f64 + 0.5) / n as f64;
        if let (Some(w0), Some(w1)) = (pt(ds, tall * 0.45), pt(ds, tall * 0.7)) {
            let r = ((w1[1] - w0[1]).abs() * 0.45).max(0.6);
            p.line(w0, w1, r, 0.8, grey(0.25));
        }
    }
}

/// The houses: Top's start hut, Junction's, and the chalets on the open slope under the village.
pub fn houses(p: &mut Painter, c: &Course, v: &View, sa: f64, sb: f64) {
    const HOUSES: [(f64, f64, f64, f64); 9] = [
        (5.0, -4.2, 5.0, 2.6),
        (JUNCTION + 2.0, -4.6, 6.0, 2.8),
        (24.0, 13.0, 9.0, 5.5),
        (52.0, 20.0, 10.0, 6.5),
        (70.0, -16.0, 9.0, 5.0),
        (96.0, 14.0, 8.0, 5.0),
        (118.0, 26.0, 12.0, 7.0),
        (150.0, -20.0, 10.0, 6.0),
        (176.0, 15.0, 8.0, 5.0),
    ];
    for (s, u, long, tall) in HOUSES {
        if s >= sa && s < sb {
            house(p, c, v, s, u, long, tall);
        }
    }
}

/// Someone watching: a dark figure, its arms raised and waving as the mood takes them.
pub fn watcher(p: &mut Painter, c: &Course, v: &View, w: &Watcher) {
    let sign = if w.side == 1 { 1.0 } else { -1.0 };
    let h = c.banks(w.s)[w.side] + 0.3;
    let u = lip(c, w.s, w.side) + sign * w.out;
    let m = &v.mood;
    let near = (1.0 - ((w.s - m.rider).abs() / 18.0)).clamp(0.0, 1.0) as f32;
    let arms = match w.group {
        Group::Shuttlecock => m.warn.max(m.cock).max(near * 0.4),
        Group::Finish => m.finish.max(near * 0.5),
        _ => near * 0.7,
    };
    let feet = on_run(c, w.s, u, h);
    let head = on_run(c, w.s, u, h + 1.65);
    stick(p, v, feet, head, 0.2, grey(0.17));
    let (Some((hq, z)), Some((sq, _))) = (v.eye.see(head), v.eye.see(on_run(c, w.s, u, h + 1.35)))
    else {
        return;
    };
    let px = v.eye.px(z);
    // (one close enough to stand across much of the sheet is let go, as `stick` lets its body go)
    if px * 1.65 > 0.3 * (v.eye.centre[1] / 0.42) as f32 {
        return;
    }
    p.disc([hq[0], hq[1] + px * 0.02], px * 0.14, 1.0, grey(0.13));
    if arms > 0.05 {
        let wave = (m.t * 7.0 + w.phase).sin() as f32 * 0.35 * arms;
        for s in [-1.0f32, 1.0] {
            let up = 0.2 + 0.85 * arms;
            let hand = [
                sq[0] + s * px * (0.32 + wave * s * 0.4),
                sq[1] - px * up * 0.75,
            ];
            p.line(sq, hand, (px * 0.06).max(0.6), 0.8, grey(0.15));
        }
    }
}

/// Shuttlecock's straw, heaped high outside its bank: bales, dark where they meet the snow.
pub fn hay(p: &mut Painter, c: &Course, v: &View, s: f64, out: f64) {
    let side = 1;
    let h = c.banks(s)[side];
    let u = lip(c, s, side) + out;
    let Some((q, z)) = v.eye.see(on_run(c, s, u, h + 0.2)) else {
        return;
    };
    let m = v.eye.px(z);
    p.line(
        [q[0] - m * 0.8, q[1]],
        [q[0] + m * 0.8, q[1]],
        m * 0.5,
        1.5,
        tint(HAY, 0.78),
    );
    p.line(
        [q[0] - m * 0.6, q[1] - m * 0.55],
        [q[0] + m * 0.5, q[1] - m * 0.6],
        m * 0.32,
        1.2,
        tint(HAY, 0.64),
    );
    p.line(
        [q[0] - m * 0.8, q[1] + m * 0.45],
        [q[0] + m * 0.8, q[1] + m * 0.45],
        m * 0.06,
        1.0,
        tint(HAY, 0.4),
    );
}

/// The finish: a banner over the line, and the board past it where the time is brushed as it's made.
pub fn finish(p: &mut Painter, c: &Course, v: &View, sa: f64, sb: f64) {
    if (sa..sb).contains(&LENGTH) {
        let (l, r) = (lip(c, LENGTH, 0) - 0.5, lip(c, LENGTH, 1) + 0.5);
        let base = |u: f64| c.banks(LENGTH)[usize::from(u > 0.0)];
        for u in [l, r] {
            stick(
                p,
                v,
                on_run(c, LENGTH, u, base(u)),
                on_run(c, LENGTH, u, 4.0),
                0.08,
                grey(DARK),
            );
        }
        if let (Some((a, z)), Some((b, _))) = (
            v.eye.see(on_run(c, LENGTH, l, 3.7)),
            v.eye.see(on_run(c, LENGTH, r, 3.7)),
        ) {
            p.line(a, b, v.eye.px(z) * 0.28, 1.0, tint(BANNER, 0.9));
        }
    }
    if (sa..sb).contains(&BOARD_AT) {
        clock_board(p, c, v, BOARD_AT);
    }
}

/// The board at the run's end, beside it: a slab of dark sand on two stakes, its figures brushed out of
/// it so the light shows through (the board the rounds are kept on, `board.rs`).
fn clock_board(p: &mut Painter, c: &Course, v: &View, s: f64) {
    let u0 = 1.5;
    let u1 = 5.3;
    let base = 0.0;
    let pt = |u: f64, h: f64| v.eye.see(on_run(c, s, u, base + h));
    for u in [u0 + 0.3, u1 - 0.3] {
        stick(
            p,
            v,
            on_run(c, s, u, base),
            on_run(c, s, u, base + 1.3),
            0.08,
            grey(0.2),
        );
    }
    let (Some((a0, z)), Some((a1, _)), Some((b0, _)), Some((b1, _))) =
        (pt(u0, 1.2), pt(u1, 1.2), pt(u0, 2.9), pt(u1, 2.9))
    else {
        return;
    };
    quad(p, [a0, a1, b0, b1], grey(0.17));
    let fr = (v.eye.px(z) * 0.09).max(0.7);
    for (x, y) in [(a0, a1), (a1, b1), (b1, b0), (b0, a0)] {
        p.line(x, y, fr, fr, grey(0.2));
    }
    if let Some((t, done)) = v.mood.time {
        let h = (a0[1] - b0[1]).abs() * 0.62;
        let x = b0[0] + (b1[0] - b0[0]) * 0.1;
        crate::board::write(
            p,
            &format!("{t:.2}"),
            [x, b0[1] + h * 0.3],
            h,
            done,
            grey(0.93),
        );
    }
}
