//! The stage's scenery, painted and cut once and left on the stand (`Stand::still`), and what moves
//! over it slowly: the sky torn in bands of crayoned paper, the sun and moon, the clouds, the cathedral,
//! the lawn and the ground cut open beneath it, the ledge and its footlights, and the curtain.

use crate::cut::{ellipse, hash, Ink, Look, Stand};
use crate::stage::{mix3, Layout};

pub fn sky(st: &mut Stand, at: Layout, night: f32) {
    let day = [
        [0.1, 0.2, 0.62],
        [0.16, 0.42, 0.78],
        [0.3, 0.62, 0.82],
        [0.62, 0.82, 0.84],
    ];
    let dark = [
        [0.03, 0.03, 0.14],
        [0.05, 0.06, 0.22],
        [0.08, 0.1, 0.3],
        [0.14, 0.14, 0.34],
    ];
    let bands = 4;
    for k in 0..bands {
        let y0 = at.lawn * k as f32 / bands as f32 - if k == 0 { 20.0 } else { 6.0 * at.ppp };
        let y1 = at.lawn * (k + 1) as f32 / bands as f32 + 4.0 * at.ppp;
        let mut q = vec![[-10.0, y1], [at.w + 10.0, y1]];
        // a torn top edge: each band torn from the sheet by hand
        let n = 12;
        for i in (0..=n).rev() {
            let x = at.w * i as f32 / n as f32;
            q.push([x, y0 + (hash(k as f32, i as f32) - 0.5) * 6.0 * at.ppp]);
        }
        let rgb = mix3(day[k], dark[k], night);
        st.torn(
            &q,
            [0.0, y0],
            0.0,
            Look::inked(rgb, Ink::None, 0.0, 0.0, 10.0 + k as f32),
            [0.0, -1.8 * at.ppp],
        );
        blotches(st, at, k, [y0, y1], rgb);
    }
}

/// A band's blotches: scraps of the next sheet's paint, a shade lighter or darker, torn by hand into
/// rough rounds and laid on it, as Luzzati patched his skies.
fn blotches(st: &mut Stand, at: Layout, k: usize, ys: [f32; 2], rgb: [f32; 3]) {
    let kf = k as f32;
    for j in 0..4 {
        let jf = j as f32;
        let c = [
            at.w * (0.08 + 0.26 * jf + 0.14 * hash(kf, 20.0 + jf)),
            ys[0] + (ys[1] - ys[0]) * (0.3 + 0.45 * hash(kf, 30.0 + jf)),
        ];
        let rx = at.w * (0.05 + 0.06 * hash(kf, 40.0 + jf));
        let ry = (ys[1] - ys[0]) * (0.12 + 0.12 * hash(kf, 50.0 + jf));
        let m = 14;
        let q: Vec<[f32; 2]> = (0..m)
            .map(|i| {
                let a = std::f32::consts::TAU * i as f32 / m as f32;
                let r = 0.75 + 0.45 * hash(kf * 7.0 + jf, i as f32);
                [c[0] + rx * r * a.cos(), c[1] + ry * r * a.sin()]
            })
            .collect();
        let light = (j + k).is_multiple_of(2);
        let paint = if light {
            mix3(rgb, [1.0, 0.97, 0.88], 0.14)
        } else {
            mix3(rgb, [0.05, 0.05, 0.2], 0.12)
        };
        st.torn(
            &q,
            c,
            0.0,
            Look::inked(paint, Ink::None, 0.0, 0.0, 200.0 + kf * 4.0 + jf),
            [0.0, -1.2 * at.ppp],
        );
    }
}

