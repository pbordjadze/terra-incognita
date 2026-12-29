//! The printed front glass. An FL game's picture was two things: the tube's lit segments, and artwork
//! screen-printed in translucent inks on the glass in front of them, which never lights but shows under the
//! room's light (the playfield's walls, a horizon, the game's frame). Here the print holds what never
//! changes: the veld's horizon and an acacia, the mound's skin, its channels, the nest's hollow and the soil.

use crate::panel::{self, GROUND, NEST, NEST_R, SKIN};
use toy_kit::paint::Painter;

/// The inks, as they read on dark glass under a lamp (not lit: they only reflect).
const EARTH: [f32; 4] = [0.22, 0.095, 0.055, 1.0];
const SOIL: [f32; 4] = [0.17, 0.075, 0.045, 1.0];
const GRASS: [f32; 4] = [0.11, 0.15, 0.06, 1.0];
const FRAME: [f32; 4] = [0.22, 0.2, 0.17, 1.0];

/// Paints the print: `s` pixels a panel unit, `o` the panel's top left.
pub fn glass(p: &mut Painter, s: f32, o: [f32; 2]) {
    let at = |q: [f32; 2]| [o[0] + q[0] * s, o[1] + q[1] * s];
    let line = |p: &mut Painter, a: [f32; 2], b: [f32; 2], w: f32, c: [f32; 4]| {
        p.line(at(a), at(b), w * s, 0.6 * s.min(3.0), c);
    };
    // the frame round the window, and its inner rule
    let (w, h) = (panel::W, panel::H);
    for (a, b) in [
        ([1.5, 4.5], [w - 1.5, 4.5]),
        ([w - 1.5, 4.5], [w - 1.5, h - 2.0]),
        ([w - 1.5, h - 2.0], [1.5, h - 2.0]),
        ([1.5, h - 2.0], [1.5, 4.5]),
    ] {
        line(p, a, b, 0.5, FRAME);
    }
    // the horizon, with tufts of grass and an acacia on the left and a far one on the right
    line(p, [3.0, GROUND], [97.0, GROUND], 0.45, GRASS);
    for k in 0..18 {
        let x = 4.0 + k as f32 * 5.3 + (k % 3) as f32 * 0.9;
        if (21.0..79.0).contains(&x) {
            continue;
        }
        line(p, [x, GROUND], [x - 0.8, GROUND - 2.2], 0.22, GRASS);
        line(p, [x, GROUND], [x + 0.9, GROUND - 2.6], 0.22, GRASS);
    }
    acacia(p, &at, s, [11.0, GROUND], 0.9);
    acacia(p, &at, s, [88.5, GROUND], 0.6);
    // the mound's skin, drawn thick as soil, and the walls of its three channels
    for wv in SKIN.windows(2) {
        line(p, wv[0], wv[1], 0.9, EARTH);
    }
    for ch in 0..3 {
        let [lo, hi] = panel::channel(ch);
        for side in [-1.0f32, 1.0] {
            let d = [hi[0] - lo[0], hi[1] - lo[1]];
            let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
            let n = [-d[1] / len * 3.3 * side, d[0] / len * 3.3 * side];
            line(
                p,
                [lo[0] + n[0], lo[1] + n[1]],
                [hi[0] + n[0], hi[1] + n[1]],
                0.22,
                SOIL,
            );
        }
    }
    // the dome at the top where the channels meet the chimney
    line(p, [43.0, 54.0], [57.0, 54.0], 0.3, EARTH);
    // the three tunnels down from the channels' feet into the nest
    for (from, to) in [
        ([33.5, 113.0], [36.0, 143.0]),
        ([50.0, 121.0], [50.0, 140.0]),
        ([66.5, 113.0], [64.0, 143.0]),
    ] {
        for side in [-2.6f32, 2.6] {
            line(
                p,
                [from[0] + side, from[1]],
                [to[0] + side, to[1]],
                0.22,
                SOIL,
            );
        }
    }
    // the nest's hollow underground, the soil's strata below
    let n = 40;
    for k in 0..n {
        let a0 = k as f32 / n as f32 * std::f32::consts::TAU;
        let a1 = (k + 1) as f32 / n as f32 * std::f32::consts::TAU;
        let q = |a: f32| [NEST[0] + NEST_R[0] * a.cos(), NEST[1] + NEST_R[1] * a.sin()];
        line(p, q(a0), q(a1), 0.45, EARTH);
    }
    for row in 0..7 {
        let y = GROUND + 6.0 + row as f32 * 9.5;
        for k in 0..16 {
            let x = 5.0 + k as f32 * 6.0 + (row % 2) as f32 * 3.0;
            let inside = ((x - NEST[0]) / (NEST_R[0] + 4.0)).powi(2)
                + ((y - NEST[1]) / (NEST_R[1] + 4.0)).powi(2)
                < 1.0;
            if inside || y > h - 4.0 {
                continue;
            }
            line(p, [x, y], [x + 2.6, y + 0.2], 0.22, SOIL);
        }
    }
}

/// An umbrella thorn: a leaning trunk forking into a flat crown.
fn acacia(p: &mut Painter, at: &dyn Fn([f32; 2]) -> [f32; 2], s: f32, foot: [f32; 2], k: f32) {
    let c = GRASS;
    let top = [foot[0] + 1.2 * k, foot[1] - 13.0 * k];
    p.line(at(foot), at(top), 0.5 * s * k, 0.5 * s, c);
    for dx in [-5.0f32, 4.5] {
        let b = [top[0] + dx * k, top[1] - 2.5 * k];
        p.line(at(top), at(b), 0.35 * s * k, 0.5 * s, c);
    }
    p.line(
        at([top[0] - 9.0 * k, top[1] - 3.0 * k]),
        at([top[0] + 8.5 * k, top[1] - 3.3 * k]),
        1.3 * s * k,
        0.8 * s,
        c,
    );
}
