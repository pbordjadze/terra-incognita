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
    // a crown every `bump` or so, each a few points round, its height its own
    let crowns = (((x1 - x0) / (1.5 * bump)).ceil() as usize).clamp(2, 40);
    let n = crowns * 5;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let x = x0 + (x1 - x0) * t;
        let k = i / 5;
        let u = (i % 5) as f32 / 5.0;
        let round = (u * std::f32::consts::PI).sin().max(0.0);
        let tall = 0.7 * hash(seed, k as f32);
        let y = top + bump * (1.4 - 0.75 * round - tall) + 0.15 * bump * hash(seed + 3.0, i as f32);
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
    // the brink's height across the screen (the horseshoe's far middle stands higher)
    let lip_at = |x: f32| f.lip_at(x / w) * w;
    sky(st, v, lip);
    // the far forest above the falls, cut from a magazine's photograph of trees, bluer with distance
    for i in 0..7 {
        let x0 = w * (-0.05 + 0.16 * i as f32);
        let x1 = x0 + w * (0.2 + 0.05 * hash(i as f32, 3.0));
        let foot = lip_at(0.5 * (x0 + x1)).max(lip_at(x0)).max(lip_at(x1));
        let top = lip_at(0.5 * (x0 + x1)) - v.s * (0.1 + 0.05 * hash(i as f32, 4.0));
        let o = crowns(x0, x1, top, foot + 0.01 * v.s, 0.035 * v.s, i as f32);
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
    let mut river: Vec<[f32; 2]> = (0..=24)
        .map(|k| {
            let x = w * k as f32 / 24.0;
            [x, lip_at(x) - 0.016 * v.s]
        })
        .collect();
    river.extend((0..=24).rev().map(|k| {
        let x = w * k as f32 / 24.0;
        [x, lip_at(x) + 0.012 * v.s]
    }));
    let mut g = gouache(3.0);
    g.col = [0.5, 0.4, 0.27, 1.0];
    st.piece(&river, Edge::Brush, [0.0, 0.0], 0.0, g);
    wall(st, v, f);
    for (n, &(c, iw)) in ISLANDS.iter().enumerate() {
        let base = f.base_at(c) * w;
        island(st, v, c * w, iw * w, lip_at(c * w), base, n as f32);
    }
    let pool_top = pool_top(v, f);
    chasm(st, v, f, pool_top);
    pool(st, v, pool_top, h);
    banks(st, v, f);
}

fn sky(st: &mut Stand, v: &View, lip: f32) {
    let w = v.w;
    let from = st.verts.len();
    let o = [
        [-4.0, -4.0],
        [w + 4.0, -4.0],
        [w + 4.0, lip + 0.25 * w],
        [-4.0, lip + 0.25 * w],
    ];
    st.piece(&o, Edge::Brush, [0.0, 0.0], 0.0, gouache(1.0));
    st.blend_down(
        from,
        0.0,
        [0.3, 0.4, 0.58, 1.0],
        lip,
        [1.0, 0.76, 0.46, 1.0],
    );
    sun(st, v, lip);
    // a few clouds brushed in, gold on their undersides from the low sun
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
            [0.98, 0.88, 0.78, 1.0],
            c[1] + r[1],
            [1.0, 0.66, 0.4, 1.0],
        );
    }
}

/// The low sun over the forest, behind the falls: a disc of gouache in an airbrushed glow.
fn sun(st: &mut Stand, v: &View, lip: f32) {
    let c = [v.w * 0.73, lip - v.s * 0.24];
    let r = v.s * 0.36;
    let o = [
        [c[0] - r, c[1] - r],
        [c[0] + r, c[1] - r],
        [c[0] + r, c[1] + r],
        [c[0] - r, c[1] + r],
    ];
    let glow = Look::of(Kind::Air, [1.0, 0.86, 0.55, 0.85], 7.0, [r, 1.0]);
    st.fill_sheet(&o, c, 0.0, glow);
    let disc = ellipse(c, [v.s * 0.045, v.s * 0.045], 32, 0.0);
    let mut g = gouache(8.0);
    g.col = [1.0, 0.95, 0.78, 1.0];
    st.piece(&disc, Edge::Brush, c, 0.0, g);
}