pub fn sun(st: &mut Stand, at: Layout, c: [f32; 2], t: f32) {
    let r = 20.0 * at.ppp;
    let n = 14;
    let spin = t * 0.05;
    let rays: Vec<[f32; 2]> = (0..2 * n)
        .map(|i| {
            let a = spin + std::f32::consts::TAU * i as f32 / (2 * n) as f32;
            let rr = if i % 2 == 0 { r * 1.55 } else { r * 1.05 };
            [c[0] + rr * a.cos(), c[1] + rr * a.sin()]
        })
        .collect();
    st.piece(&rays, c, 0.0, Look::plain([0.98, 0.62, 0.12], 30.0));
    st.piece(
        &ellipse(c, [r, r], 28, 0.0),
        c,
        0.0,
        Look::inked([0.99, 0.84, 0.2], Ink::Rings, 6.0, 0.0, 31.0),
    );
}

pub fn crescent(c: [f32; 2], r: f32) -> Vec<[f32; 2]> {
    let mut q = Vec::with_capacity(40);
    for i in 0..=20 {
        let a = -1.9 + 3.8 * i as f32 / 20.0;
        q.push([c[0] + r * a.cos(), c[1] + r * a.sin()]);
    }
    for i in (0..=20).rev() {
        let a = -1.9 + 3.8 * i as f32 / 20.0;
        q.push([
            c[0] + 0.35 * r + 0.75 * r * a.cos(),
            c[1] + 0.9 * r * a.sin(),
        ]);
    }
    q
}

pub fn star(c: [f32; 2], r: f32) -> Vec<[f32; 2]> {
    (0..8)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / 8.0;
            let rr = if i % 2 == 0 { r * 2.0 } else { r * 0.6 };
            [c[0] + rr * a.cos(), c[1] + rr * a.sin()]
        })
        .collect()
}

pub fn cloud(st: &mut Stand, at: Layout, c: [f32; 2], size: f32, seed: f32) {
    let (rx, ry) = (48.0 * size * at.ppp, 16.0 * size * at.ppp);
    let n = 40;
    let q: Vec<[f32; 2]> = (0..n)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / n as f32;
            // scallops along the top, a flatter foot
            let bump = if a.sin() < 0.0 {
                1.0 + 0.22 * (a * 7.0).cos().abs()
            } else {
                0.7
            };
            [c[0] + rx * a.cos(), c[1] + ry * bump * a.sin()]
        })
        .collect();
    st.torn(
        &q,
        c,
        0.0,
        Look::inked([0.95, 0.93, 0.88], Ink::Print, 0.0, 0.0, seed),
        [0.0, -1.5 * at.ppp],
    );
}

/// The cathedral beside the tower, to the left: its striped marble front, arcades and a dome behind.
pub fn cathedral(st: &mut Stand, at: Layout) {
    let s = at.s * 0.85;
    let x0 = at.wing + 2.0 * at.ppp;
    let x1 = at.foot[0] - 13.0 * at.s;
    if x1 - x0 < 10.0 {
        return;
    }
    let y = at.lawn + 2.0 * at.ppp;
    let dome_c = [x0 + (x1 - x0) * 0.6, y - 30.0 * s];
    let dome = ellipse(dome_c, [9.0 * s, 9.5 * s], 24, std::f32::consts::PI);
    let dome: Vec<[f32; 2]> = dome
        .into_iter()
        .filter(|q| q[1] <= dome_c[1] + 0.5)
        .collect();
    st.piece(
        &dome,
        dome_c,
        0.0,
        Look::inked([0.86, 0.6, 0.42], Ink::Bands, 5.0, 0.0, 20.0),
    );
    let drum = [
        [dome_c[0] - 8.0 * s, dome_c[1]],
        [dome_c[0] + 8.0 * s, dome_c[1]],
        [dome_c[0] + 8.0 * s, y - 20.0 * s],
        [dome_c[0] - 8.0 * s, y - 20.0 * s],
    ];
    st.piece(
        &drum,
        drum[0],
        0.0,
        Look::inked(
            [0.92, 0.88, 0.76],
            Ink::Arcade,
            6.0,
            10.0 * s / at.ppp,
            21.0,
        ),
    );
    let front = [[x0, y], [x0, y - 22.0 * s], [x1, y - 22.0 * s], [x1, y]];
    st.piece(
        &front,
        front[1],
        0.0,
        Look::inked([0.94, 0.9, 0.8], Ink::Bands, 4.0, 0.0, 22.0),
    );
    let arc = [
        [x0, y - 22.0 * s],
        [x0, y - 31.0 * s],
        [x1, y - 31.0 * s],
        [x1, y - 22.0 * s],
    ];
    st.piece(
        &arc,
        arc[1],
        0.0,
        Look::inked(
            [0.95, 0.88, 0.78],
            Ink::Arcade,
            (x1 - x0) / at.ppp / 4.0,
            9.0 * s / at.ppp,
            23.0,
        ),
    );
    let roof = [
        [x0, y - 31.0 * s],
        [(x0 + x1) * 0.5, y - 37.0 * s],
        [x1, y - 31.0 * s],
    ];
    st.piece(
        &roof,
        roof[0],
        0.0,
        Look::inked([0.8, 0.32, 0.22], Ink::Dots, 4.0, 0.0, 24.0),
    );
}

