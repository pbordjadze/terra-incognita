//! The brief marks on the upper glass: a take shows where it happens (a burst of the lamp's light at the
//! kite's feet, scraps of flame-coloured paint flicked out from it, more the nearer the flames), the chain
//! as notches painted under the kite, and a dropped stick's grass catching as a flare.

use crate::fire::KITE_UP;
use crate::scene::Brush;
use crate::view::View;
use crate::world::{Mark, World};

const LIGHT: [f32; 3] = [1.0, 0.86, 0.5];
const FLICK: [f32; 3] = [0.98, 0.6, 0.2];
const NOTCH: [f32; 3] = [0.95, 0.82, 0.5];

pub fn marks(b: &mut Brush, v: &View, w: &World) {
    for m in &w.marks {
        match *m {
            Mark::Take {
                x,
                z,
                how,
                chain,
                age,
            } => take(b, v, [x, z], how, chain, age),
            Mark::Flare { x, z, age } => flare(b, v, [x, z], age),
        }
    }
    chain(b, v, w);
}

fn take(b: &mut Brush, v: &View, at: [f64; 2], how: f64, chain: u32, age: f64) {
    let Some(q) = v.project(at[0], KITE_UP - 0.35, at[1]) else {
        return;
    };
    let s = v.scale(at[1]);
    let life = (1.0 - age / 0.7).clamp(0.0, 1.0) as f32;
    if life <= 0.0 {
        return;
    }
    // the kite's feet lit from below for a moment, and sparks knocked up from the grass under it, more
    // and higher the nearer the flames (how 0); they rise and drift back with the wind
    let hot = (1.0 - how) as f32;
    b.wipe(
        [q[0] - s * 0.12, q[1]],
        [q[0] + s * 0.12, q[1]],
        s * 0.06,
        LIGHT,
        (0.3 + 0.3 * hot) * life,
    );
    let n = 3 + (chain.min(5) as usize) + (hot * 3.0) as usize;
    for k in 0..n {
        let u = ((k * 37 + chain as usize * 11) % 17) as f64 / 16.0 - 0.5;
        let rise = s * (0.15 + 0.7 * age) * (0.6 + 0.8 * ((k * 5) % 7) as f64 / 6.0);
        let p0 = [q[0] + u * s * 0.5 + age * s * 0.2, q[1] + s * 0.15 - rise];
        b.dab(
            p0,
            [p0[0] + s * 0.02, p0[1] - s * 0.03],
            (0.01 * s).max(0.6),
            FLICK,
            0.85 * life,
        );
    }
}

fn flare(b: &mut Brush, v: &View, at: [f64; 2], age: f64) {
    let Some(q) = v.project(at[0], 0.0, at[1]) else {
        return;
    };
    let s = v.scale(at[1]);
    let life = (1.0 - age).clamp(0.0, 1.0) as f32;
    // the grass taking: three tongues of flame dragged up from where the stick fell, tallest at first
    let tall = s * (1.0 + 1.5 * (1.0 - age)) * 0.6;
    for k in [-1.0, 0.0, 1.0] {
        let f = [q[0] + k * s * 0.35, q[1]];
        let top = tall * (1.0 - 0.3 * k.abs());
        b.finger(
            &[
                f,
                [f[0] + k * s * 0.1, f[1] - top * 0.5],
                [f[0] + s * 0.1, f[1] - top],
            ],
            s * 0.16,
            s * 0.04,
            FLICK,
            [0.75, 0.18, 0.06],
            0.85 * life,
        );
    }
    b.wipe(
        [q[0] - s * 0.3, q[1]],
        [q[0] + s * 0.3, q[1]],
        s * 0.15,
        FLICK,
        0.25 * life,
    );
}

/// The chain, while it holds: a notch for each take in a row, painted in an arc under the kite.
fn chain(b: &mut Brush, v: &View, w: &World) {
    let heat = w.run.heat() as f32;
    if w.run.chain < 2 || heat <= 0.0 || !w.run.going() {
        return;
    }
    let Some(q) = v.project(w.run.x, KITE_UP, w.z) else {
        return;
    };
    let s = v.scale(w.z);
    let n = w.run.chain.min(12);
    for i in 0..n {
        let u = (i as f64 + 0.5) / 12.0 - 0.5;
        let p = [q[0] + u * s * 1.6, q[1] + s * (0.55 + 0.25 * u * u)];
        b.dab(
            p,
            [p[0] + s * 0.03, p[1] - s * 0.08],
            (0.02 * s).max(0.8),
            NOTCH,
            0.85 * heat.max(0.4),
        );
    }
}