/// The wet rock behind the curtain: newspaper photographs of dark rock, torn and overlapped, with a
/// magazine's browner rock here and there, moss, and the ledges the swifts cling to.
fn wall(st: &mut Stand, v: &View, f: &Falls) {
    let w = v.w;
    let lip_at = |x: f32| f.lip_at(x / w) * w;
    let base_at = |x: f32| f.base_at(x / w) * w;
    let paper = [0.84, 0.81, 0.73];
    // the wall's own dark ground, brushed in first under the cuttings
    let mut under: Vec<[f32; 2]> = (0..=24)
        .map(|k| {
            let x = w * k as f32 / 24.0;
            [x, lip_at(x)]
        })
        .collect();
    under.extend((0..=24).rev().map(|k| {
        let x = w * k as f32 / 24.0;
        [x, base_at(x) + 0.02 * v.s]
    }));
    let mut g = gouache(4.0);
    g.col = [0.2, 0.15, 0.11, 1.0];
    st.piece(&under, Edge::Brush, [0.0, 0.0], 0.0, g);
    for i in 0..16 {
        let fi = i as f32;
        let row = (i % 2) as f32;
        let x0 = w * (0.03 + 0.065 * fi);
        let (lip, base) = (lip_at(x0), base_at(x0));
        let fall = base - lip;
        let half = [
            w * (0.09 + 0.03 * hash(fi, 3.0)),
            fall * (0.2 + 0.06 * hash(fi, 4.0)),
        ];
        let c = [
            w * (0.03 + 0.065 * fi + 0.03 * hash(fi, 1.0)),
            (lip + half[1] + fall * (0.02 + 0.5 * row + 0.08 * hash(fi, 2.0))).min(base),
        ];
        let o = sheet(c, half, (hash(fi, 5.0) - 0.5) * 0.1);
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
    let (lip, base) = (lip_at(w * 0.83), base_at(w * 0.83));
    let o = sheet(
        [w * 0.83, lip + (base - lip) * 0.92],
        [w * 0.09, v.s * 0.012],
        0.03,
    );
    st.piece(
        &o,
        Edge::Scissors,
        [w * 0.74, 0.0],
        std::f32::consts::FRAC_PI_2,
        news(Photo::Type, paper, 31.0, 0.0),
    );
    // the ledges, darker, and moss on them
    for r in 0..5 {
        let fr = r as f32;
        let row = |x: f32| {
            let l = lip_at(x);
            l + (base_at(x) - l) * (0.12 + 0.17 * fr) + v.s * 0.012
        };
        let mut x = -0.02 * w;
        while x < w {
            let len = w * (0.12 + 0.1 * hash(fr, x));
            let o = bar(
                [x, row(x)],
                [x + len, row(x + len)],
                v.s * 0.007,
                v.s * 0.005,
            );
            let rock = news(Photo::Rock, [0.5, 0.47, 0.42], 40.0 + fr, 1.0);
            st.piece(&o, Edge::Scissors, [x, row(x)], 0.0, rock);
            // the wet top of the ledge catching the low sun
            let near = crate::falls::near(x / w);
            let sheen = bar(
                [x + len * 0.05, row(x) - v.s * 0.006 * near],
                [x + len * 0.9, row(x + len) - v.s * 0.006 * near],
                v.s * 0.004 * near,
                v.s * 0.0025 * near,
            );
            st.fill(&sheen, Look::paint([0.98, 0.78, 0.42, 1.0]));
            if hash(x, fr + 9.0) < 0.5 {
                let (m0, m1) = (x + len * 0.2, x + len * 0.7);
                let m = bar(
                    [m0, row(m0) - v.s * 0.004],
                    [m1, row(m1) - v.s * 0.006],
                    v.s * 0.012,
                    v.s * 0.006,
                );
                let moss = mag(Photo::Moss, [1.0, 1.0, 0.9], 50.0 + x, 1.0);
                st.piece(&m, Edge::Torn, [x, row(x)], 0.0, moss);
            }
            x += len + w * 0.03;
        }
    }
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
        let x = c + iw * (0.3 * hash(n, fk) - 0.15);
        let m = bar(
            [x, y - v.s * 0.04],
            [x + iw * 0.08, y + v.s * 0.05],
            iw * 0.22,
            iw * 0.08,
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
        c - iw * 1.05,
        c + iw * 1.05,
        lip - v.s * (0.2 + 0.05 * hash(n, 1.0)),
        lip + v.s * 0.04,
        0.05 * v.s,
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

/// Where the river shows under the spray (pixels).
pub fn pool_top(v: &View, f: &Falls) -> f32 {
    (f.base * v.w + 0.02 * v.s).min(v.h * 0.9)
}

/// The throat under the falls, full of spray: a pale gouache mass the moving spray boils over.
fn chasm(st: &mut Stand, v: &View, f: &Falls, pool_top: f32) {
    let w = v.w;
    let mut o: Vec<[f32; 2]> = (0..=32)
        .map(|k| {
            let x = k as f32 / 32.0;
            let lump = 0.025 * v.s * (x * 37.0).sin().abs();
            [x * w, f.base_at(x) * w - 0.05 * v.s - lump]
        })
        .collect();
    o.push([w + 4.0, pool_top + 0.03 * v.s]);
    o.push([-4.0, pool_top + 0.03 * v.s]);
    let from = st.verts.len();
    st.piece(&o, Edge::Brush, [0.0, 0.0], 0.0, gouache(11.0));
    st.blend_down(
        from,
        f.base_at(0.5) * w,
        [0.94, 0.9, 0.82, 1.0],
        pool_top,
        [0.42, 0.4, 0.36, 1.0],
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
        [0.56, 0.5, 0.36, 1.0],
        h,
        [0.19, 0.17, 0.11, 1.0],
    );
}

/// The forested banks at either side, cut from a magazine's jungle, down to the river.
fn banks(st: &mut Stand, v: &View, f: &Falls) {
    let w = v.w;
    let base = f.base * w;
    for (k, side) in [0.0f32, 1.0].iter().enumerate() {
        let top = f.lip_at(*side) * w - v.s * 0.22;
        let mut o = Vec::with_capacity(40);
        let n = 24;
        for j in 0..=n {
            let t = j as f32 / n as f32;
            let y = top + (base + v.s * 0.08 - top) * t;
            let reach = w * crate::falls::BANK * (1.15 + 0.6 * hash(k as f32, j as f32))
                + v.s * 0.04 * (1.0 - t);
            o.push([reach, y]);
        }
        o.push([-6.0, base + v.s * 0.08]);
        // the bank's crowns along its top, from the screen's edge in
        let reach = w * crate::falls::BANK * 1.15 + v.s * 0.04;
        let crown = crowns(
            -6.0,
            reach,
            top - v.s * 0.03,
            top,
            0.035 * v.s,
            130.0 + k as f32,
        );
        o.extend(crown.iter().skip(2));
        if *side > 0.5 {
            for p in o.iter_mut() {
                p[0] = w - p[0];
            }
        }
        let tint = [0.8, 0.95, 0.85];
        st.piece(
            &o,
            Edge::Torn,
            [0.0, top],
            0.0,
            mag(Photo::Leaves, tint, 120.0 + k as f32, 0.9),
        );
    }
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
            let wid = (t * std::f32::consts::PI).sin().max(0.0).powf(0.8) * l * 0.2;
            o.push([t * l, -wid]);
        }
        for k in (0..12).rev() {
            let t = k as f32 / 11.0;
            let wid = (t * std::f32::consts::PI).sin().max(0.0).powf(0.8) * l * 0.2;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_overlay_lays_its_leaves_on_screen() {
        let v = View::new(590.0, 1278.0, 1.5);
        let mut st = Stand::new(1.5);
        overlay(&mut st, &v);
        assert!(!st.idx.is_empty());
        let low = st
            .verts
            .iter()
            .filter(|p| p.pos[1] > 1100.0 && p.pos[1] < 1278.0)
            .count();
        assert!(low > 10, "{low} of {}", st.verts.len());
    }
}