/// The ground's beds, metres down from the lawn, each torn from its own painted sheet: about ten metres
/// of estuarine silts (sandy, then clayey), the soft blue-grey Pancone clay, a thin sand, the lower clay.
pub const BEDS: [(f32, [f32; 3], Ink); 5] = [
    (0.0, [0.9, 0.64, 0.32], Ink::Sand),
    (5.0, [0.78, 0.52, 0.28], Ink::Sand),
    (10.0, [0.3, 0.34, 0.6], Ink::Clay),
    (21.0, [0.86, 0.72, 0.46], Ink::Sand),
    (24.0, [0.2, 0.24, 0.5], Ink::Clay),
];
/// The softer, clayey silt to the south, under the low side.
pub const SOFT: [f32; 3] = [0.66, 0.42, 0.3];

/// The lawn, and the ground cut open beneath it, its beds laid shallowest first, each deeper one torn
/// along its top and laid over the one above (its white core showing along the tear); the sand thinner and the ground softer to the south.
pub fn ground(st: &mut Stand, at: Layout, soft_south: bool) {
    let torn = |y: f32, k: f32| -> Vec<[f32; 2]> {
        (0..=14)
            .map(|i| {
                [
                    at.w * i as f32 / 14.0,
                    y + (hash(k, i as f32) - 0.5) * 4.0 * at.ppp,
                ]
            })
            .collect()
    };
    let foot = at.deep + 6.0 * at.ppp;
    for (k, &(d, rgb, ink)) in BEDS.iter().enumerate() {
        let y = at.lawn + d * at.s;
        let mut q = torn(y, 2.0 + k as f32);
        q.extend([[at.w + 10.0, foot], [-10.0, foot]]);
        if k == 0 {
            st.piece(&q, [0.0, y], 0.0, Look::inked(rgb, ink, 0.0, 0.0, 40.0));
        } else {
            st.torn(
                &q,
                [0.0, y],
                0.0,
                Look::inked(rgb, ink, 0.0, 0.0, 40.0 + k as f32),
                [0.0, -1.4 * at.ppp],
            );
        }
        if k == 1 && soft_south {
            // to the south the sand gives out: a wedge of softer, clayey silt under the low side
            let x = at.foot[0] - 2.0 * at.s;
            let wedge = [
                [x, at.lawn + 2.0 * at.s],
                [at.w + 10.0, at.lawn + 1.5 * at.s],
                [at.w + 10.0, at.lawn + 10.5 * at.s],
                [x - 6.0 * at.s, at.lawn + 10.5 * at.s],
            ];
            st.torn(
                &wedge,
                wedge[0],
                0.0,
                Look::inked(SOFT, Ink::Clay, 0.0, 0.0, 47.0),
                [-1.2 * at.ppp, -at.ppp],
            );
        }
    }
    let mut lawn = torn(at.lawn - 3.0 * at.ppp, 1.0);
    lawn.extend([
        [at.w + 10.0, at.lawn + 2.2 * at.s],
        [-10.0, at.lawn + 2.2 * at.s],
    ]);
    st.torn(
        &lawn,
        [0.0, at.lawn],
        0.0,
        Look::inked([0.3, 0.62, 0.28], Ink::Grass, 0.0, 0.0, 43.0),
        [0.0, 1.4 * at.ppp],
    );
}

