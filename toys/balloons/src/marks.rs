//! Pass the phone: each colour's last flight stays while the toy is open: the crayon track of its last
//! approach, ending at the key, with a big cross where its rim came nearest and a crayon bracket from
//! there to the key, so who came closest is seen at the pole; or, for a key taken, a pennant on the pole
//! and a crayon sun in its colour on the sun's path, where the sun was then (the lower, the
//! sooner). A flight that never came near the key leaves only its track.
//! Kept through save and restore; up to four colours.

use crate::draw::{Brush, View, PLAYERS};
use crate::flight::{Round, KEY_H, KEY_X, NEAR, POLE_TOP, POLE_X, RIM, ROUND, SUNUP, TRAIL_MAX};

/// How much of a flight a mark keeps: its last approach to the key (points of the trail, 12 s).
const APPROACH: usize = 60;

#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub player: usize,
    pub trail: Vec<[f32; 2]>,
    pub best: f64,
    pub best_at: [f64; 2],
    pub grabbed: bool,
    /// When in the morning it ended (s): for a key taken, how high the sun was.
    pub t: f64,
}

impl Mark {
    pub fn of(player: usize, r: &Round) -> Mark {
        Mark {
            player,
            trail: {
                let end = r.best_i.min(r.trail.len());
                let mut t = r.trail[end.saturating_sub(APPROACH)..end].to_vec();
                if r.best.is_finite() {
                    t.push([r.best_at[0] as f32, (r.best_at[1] - RIM) as f32]);
                }
                t
            },
            best: r.best,
            best_at: r.best_at,
            grabbed: r.end.is_some_and(|e| e.1 == crate::flight::End::Grabbed),
            t: r.end.map_or(r.t, |e| e.0),
        }
    }

    pub fn draw(&self, wax: &mut Brush, v: &View, press: f32, boil: u32) {
        let c = PLAYERS[self.player % PLAYERS.len()];
        track(wax, v, &self.trail, c, press * 0.8, boil);
        if self.grabbed {
            sun_mark(wax, v, self.player, self.t, boil);
        } else if self.best < NEAR {
            cross(wax, v, self.player, self.best_at[1], boil);
        }
    }
}

/// The sun's path up from the crest, a crayon arc with a tick every few seconds of the morning and a bar
/// where the box breaks: the morning's clock, on which every key taken leaves its sun.
pub fn sun_path(wax: &mut Brush, v: &View, boil: u32) {
    let gold = [1.0, 0.80, 0.36];
    let n = 24;
    let mut arc = [[0.0f32; 2]; 25];
    for (i, q) in arc.iter_mut().enumerate() {
        *q = crate::valley::sun(v, i as f32 / n as f32);
    }
    wax.crayon(&arc, 0.7 * v.ppp, gold, 0.55, 1690, boil);
    for i in 1..n {
        if i % 4 == 0 {
            across(
                wax,
                v,
                i as f32 / n as f32,
                0.012 * v.w,
                gold,
                0.6,
                1691 + i as u32,
                boil,
            );
        }
    }
    across(wax, v, 1.0, 0.07 * v.w, gold, 0.8, 1700, boil);
}

/// A crayon stroke across the sun's path at `dawn`, `half` long each side.
#[allow(clippy::too_many_arguments)] // (the brush, where, how long, and the crayon's colour, press and seed)
fn across(
    wax: &mut Brush,
    v: &View,
    dawn: f32,
    half: f32,
    c: [f32; 3],
    press: f32,
    seed: u32,
    boil: u32,
) {
    let p = crate::valley::sun(v, dawn);
    let u = beside(v, dawn);
    let n = [u[0] * half, u[1] * half];
    wax.crayon(
        &[[p[0] - n[0], p[1] - n[1]], [p[0] + n[0], p[1] + n[1]]],
        0.9 * v.ppp,
        c,
        press,
        seed,
        boil,
    );
}

