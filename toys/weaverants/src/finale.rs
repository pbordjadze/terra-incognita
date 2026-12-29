//! The nest done: the camera's stand set up again wider, the whole nest at the tip of its twig, its leaves
//! drawn round into a ball and every seam stitched white; the room's own ants stand on top of it with their
//! badges, the colony streams round it, the artist's hand rings it in chalk, the rain comes on, and the
//! camera's iris closes on it.

use crate::ant::{ant, Pose};
use crate::dye::{self, Dye, LEAF, LEAF_OLD, TWIG};
use crate::marks::badge;
use crate::scene::Layout;
use crate::sim::DONE_FOR;
use crate::stand::{bar, hash, Kind, Stand};
use crate::{chalk, hand};

/// A leaf's outline: pointed at both ends, widest a little before the middle.
pub fn leaf(c: [f32; 2], len: f32, wid: f32, turn: f32, n: usize) -> Vec<[f32; 2]> {
    let (s, co) = turn.sin_cos();
    let mut o = Vec::with_capacity(2 * n);
    for side in [1.0f32, -1.0] {
        for k in 0..n {
            let u = if side > 0.0 {
                k as f32 / n as f32
            } else {
                1.0 - k as f32 / n as f32
            };
            let x = (u - 0.5) * len;
            let y = side
                * wid
                * 0.5
                * (std::f32::consts::PI * u).sin().max(0.0).powf(0.85)
                * (1.0 - 0.25 * u);
            o.push([c[0] + x * co - y * s, c[1] + x * s + y * co]);
        }
    }
    o
}

/// The finished nest, `s` seconds into the finale.
#[allow(clippy::too_many_arguments)] // (the finale's one picture reads the frame's clock and the sketches)
pub fn draw(
    st: &mut Stand,
    dye: &mut Dye,
    l: &Layout,
    s: f32,
    t: f32,
    frame: f32,
    built: u32,
    players: &[u8],
    forest: &[Vec<[f32; 2]>],
    work: &mut Vec<[f32; 2]>,
) {
    let [w, h] = l.size;
    st.board(l.size, 11.0);
    chalk::sketch(
        st,
        work,
        forest,
        |p| [p[0] * w, p[1] * h],
        2.2 * l.ppp,
        0.3,
        1.0,
        40.0,
    );
    let m = w.min(h);
    let c = [0.54 * w, 0.5 * h];
    twig(st, dye, l.size, c, m);
    leaves(st, dye, c, m);
    seams(st, dye, c, m, l.ppp);
    walkers(st, dye, c, m, s, t);
    crew(st, dye, c, m, s, t, frame, players, work);
    ring(st, dye, c, m, s, l.ppp);
    let rain = ((s - 4.0) / 3.0).clamp(0.0, 1.0) * 0.7;
    chalk::rain(st, dye, l.size, frame, rain, l.ppp);
    let th = 0.06 * m;
    chalk::tally(
        st,
        built,
        [0.04 * w, 0.06 * h],
        th,
        9.0 + hash(built as f32, 1.0),
    );
    // the iris closes on the nest
    let u = ((s - (DONE_FOR - 2.2)) / 2.0).clamp(0.0, 1.0);
    if u > 0.0 {
        let far = w.hypot(h);
        st.iris(l.size, [c[0], c[1] - 0.05 * m], far * (1.0 - u).powf(1.6));
    }
}

/// The room's ants, standing on the nest's crown, each with its badge (they hop as they arrive).
#[allow(clippy::too_many_arguments)] // (the nest's place and size, the clock, and who played)
fn crew(
    st: &mut Stand,
    dye: &mut Dye,
    c: [f32; 2],
    m: f32,
    s: f32,
    t: f32,
    frame: f32,
    players: &[u8],
    work: &mut Vec<[f32; 2]>,
) {
    let n = players.len().min(15);
    for (k, &num) in players.iter().take(15).enumerate() {
        let u = if n > 1 {
            k as f32 / (n - 1) as f32
        } else {
            0.5
        };
        let a = std::f32::consts::PI * (1.15 + 0.7 * u);
        let arrive = ((s - 0.4 - 0.15 * k as f32) / 0.8).clamp(0.0, 1.0);
        let r = 0.27 * m + (1.0 - arrive) * 0.4 * m;
        let p = [c[0] + r * a.cos() * 0.85, c[1] + r * a.sin() * 0.7];
        let dir = [a.cos(), a.sin()];
        let pose = Pose {
            walk: if arrive < 1.0 { t * 2.4 } else { 0.0 },
            mark: Some(dye::player(num)),
            tone: 0.98,
            ..Pose::worker(800 + u32::from(num), t, frame)
        };
        ant(st, dye, p, dir, 0.12 * m, pose);
        let hop = if arrive >= 1.0 {
            0.04 * m * ((t * 3.0 + k as f32).sin()).abs()
        } else {
            0.0
        };
        let tc = [p[0] + dir[0] * 0.13 * m, p[1] + dir[1] * 0.13 * m - hop];
        badge(st, dye, work, tc, 0.035 * m, num, 0.95);
    }
}