/// The stage's ledge, its footlights along the front: brass hoods, each throwing its warm light up.
pub fn ledge(st: &mut Stand, at: Layout) {
    let q = [
        [-10.0, at.ledge],
        [at.w + 10.0, at.ledge],
        [at.w + 10.0, at.h + 10.0],
        [-10.0, at.h + 10.0],
    ];
    st.piece(
        &q,
        q[0],
        0.0,
        Look::inked([0.36, 0.16, 0.12], Ink::Grain, 0.0, 0.0, 45.0),
    );
    let n = 7;
    for i in 0..n {
        let x = at.w * (i as f32 + 0.5) / n as f32;
        let y = at.ledge + 1.0 * at.ppp;
        let glow = ellipse(
            [x, y - 2.0 * at.ppp],
            [26.0 * at.ppp, 9.0 * at.ppp],
            16,
            0.0,
        );
        st.flat(
            &glow,
            [x, y],
            0.0,
            Look::plain([1.0, 0.85, 0.45], 46.0 + i as f32),
            0.16,
        );
        let hood = [
            [x - 9.0 * at.ppp, y + 5.0 * at.ppp],
            [x - 6.0 * at.ppp, y - 2.0 * at.ppp],
            [x + 6.0 * at.ppp, y - 2.0 * at.ppp],
            [x + 9.0 * at.ppp, y + 5.0 * at.ppp],
        ];
        st.piece(
            &hood,
            hood[0],
            0.0,
            Look::inked([0.78, 0.6, 0.25], Ink::Bands, 2.5, 0.0, 47.0 + i as f32),
        );
    }
}

/// The proscenium's red curtain: the valance across the top and the drapes at the sides, which close
/// over the stage between rounds (`closed` 0 open, 1 shut).
pub fn curtain(st: &mut Stand, at: Layout, closed: f32, t: f32) {
    let red = [0.72, 0.1, 0.12];
    let half = at.w * 0.5;
    for side in [-1.0f32, 1.0] {
        let reach = at.wing + (half - at.wing + 4.0 * at.ppp) * closed;
        let edge = if side < 0.0 { reach } else { at.w - reach };
        let outer = if side < 0.0 { -10.0 } else { at.w + 10.0 };
        // gathered toward the edge: the hem swings in as it moves
        let sway = (t * 3.0).sin() * 4.0 * at.ppp * closed * (1.0 - closed) * 4.0;
        let q = [
            [outer, -10.0],
            [edge, -10.0],
            [edge + sway, at.h * 0.5],
            [edge + side * 6.0 * at.ppp, at.h + 10.0],
            [outer, at.h + 10.0],
        ];
        st.piece(
            &q,
            [outer.min(edge), 0.0],
            0.0,
            Look::inked(red, Ink::Folds, 12.0, 1.0e5, 200.0 + side),
        );
    }
    let n = 9;
    let mut v = vec![[-10.0, -10.0], [at.w + 10.0, -10.0]];
    for i in (0..=n * 4).rev() {
        let u = i as f32 / (n * 4) as f32;
        let dip = (std::f32::consts::PI * (u * n as f32).fract()).sin();
        v.push([at.w * u, at.top - 10.0 * at.ppp + dip * 10.0 * at.ppp]);
    }
    let hem = (at.top + 2.0 * at.ppp) / at.ppp;
    st.piece(
        &v,
        [0.0, 0.0],
        0.0,
        Look::inked([0.66, 0.08, 0.12], Ink::Folds, 18.0, hem, 210.0),
    );
}
