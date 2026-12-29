//! The marks on the players' ants and their chains: each player's card badge in its own colour, hung on a
//! thread from its ant; a finger's chalk ring; the inked strain by a chain being hauled.

use crate::chalk;
use crate::dye::{self, Dye};
use crate::scene::{Layout, View};
use crate::sim::{Ant, Nest, Stage, Who};
use crate::stand::{hash, Kind, Stand};

/// Inked effort: short strokes flaring out from a chain being hauled, redrawn in new places every
/// exposure, as a cartoonist marks a strain.
#[allow(clippy::too_many_arguments)] // (where the chain is, how hard, and the exposure)
pub fn effort_lines(
    st: &mut Stand,
    l: &Layout,
    x: f32,
    yf: f32,
    ym: f32,
    haul: f32,
    frame: f32,
    ci: usize,
) {
    let a = l.a;
    let n = 2 + (haul * 2.5) as usize;
    for side in [-1.0f32, 1.0] {
        for k in 0..n {
            let s = hash(frame + k as f32, ci as f32 + side);
            let top = yf - 1.6 * a;
            let y = top + (ym - top) * (0.1 + 0.8 * (k as f32 + s * 0.6) / n as f32);
            let x0 = x + side * (0.42 + 0.12 * s) * a;
            let len = (0.18 + 0.16 * haul) * a;
            let p = [[x0, y], [x0 + side * len, y - 0.35 * len]];
            st.chalk(
                &p,
                2.4 * l.ppp,
                0.95,
                200.0 + k as f32 + side,
                Kind::Ink,
                1.0,
            );
        }
    }
}

/// A player's ant is marked: a big card badge in its player's colour, its number inked, hung on a thread
/// from the ant (it hops when a seam is woven); a finger's own ant ringed in chalk.
#[allow(clippy::too_many_arguments)] // (one ant's badge reads the nest's moment and the exposure)
pub fn mark(
    st: &mut Stand,
    dye: &mut Dye,
    l: &Layout,
    nest: &Nest,
    ant_: &Ant,
    number: Option<u8>,
    c: [f32; 2],
    ci: usize,
    v: &View,
    work: &mut Vec<[f32; 2]>,
) {
    let a = l.a;
    let alpha = if ant_.grips() { 0.95 } else { 0.6 };
    match ant_.who {
        Who::Pad(_) => {
            if let Some(n) = number {
                let hop = match nest.stage {
                    Stage::Shift(s) if s < 1.2 && !v.steady => {
                        0.35 * a * (s / 0.4 * std::f32::consts::PI).sin().abs()
                    }
                    _ => 0.0,
                };
                // every badge hangs to the same side (the last chain's inward), so no two can touch
                let side = if ci + 1 < nest.chains.len() {
                    1.0
                } else {
                    -1.0
                };
                let tc = [c[0] + side * 0.72 * a, c[1] - 0.15 * a - hop];
                badge(st, dye, work, tc, 0.36 * a, n, alpha);
                st.chalk(
                    &[
                        [c[0] + side * 0.12 * a, c[1]],
                        [tc[0] - side * 0.3 * a, tc[1]],
                    ],
                    1.6 * l.ppp,
                    0.8,
                    f32::from(n) + 300.0,
                    Kind::Chalk,
                    1.0,
                );
            }
        }
        Who::Hand => {
            let ring: Vec<[f32; 2]> = (0..=24)
                .map(|k| {
                    let t = k as f32 / 24.0 * std::f32::consts::TAU + 0.3;
                    [c[0] + 0.42 * a * t.cos(), c[1] + 0.6 * a * t.sin()]
                })
                .collect();
            st.chalk(&ring, 0.06 * a, alpha, 3.0, Kind::Chalk, 0.96);
        }
        Who::Colony(_) => {}
    }
}

/// A round card badge `r` across the half, washed in player `n`'s colour, its number inked big.
#[allow(clippy::too_many_arguments)] // (where, how big, whose, how bright, and the stand's buffers)
pub fn badge(
    st: &mut Stand,
    dye: &mut Dye,
    work: &mut Vec<[f32; 2]>,
    tc: [f32; 2],
    r: f32,
    n: u8,
    alpha: f32,
) {
    let digits = if n >= 10 { 2.0 } else { 1.0 };
    let tag = crate::stand::ellipse(tc, [r * (1.0 + 0.25 * (digits - 1.0)), r], 0.0, 22);
    st.piece(
        &tag,
        tc,
        0.0,
        [
            0.98 * alpha.max(0.8),
            Kind::Paper as u32 as f32,
            0.0,
            600.0 + f32::from(n),
        ],
    );
    dye.wash(&tag, dye::player(n), 1.0, 0.08 * r, f32::from(n));
    let th = 1.15 * r;
    let w = th * 0.62 * digits * 1.05;
    chalk::number(
        st,
        work,
        u32::from(n),
        [tc[0] - 0.5 * w, tc[1] - 0.5 * th],
        th,
        alpha,
        f32::from(n) * 7.0,
        Kind::Ink,
    );
}
