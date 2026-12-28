//! Pass the phone: each colour's last flight stays while the toy is open: the crayon track of its last
//! approach, ending at the key, with a big cross where its rim came nearest and a crayon bracket from
//! there to the key (or a pennant on the pole when it took it), so who came closest is seen at the pole.
//! Kept through save and restore; up to four colours.

use crate::draw::{Brush, View, PLAYERS};
use crate::flight::{Round, KEY_H, KEY_X, POLE_TOP, POLE_X, RIM, TRAIL_MAX};

/// How much of a flight a mark keeps: its last approach to the key (points of the trail, 12 s).
const APPROACH: usize = 60;

#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub player: usize,
    pub trail: Vec<[f32; 2]>,
    pub best: f64,
    pub best_at: [f64; 2],
    pub grabbed: bool,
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
        }
    }

    pub fn draw(&self, wax: &mut Brush, v: &View, press: f32, boil: u32) {
        let c = PLAYERS[self.player % PLAYERS.len()];
        track(wax, v, &self.trail, c, press * 0.8, boil);
        if self.grabbed || self.best >= 30.0 {
            return;
        }
        cross(wax, v, self.player, self.best_at[1], boil);
    }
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
    let mut s = format!("balloons 1 {next}\n");
    for m in marks.iter().flatten() {
        s.push_str(&format!(
            "{} {} {:.2} {:.2} {:.2}",
            m.player,
            m.grabbed as u8,
            m.best.min(999.0),
            m.best_at[0],
            m.best_at[1]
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
    if head.len() != 3 || head[0] != "balloons" || head[1] != "1" {
        return None;
    }
    let next: usize = head[2].parse().ok().filter(|n| *n < 4)?;
    let mut marks: [Option<Mark>; 4] = Default::default();
    for line in lines.take(4) {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() < 5 {
            continue;
        }
        let num = |i: usize| w[i].parse::<f64>().ok().filter(|v| v.is_finite());
        let (Some(p), Some(g), Some(best), Some(bx), Some(bh)) = (
            w[0].parse::<usize>().ok().filter(|p| *p < 4),
            w[1].parse::<u8>().ok(),
            num(2),
            num(3),
            num(4),
        ) else {
            continue;
        };
        let trail: Vec<[f32; 2]> = w[5..]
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
        });
        let (back, next) = restore(&save(&marks, 3)).unwrap();
        assert_eq!(next, 3);
        let m = back[2].as_ref().unwrap();
        assert_eq!(m.trail.len(), 2);
        assert!((m.best - 3.25).abs() < 0.01);
        assert!(restore("garbage\n1 2 3").is_none());
        assert!(restore("").is_none());
    }
}