/// A crayon sun in a colour beside the sun's path, ticked to where the sun was when that colour took the key: the
/// lower, the sooner.
pub fn sun_mark(wax: &mut Brush, v: &View, player: usize, t: f64, boil: u32) {
    let c = PLAYERS[player % PLAYERS.len()];
    let dawn = (t / SUNUP).clamp(0.0, ROUND / SUNUP) as f32;
    let on = crate::valley::sun(v, dawn);
    // beside the path, up in the sky, clear of the sun itself, with a tick across to its place on it
    let n = beside(v, dawn);
    let p = [on[0] + n[0] * 0.105 * v.w, on[1] + n[1] * 0.105 * v.w];
    let r = 0.034 * v.w;
    let seed = 1720 + player as u32 * 40;
    let mut ring = [[0.0f32; 2]; 13];
    for (i, q) in ring.iter_mut().enumerate() {
        let a = i as f32 / 12.0 * std::f32::consts::TAU;
        *q = [p[0] + r * a.cos(), p[1] + r * a.sin()];
    }
    wax.disc(p, r * 0.85, [c[0], c[1], c[2], 0.9]);
    wax.crayon(&ring, 1.0 * v.ppp, c, 0.95, seed, boil);
    for i in 0..8u32 {
        let a = i as f32 * std::f32::consts::TAU / 8.0 + 0.3;
        let (s, cs) = a.sin_cos();
        wax.crayon(
            &[
                [p[0] + cs * r * 1.3, p[1] + s * r * 1.3],
                [p[0] + cs * r * 1.85, p[1] + s * r * 1.85],
            ],
            0.9 * v.ppp,
            c,
            0.9,
            seed + 1 + i,
            boil,
        );
    }
    let a = [on[0] + n[0] * 0.01 * v.w, on[1] + n[1] * 0.01 * v.w];
    let b = [p[0] - n[0] * r * 2.0, p[1] - n[1] * r * 2.0];
    wax.crayon(&[a, b], 0.8 * v.ppp, c, 0.85, seed + 20, boil);
}

/// The unit normal to the sun's path at `dawn` on its upper left, the sky's side.
fn beside(v: &View, dawn: f32) -> [f32; 2] {
    let p = crate::valley::sun(v, dawn);
    let q = crate::valley::sun(v, dawn + 0.02);
    let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
    let l = (dx * dx + dy * dy).sqrt().max(1e-3);
    [dy / l, -dx / l]
}

/// A bracket from the key to where a colour's rim came nearest, and a big cross there, set off to the
/// side by colour so that four can be told apart.
pub fn cross(wax: &mut Brush, v: &View, player: usize, rim: f64, boil: u32) {
    let c = PLAYERS[player % PLAYERS.len()];
    let seed = 300 + player as u32 * 11;
    let r = 1.8 * v.ppp;
    let dx = (1.6 + 1.3 * player as f64) * if player.is_multiple_of(2) { -1.0 } else { 1.0 };
    let key = v.at(KEY_X + dx, KEY_H, 1.0);
    let p = v.at(KEY_X + dx, rim, 1.0);
    let tick = 0.5 * v.s;
    wax.crayon(
        &[[key[0] - tick, key[1]], key, p, [p[0] - tick, p[1]]],
        r * 0.6,
        c,
        0.8,
        seed + 2,
        boil,
    );
    let a = 1.4 * v.s;
    wax.crayon(
        &[[p[0] - a, p[1] - a], [p[0] + a, p[1] + a]],
        r,
        c,
        0.95,
        seed,
        boil,
    );
    wax.crayon(
        &[[p[0] + a, p[1] - a], [p[0] - a, p[1] + a]],
        r,
        c,
        0.95,
        seed + 1,
        boil,
    );
}

