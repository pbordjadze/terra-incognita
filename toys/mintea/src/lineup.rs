//! The round's end: every player's glass lifted from its place and stood side by side on the front of
//! the tray, at one size, so their heads of foam can be compared at a glance (the best with its sprig
//! of mint and a rosette behind it, a glass left untouched turned over as it is carried, standing on its
//! mouth, clear and empty); then the glasses are taken away and the next round begins.

use crate::cut::{Ink, Look, Stand};
use crate::glass::BASE;
use crate::glass::{self, Extra, Pose};
use crate::pour::{DEPTH, R_TOP};
use crate::scene::{smooth, star, Layout};
use crate::tea::{Phase, Tea, LINEUP, PLAYERS};

/// How long the glasses take to come into line, and to be taken away (s).
const RISE: f32 = 0.9;
const AWAY: f32 = 0.7;

/// Where each kept glass stands in the line, `rise` 0 at its place, 1 in the line.
fn poses(tea: &Tea, at: &Layout, rise: f32, away: f32) -> Vec<(usize, Pose)> {
    let present: Vec<usize> = (0..PLAYERS).filter(|i| tea.marks[*i].is_some()).collect();
    let n = present.len().max(1) as f32;
    let k = (at.s * 1.6).min(at.w / n.max(3.0) / (2.0 * R_TOP + 1.8));
    let foot = at.tray[1] + at.tray_r[1] * 0.3;
    let mouth_y = foot - (DEPTH + 1.1) * k;
    // taken away: down off the table's front
    let drop = away * (at.h - mouth_y + 2.0 * k);
    present
        .iter()
        .enumerate()
        .map(|(j, &i)| {
            let line = [at.w * (j as f32 + 0.5) / n, mouth_y + drop];
            let seat = at.seats[i];
            let kk = at.s * at.seat_k;
            // lifted a little on its way, as a hand carries it
            let lift = (rise * std::f32::consts::PI).sin() * 4.0 * at.s;
            let kr = kk + (k - kk) * rise;
            // a glass never poured is turned over about its middle as it is carried
            let turn = if dry(tea, i) {
                std::f32::consts::PI * rise
            } else {
                0.0
            };
            let half = (DEPTH + BASE) * 0.5 * kr;
            let mid = [
                seat[0] + (line[0] - seat[0]) * rise,
                seat[1] + (line[1] - seat[1]) * rise - lift + half,
            ];
            (
                i,
                Pose {
                    at: [mid[0] - turn.sin() * half, mid[1] - turn.cos() * half],
                    turn,
                    k: kr,
                },
            )
        })
        .collect()
}

/// Whether player `i`'s glass was never poured (left untouched and set out).
fn dry(tea: &Tea, i: usize) -> bool {
    tea.marks[i]
        .as_ref()
        .is_some_and(|m| m.tea <= 0.0 && m.foam <= 0.0)
}

/// Lays the line, in front of everything else on the table.
pub fn lay(st: &mut Stand, tea: &Tea, at: &Layout, drawing: i64) {
    let Phase::Done(t) = tea.phase else {
        return;
    };
    let rise = smooth(t / RISE);
    let away = smooth((t - (LINEUP - AWAY)) / AWAY);
    let best = tea.best();
    let poses = poses(tea, at, rise, away);
    // the rosette behind the best, opening as the line forms
    if let Some((_, p)) = poses.iter().find(|(i, _)| Some(*i) == best) {
        let c = [p.at[0], p.at[1] + DEPTH * 0.45 * p.k];
        let r = (R_TOP + 4.2) * p.k * (1.0 - away) * smooth((t - 0.6) / 0.5);
        if r > 1.0 {
            for (j, (rr, col)) in [(1.0f32, [0.95, 0.78, 0.4]), (0.78, [0.12, 0.4, 0.32])]
                .iter()
                .enumerate()
            {
                let turn = j as f32 * std::f32::consts::FRAC_PI_8;
                st.piece(
                    &star(c, r * rr, turn),
                    c,
                    0.0,
                    Look::inked(*col, Ink::Acrylic, 0.0, 0.0, 195.0 + j as f32),
                );
            }
        }
    }
    for (i, pose) in &poses {
        let Some(m) = &tea.marks[*i] else {
            continue;
        };
        let extra = Extra {
            rising: false,
            seed: 140.0 + 7.0 * *i as f32,
            drawing,
            dry: dry(tea, *i),
        };
        glass::lay(st, &m.glass(*i), *pose, &extra);
        if best == Some(*i) {
            glass::sprig(st, *pose, 150.0);
        }
    }
}
