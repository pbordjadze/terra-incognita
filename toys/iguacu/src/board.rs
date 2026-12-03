//! The background painting on its board, laid once: a gouache sky and pool, and between them the falls'
//! rock and the forest collaged from magazine and newspaper cuttings, as Ypê Nakashima made *Piconzé*'s
//! backgrounds (the sky's blue and the ground's brown in gouache, the rest cut from magazines and
//! newspapers). The falls' water is not on the board: it moves, so it is on the cels (`cels.rs`).
//!
//! Also the overlay: a few leaves cut from a magazine, laid over the cels at the bottom of the frame.

use crate::falls::{Falls, ISLANDS};
use crate::stand::{bar, ellipse, hash, Edge, Kind, Look, Photo, Stand};

/// The screen: pixels, pixels a point, and the size figures are drawn at.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f32,
    pub h: f32,
    pub k: f32,
    /// The size unit for figures (the width, or less on a wide screen).
    pub s: f32,
}

impl View {
    pub fn new(w: f32, h: f32, k: f32) -> View {
        let (w, h) = (w.max(1.0), h.max(1.0));
        View {
            w,
            h,
            k: k.max(0.5),
            s: w.min(h * 0.62),
        }
    }
    /// A point of the falls (widths) in pixels.
    pub fn px(&self, p: [f32; 2]) -> [f32; 2] {
        [p[0] * self.w, p[1] * self.w]
    }
}

fn mag(what: Photo, tint: [f32; 3], seed: f32, near: f32) -> Look {
    Look::of(
        Kind::Magazine,
        [tint[0], tint[1], tint[2], 1.0],
        seed,
        [what as u32 as f32, near],
    )
}

fn news(what: Photo, paper: [f32; 3], seed: f32, near: f32) -> Look {
    Look::of(
        Kind::News,
        [paper[0], paper[1], paper[2], 1.0],
        seed,
        [what as u32 as f32, near],
    )
}

fn gouache(seed: f32) -> Look {
    Look::of(Kind::Gouache, [1.0; 4], seed, [0.0, 0.0])
}

/// A lumpy crown of trees along a band from `x0` to `x1`, its tops near `top` and its foot at `foot`.
fn crowns(x0: f32, x1: f32, top: f32, foot: f32, bump: f32, seed: f32) -> Vec<[f32; 2]> {
    let mut o = vec![[x1, foot], [x0, foot]];
    let n = (((x1 - x0) / (bump * 0.8)).ceil() as usize).clamp(3, 60);
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let x = x0 + (x1 - x0) * t;
        let crown = (t * n as f32 * std::f32::consts::PI).sin().abs();
        let y = top + bump * (0.9 - 0.9 * crown + 0.6 * hash(seed, i as f32));
        o.push([x, y]);
    }
    o
}