/// A flight's track in crayon, at the basket.
pub fn track(wax: &mut Brush, v: &View, trail: &[[f32; 2]], c: [f32; 3], press: f32, boil: u32) {
    if trail.len() < 2 {
        return;
    }
    let mut pts = [[0.0f32; 2]; 64];
    // in runs of up to 64 points, each run beginning where the last ended
    let mut i = 0;
    while i + 1 < trail.len() {
        let end = (i + 63).min(trail.len() - 1);
        let n = end - i + 1;
        for (k, q) in pts.iter_mut().take(n).enumerate() {
            let t = trail[i + k];
            *q = v.at(t[0] as f64, t[1] as f64 + RIM * 0.5, 1.0);
        }
        wax.crayon(&pts[..n], 1.3 * v.ppp, c, press, 500 + i as u32, boil);
        i = end;
    }
}

/// The marks as text: the next colour, then a line a mark.
pub fn save(marks: &[Option<Mark>; 4], next: usize) -> String {
    let mut s = format!("balloons 2 {next}\n");
    for m in marks.iter().flatten() {
        s.push_str(&format!(
            "{} {} {:.2} {:.2} {:.2} {:.2}",
            m.player,
            m.grabbed as u8,
            m.best.min(999.0),
            m.best_at[0],
            m.best_at[1],
            m.t
        ));
        for p in &m.trail {
            s.push_str(&format!(" {:.1},{:.1}", p[0], p[1]));
        }
        s.push('\n');
    }
    s
}

/// The marks back from `save`'s text; None for anything else.
pub fn restore(s: &str) -> Option<([Option<Mark>; 4], usize)> {
    let mut lines = s.lines();
    let head: Vec<&str> = lines.next()?.split_whitespace().collect();
    if head.len() != 3 || head[0] != "balloons" || head[1] != "2" {
        return None;
    }
    let next: usize = head[2].parse().ok().filter(|n| *n < 4)?;
    let mut marks: [Option<Mark>; 4] = Default::default();
    for line in lines.take(4) {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() < 6 {
            continue;
        }
        let num = |i: usize| w[i].parse::<f64>().ok().filter(|v| v.is_finite());
        let (Some(p), Some(g), Some(best), Some(bx), Some(bh), Some(t)) = (
            w[0].parse::<usize>().ok().filter(|p| *p < 4),
            w[1].parse::<u8>().ok(),
            num(2),
            num(3),
            num(4),
            num(5),
        ) else {
            continue;
        };
        let trail: Vec<[f32; 2]> = w[6..]
            .iter()
            .take(TRAIL_MAX)
            .filter_map(|xy| {
                let (x, h) = xy.split_once(',')?;
                let (x, h) = (x.parse::<f32>().ok()?, h.parse::<f32>().ok()?);
                (x.is_finite() && h.is_finite())
                    .then_some([x.clamp(-200.0, 200.0), h.clamp(0.0, 200.0)])
            })
            .collect();
        marks[p] = Some(Mark {
            player: p,
            trail,
            best: best.clamp(0.0, 999.0),
            best_at: [
                bx.clamp(POLE_X - 8.0, POLE_X + 5.0),
                bh.clamp(0.0, POLE_TOP + 200.0),
            ],
            grabbed: g == 1,
            t: t.clamp(0.0, ROUND),
        });
    }
    Some((marks, next))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_come_back_as_they_went() {
        let mut marks: [Option<Mark>; 4] = Default::default();
        marks[2] = Some(Mark {
            player: 2,
            trail: vec![[-40.0, 30.0], [-39.5, 29.0]],
            best: 3.25,
            best_at: [18.0, 17.0],
            grabbed: false,
            t: 21.5,
        });
        let (back, next) = restore(&save(&marks, 3)).unwrap();
        assert_eq!(next, 3);
        let m = back[2].as_ref().unwrap();
        assert_eq!(m.trail.len(), 2);
        assert!((m.best - 3.25).abs() < 0.01);
        assert!((m.t - 21.5).abs() < 0.01);
        assert!(restore("garbage\n1 2 3").is_none());
        assert!(restore("").is_none());
    }
}