/// The artist's chalk ring round the finished nest, drawn by hand.
fn ring(st: &mut Stand, dye: &mut Dye, c: [f32; 2], m: f32, s: f32, ppp: f32) {
    let u = ((s - 1.2) / 1.6).clamp(0.0, 1.0);
    if u <= 0.0 {
        return;
    }
    let pts: Vec<[f32; 2]> = (0..=40)
        .map(|k| {
            let a = k as f32 / 40.0 * 1.08 * std::f32::consts::TAU - 2.0;
            let r = 0.43 * m * (1.0 + 0.03 * (a * 3.0).sin());
            [c[0] + r * a.cos() * 1.1, c[1] + r * a.sin() * 0.88]
        })
        .collect();
    st.chalk(&pts, 4.0 * ppp, 0.95, 77.0, Kind::Chalk, u);
    if u < 1.0 {
        let k = ((pts.len() - 1) as f32 * u) as usize;
        hand::hand(st, dye, pts[k], 0.17 * m, -0.5, false, 4.0);
    }
}

/// The twig, in from the left, the nest at its tip.
fn twig(st: &mut Stand, dye: &mut Dye, [w, h]: [f32; 2], c: [f32; 2], m: f32) {
    let twig = [
        [-0.05 * w, 0.32 * h],
        [0.25 * w, 0.4 * h],
        [c[0] - 0.1 * m, c[1] - 0.05 * m],
    ];
    for k in 0..2 {
        let o = bar(
            twig[k],
            twig[k + 1],
            0.035 * m * (1.0 - 0.35 * k as f32),
            0.03 * m * (1.0 - 0.4 * k as f32),
        );
        st.piece(
            &o,
            twig[k],
            0.0,
            [0.8, Kind::Paper as u32 as f32, 0.0, 30.0 + k as f32],
        );
        dye.wash(&o, TWIG, 0.8, 0.008 * m, 30.0 + k as f32);
    }
}

/// The leaves drawn round, each over the last.
fn leaves(st: &mut Stand, dye: &mut Dye, c: [f32; 2], m: f32) {
    let n = 7;
    for k in 0..n {
        let a = k as f32 / n as f32 * std::f32::consts::TAU + 0.4;
        let r = 0.17 * m;
        let lc = [c[0] + r * a.cos() * 0.8, c[1] + r * a.sin() * 0.62];
        let o = leaf(lc, 0.52 * m, 0.24 * m, a + 1.45, 20);
        st.piece(
            &o,
            lc,
            a + 1.45,
            [
                0.9 - 0.03 * (k % 2) as f32,
                Kind::Leaf as u32 as f32,
                0.52 * m,
                50.0 + k as f32,
            ],
        );
        dye.wash(
            &o,
            if k % 2 == 0 { LEAF } else { LEAF_OLD },
            0.85,
            0.01 * m,
            50.0 + k as f32,
        );
    }
}

/// The seams between the leaves, stitched with silk.
fn seams(st: &mut Stand, dye: &mut Dye, c: [f32; 2], m: f32, ppp: f32) {
    let n = 7;
    for k in 0..n {
        let a = (k as f32 + 0.5) / n as f32 * std::f32::consts::TAU + 0.4;
        let mut pts = Vec::with_capacity(24);
        for j in 0..18 {
            let u = j as f32 / 17.0;
            let r = (0.05 + 0.24 * u) * m;
            let side = if j % 2 == 0 { -1.0 } else { 1.0 } * 0.012 * m;
            pts.push([
                c[0] + r * a.cos() * 0.8 - a.sin() * side,
                c[1] + r * a.sin() * 0.62 + a.cos() * side,
            ]);
        }
        st.chalk(&pts, 1.8 * ppp, 0.95, 60.0 + k as f32, Kind::Silk, 1.0);
        for p in pts.windows(2) {
            dye.wash(
                &bar(p[0], p[1], 0.02 * m, 0.02 * m),
                [1.0, 1.0, 1.0],
                0.7,
                0.004 * m,
                61.0 + k as f32,
            );
        }
    }
}

/// Ants about the outside, going in.
fn walkers(st: &mut Stand, dye: &mut Dye, c: [f32; 2], m: f32, s: f32, t: f32) {
    for k in 0..9 {
        let a = k as f32 * 0.7 + t * 0.25 * if k % 2 == 0 { 1.0 } else { -0.7 };
        let r = 0.29 * m * (1.0 - (s / 8.0).clamp(0.0, 1.0) * 0.3);
        let p = [c[0] + r * a.cos() * 0.82, c[1] + r * a.sin() * 0.66];
        let dir = [-a.sin(), a.cos()];
        let pose = Pose {
            walk: t * 2.4 + k as f32 * 0.3,
            ..Pose::worker(700 + k, t, 0.0)
        };
        ant(st, dye, p, dir, 0.11 * m, pose);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_leaf_is_cut_whole() {
        let o = leaf([500.0, 500.0], 300.0, 140.0, 0.7, 20);
        let mut st = Stand::new(1.5);
        st.piece(
            &o,
            [500.0, 500.0],
            0.7,
            [0.9, Kind::Leaf as u32 as f32, 300.0, 50.0],
        );
        let mut area = 0.0;
        for t in st.idx.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| st.verts[i as usize].pos);
            area += ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs() * 0.5;
        }
        // (a tip's sine just under zero once made every corner NaN, and the nest was never drawn)
        assert!(area > 0.8 * 2.0 * 0.6 * 300.0 * 70.0, "{area}");
    }
}