/// A rough rectangle, turned a little, as a cutting usually is.
fn sheet(c: [f32; 2], half: [f32; 2], turn: f32) -> Vec<[f32; 2]> {
    let (s, co) = turn.sin_cos();
    [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
        .iter()
        .map(|q| {
            let (x, y) = (q[0] * half[0], q[1] * half[1]);
            [c[0] + x * co - y * s, c[1] + x * s + y * co]
        })
        .collect()
}

/// The painting under the falls, onto an empty stand.
pub fn lay(st: &mut Stand, v: &View, f: &Falls) {
    st.clear();
    let (w, h) = (v.w, v.h);
    let lip = f.lip * w;
    let base = f.base * w;
    sky(st, v, lip);
    // the far forest above the falls, cut from a magazine's photograph of trees, bluer with distance
    for i in 0..7 {
        let x0 = w * (-0.05 + 0.16 * i as f32);
        let x1 = x0 + w * (0.2 + 0.05 * hash(i as f32, 3.0));
        let top = lip - v.s * (0.07 + 0.03 * hash(i as f32, 4.0));
        let o = crowns(x0, x1, top, lip + 0.01 * v.s, 0.025 * v.s, i as f32);
        let tint = [0.72, 0.9 + 0.06 * hash(i as f32, 5.0), 1.0];
        st.piece(
            &o,
            Edge::Torn,
            [x0, top],
            0.0,
            mag(Photo::Leaves, tint, 10.0 + i as f32, 0.0),
        );
    }
    // the river running to the brink, brushed in brown
    let river = [
        [-4.0, lip - 0.016 * v.s],
        [w + 4.0, lip - 0.016 * v.s],
        [w + 4.0, lip + 0.01 * v.s],
        [-4.0, lip + 0.01 * v.s],
    ];
    let mut g = gouache(3.0);
    g.col = [0.5, 0.4, 0.27, 1.0];
    st.piece(&river, Edge::Brush, [0.0, 0.0], 0.0, g);
    wall(st, v, lip, base);
    for (n, &(c, iw)) in ISLANDS.iter().enumerate() {
        island(st, v, c * w, iw * w, lip, base, n as f32);
    }
    pool(st, v, base, h);
}

fn sky(st: &mut Stand, v: &View, lip: f32) {
    let w = v.w;
    let from = st.verts.len();
    let o = [
        [-4.0, -4.0],
        [w + 4.0, -4.0],
        [w + 4.0, lip + 4.0],
        [-4.0, lip + 4.0],
    ];
    st.piece(&o, Edge::Brush, [0.0, 0.0], 0.0, gouache(1.0));
    st.blend_down(
        from,
        0.0,
        [0.33, 0.52, 0.72, 1.0],
        lip,
        [0.98, 0.84, 0.6, 1.0],
    );
    // a few clouds brushed in, warm on their undersides from the low sun
    for i in 0..4 {
        let fi = i as f32;
        let c = [
            w * (0.15 + 0.26 * fi + 0.1 * hash(fi, 1.0)),
            lip * (0.18 + 0.16 * fi % 0.6),
        ];
        let r = [
            v.s * (0.12 + 0.06 * hash(fi, 2.0)),
            v.s * (0.018 + 0.01 * hash(fi, 3.0)),
        ];
        let mut o = ellipse(c, r, 28, 0.0);
        for (k, p) in o.iter_mut().enumerate() {
            if p[1] < c[1] {
                p[1] -= r[1] * 0.8 * hash(fi, k as f32);
            }
        }
        let from = st.verts.len();
        st.piece(&o, Edge::Brush, c, 0.0, gouache(5.0 + fi));
        st.blend_down(
            from,
            c[1] - r[1] * 1.5,
            [0.99, 0.95, 0.9, 1.0],
            c[1] + r[1],
            [0.96, 0.78, 0.66, 1.0],
        );
    }
}

/// The wet rock behind the curtain: newspaper photographs of dark rock, torn and overlapped, with a
/// magazine's browner rock here and there, moss, and the ledges the swifts cling to.
fn wall(st: &mut Stand, v: &View, lip: f32, base: f32) {
    let w = v.w;
    let paper = [0.84, 0.81, 0.73];
    for i in 0..9 {
        let fi = i as f32;
        let c = [
            w * (0.06 + 0.12 * fi + 0.04 * hash(fi, 1.0)),
            lip + (base - lip) * (0.3 + 0.4 * hash(fi, 2.0)),
        ];
        let half = [
            w * (0.1 + 0.03 * hash(fi, 3.0)),
            (base - lip) * (0.45 + 0.15 * hash(fi, 4.0)),
        ];
        let o = sheet(c, half, (hash(fi, 5.0) - 0.5) * 0.12);
        let look = if i % 3 == 1 {
            mag(Photo::Rock, [1.0, 0.86, 0.72], 20.0 + fi, 0.6)
        } else {
            news(Photo::Rock, paper, 20.0 + fi, 0.4)
        };
        let edge = if i % 2 == 0 {
            Edge::Torn
        } else {
            Edge::Scissors
        };
        st.piece(&o, edge, c, 0.2 * (hash(fi, 6.0) - 0.5), look);
    }
    // a strip from a newspaper's page, its column of type turned sideways into a stratum of rock
    let o = sheet(
        [w * 0.83, lip + (base - lip) * 0.92],
        [w * 0.09, v.s * 0.012],
        0.03,
    );
    st.piece(
        &o,
        Edge::Scissors,
        [w * 0.74, 0.0],
        1.5708,
        news(Photo::Type, paper, 31.0, 0.0),
    );
    // the ledges, darker, and moss on them
    let rows = ledge_rows(lip, base);
    for (r, y) in rows.iter().enumerate() {
        let fr = r as f32;
        let mut x = -0.02 * w;
        while x < w {
            let len = w * (0.12 + 0.1 * hash(fr, x));
            let o = bar(
                [x, *y + v.s * 0.012],
                [x + len, *y + v.s * (0.012 + 0.006 * (hash(x, fr) - 0.5))],
                v.s * 0.007,
                v.s * 0.005,
            );
            st.piece(
                &o,
                Edge::Scissors,
                [x, *y],
                0.0,
                news(Photo::Rock, [0.5, 0.47, 0.42], 40.0 + fr, 1.0),
            );
            if hash(x, fr + 9.0) < 0.5 {
                let m = ellipse(
                    [x + len * 0.5, *y + v.s * 0.006],
                    [len * 0.2, v.s * 0.006],
                    12,
                    0.0,
                );
                st.piece(
                    &m,
                    Edge::Torn,
                    [x, *y],
                    0.0,
                    mag(Photo::Moss, [1.0, 1.0, 0.9], 50.0 + x, 1.0),
                );
            }
            x += len + w * 0.03;
        }
    }
}

/// The heights of the ledges' rows, as the falls lays its slots.
fn ledge_rows(lip: f32, base: f32) -> [f32; 5] {
    let mut r = [0.0; 5];
    for (i, y) in r.iter_mut().enumerate() {
        *y = lip + (base - lip) * (0.12 + 0.17 * i as f32);
    }
    r
}

/// A rock island between two cascades, the forest on its top, cut from magazines.
fn island(st: &mut Stand, v: &View, c: f32, iw: f32, lip: f32, base: f32, n: f32) {
    let top = lip - v.s * 0.01;
    let o = [
        [c - iw * 0.42, top],
        [c + iw * 0.4, top + v.s * 0.004],
        [c + iw * 0.55, base + v.s * 0.03],
        [c - iw * 0.58, base + v.s * 0.035],
    ];
    st.piece(
        &o,
        Edge::Scissors,
        [c, top],
        0.0,
        mag(Photo::Rock, [1.05, 0.88, 0.7], 60.0 + n, 0.8),
    );
    // ferns down its face
    for k in 0..3 {
        let fk = k as f32;
        let y = top + (base - top) * (0.2 + 0.25 * fk);
        let m = ellipse(
            [c + iw * (0.3 * hash(n, fk) - 0.15), y],
            [iw * 0.18, v.s * 0.02],
            14,
            0.4,
        );
        st.piece(
            &m,
            Edge::Torn,
            [c, y],
            0.0,
            mag(Photo::Moss, [0.9, 1.05, 0.85], 70.0 + n + fk, 1.0),
        );
    }
    let crown = crowns(
        c - iw * 0.75,
        c + iw * 0.75,
        lip - v.s * (0.12 + 0.03 * hash(n, 1.0)),
        lip + v.s * 0.03,
        0.035 * v.s,
        n + 80.0,
    );
    st.piece(
        &crown,
        Edge::Torn,
        [c, lip],
        0.0,
        mag(Photo::Leaves, [0.95, 1.0, 0.9], 80.0 + n, 0.7),
    );
}

fn pool(st: &mut Stand, v: &View, base: f32, h: f32) {
    let w = v.w;
    let from = st.verts.len();
    let o = [
        [-4.0, base],
        [w + 4.0, base],
        [w + 4.0, h + 4.0],
        [-4.0, h + 4.0],
    ];
    st.piece(&o, Edge::Brush, [0.0, 0.0], 0.0, gouache(9.0));
    st.blend_down(
        from,
        base,
        [0.6, 0.48, 0.33, 1.0],
        h,
        [0.33, 0.25, 0.16, 1.0],
    );
}

/// The overlay over the cels: big leaves cut from a magazine at the bottom corners, framing the view as
/// the walkway's forest does.
pub fn overlay(st: &mut Stand, v: &View) {
    let (w, h) = (v.w, v.h);
    let leaves: [([f32; 2], f32, f32); 5] = [
        ([-0.02, 0.99], 0.95, 0.3),
        ([0.08, 1.02], 0.75, 0.22),
        ([1.02, 0.985], 2.25, 0.27),
        ([0.93, 1.03], 2.5, 0.2),
        ([0.2, 1.04], 0.45, 0.14),
    ];
    for (n, (at, ang, len)) in leaves.iter().enumerate() {
        let fn_ = n as f32;
        let a = [at[0] * w, h - (1.0 - at[1]) * w - 0.02 * v.s];
        let l = len * v.s;
        let (s, c) = (-ang).sin_cos();
        let mut o = Vec::with_capacity(24);
        for k in 0..12 {
            let t = k as f32 / 11.0;
            let wid = (t * std::f32::consts::PI).sin().powf(0.8) * l * 0.2;
            o.push([t * l, -wid]);
        }
        for k in (0..12).rev() {
            let t = k as f32 / 11.0;
            let wid = (t * std::f32::consts::PI).sin().powf(0.8) * l * 0.2;
            o.push([t * l, wid]);
        }
        let o: Vec<[f32; 2]> = o
            .iter()
            .map(|p| [a[0] + p[0] * c - p[1] * s, a[1] + p[0] * s + p[1] * c])
            .collect();
        let tint = [0.55, 0.7 + 0.1 * hash(fn_, 1.0), 0.5];
        st.piece(
            &o,
            Edge::Scissors,
            a,
            -ang,
            mag(Photo::Leaves, tint, 90.0 + fn_, 1.0),
        );
    }
}
