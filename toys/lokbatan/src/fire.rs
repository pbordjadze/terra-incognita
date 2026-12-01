//! The eruption's flame and smoke, as cut-out work did fire: a set of flame pieces cut once, white
//! paper over a paler tongue, swapped one for the next each drawing so the fire seems to move, and
//! smoke as torn grey paper billows pushed up and away a step at a time. The column runs off the top
//! of the frame: at Lökbatan it has stood 300 to 500 m (2001; 350 m in 1977).

use crate::cut::{ellipse, hash, Ink, Look, Stand};
use crate::mud;
use crate::scene::Shot;
use std::f32::consts::PI;

/// The cut flames on the stand: the drawing picks one, in turn.
const CUTS: usize = 4;

pub fn flame(s: &Shot, st: &mut Stand) {
    let Some(e) = s.mud.eruption.as_ref() else {
        return;
    };
    let f = e.flame();
    let at = &s.at;
    smoke(s, st, f, e.age);
    if f <= 0.01 {
        return;
    }
    let foot = at.px(0.0, mud::CONE_H - 0.05, 0.0);
    let tall = f * (foot[1] + 0.08 * at.h);
    let cut = ((s.drawing / 2) as usize % CUTS) as f32;
    let half = at.ppm * 0.7 * (0.5 + 0.5 * f);
    // the smoke's dark mantle close round the fire, so the white reads against it
    for k in 0..9 {
        let kf = k as f32;
        let u = (kf + 0.5) / 9.0;
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        let c = [
            foot[0] + side * half * (1.5 + 1.2 * u) + (hash(kf, cut) - 0.5) * half * 0.3,
            foot[1] - tall * u * 0.92,
        ];
        let r = half * (0.55 + 0.6 * u) * (0.8 + 0.3 * hash(kf, cut + 1.0));
        st.piece(
            &billow(c, r, kf + 40.0),
            c,
            0.0,
            Look::inked(0.42 + 0.12 * u, Ink::Lines, 0.2, 530.0 + kf),
        );
    }
    halo(st, foot, tall, half, f);
    // three cut layers: the flame's dusky edge, its body, its white heart; each a few tongues
    let layers = [(1.0, 0.62, 3usize), (0.72, 0.9, 3), (0.38, 1.0, 2)];
    for (layer, &(wide, tone, tongues)) in layers.iter().enumerate() {
        for t in 0..tongues {
            let tf = t as f32;
            let off = (tf - (tongues as f32 - 1.0) * 0.5) * half * wide * 0.55;
            let reach = tall
                * (0.6 + 0.4 * hash(tf + layer as f32 * 3.0, cut))
                * (1.0 - 0.15 * layer as f32);
            let out = tongue(
                [foot[0] + off, foot[1]],
                reach,
                half * wide * 0.7,
                cut + tf * 2.0 + layer as f32 * 5.0,
            );
            let look = if layer == 0 {
                Look::inked(tone, Ink::Flame, 0.6, 500.0 + cut + tf)
            } else {
                Look::plain(tone, 510.0 + cut + tf)
            };
            st.piece(&out, foot, 0.0, look);
        }
    }
}

/// The flame's light on everything round it: sheets of white tracing paper, each a little smaller,
/// laid one over the next, the way a stand did a glow before there were filters for it.
fn halo(st: &mut Stand, foot: [f32; 2], tall: f32, half: f32, f: f32) {
    let c = [foot[0], foot[1] - tall * 0.42];
    for k in 0..9 {
        let u = 1.0 - k as f32 / 9.0;
        let r = [half * (1.1 + 1.5 * u), tall * (0.3 + 0.2 * u)];
        st.flat(
            &ellipse(c, r, 28, 0.08),
            c,
            0.0,
            Look::plain(1.0, 560.0 + k as f32),
            0.15 * f,
        );
    }
}

/// One cut flame: a column widening upward, its two edges in licks.
fn tongue(foot: [f32; 2], tall: f32, half: f32, cut: f32) -> Vec<[f32; 2]> {
    let n = 18;
    let mut left = Vec::with_capacity(2 * n + 2);
    let mut right = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let u = i as f32 / n as f32;
        let y = foot[1] - tall * u;
        let wide = half * (0.7 + 0.9 * u.sqrt()) * (1.0 - u.powi(3));
        let lick = |side: f32| {
            let ph = cut * 1.7 + side * 2.3;
            0.28 * half * ((u * 9.0 + ph).sin() + 0.5 * (u * 23.0 + ph * 2.0).sin())
        };
        left.push([foot[0] - wide + lick(-1.0), y]);
        right.push([foot[0] + wide + lick(1.0), y]);
    }
    left.extend(right.into_iter().rev());
    left
}

/// Billows of smoke: grey paper rounds pushed up from the crater and off to the east by the wind.
fn smoke(s: &Shot, st: &mut Stand, f: f32, age: f32) {
    let at = &s.at;
    if age < 0.5 {
        return;
    }
    let foot = at.px(0.0, mud::CONE_H, 0.0);
    let n = 14;
    let fade = (1.0 - (age - mud::ERUPT_LEN + 3.0).max(0.0) / 4.0).clamp(0.0, 1.0);
    for k in 0..n {
        let kf = k as f32;
        // each billow leaves the crater in turn, the first as the fire starts, and rises for a few seconds
        let born = (age - 0.5) * 0.55 - kf / n as f32;
        if born < 0.0 {
            continue;
        }
        let life = born % 1.0;
        let rise = life * (foot[1] + 0.1 * at.h);
        let drift = life * life * at.w * 0.45 * (0.6 + 0.5 * hash(kf, 1.0));
        let c = [
            foot[0] + drift + (hash(kf, 2.0) - 0.5) * at.ppm * 0.6,
            foot[1] - rise - at.ppm * 0.25,
        ];
        let r = at.ppm
            * (0.3 + 1.0 * life)
            * (0.7 + 0.5 * hash(kf, 3.0))
            * (0.4 + 0.6 * f.max(0.3))
            * fade;
        if r < 2.0 {
            continue;
        }
        let o = billow(c, r, kf);
        st.piece(
            &o,
            c,
            0.0,
            Look::inked(0.46 + 0.14 * life, Ink::Lines, 0.2, 520.0 + kf),
        );
    }
}

/// A billow of smoke torn from grey paper: a round with a lumpy, torn edge, the same tear for the same seed.
fn billow(c: [f32; 2], r: f32, seed: f32) -> Vec<[f32; 2]> {
    let n = 18;
    (0..n)
        .map(|i| {
            let a = PI * 2.0 * i as f32 / n as f32;
            let bump = 1.0 + 0.12 * (a * 3.0 + seed).sin() + 0.16 * (hash(seed, i as f32) - 0.5);
            [c[0] + r * bump * a.cos(), c[1] + 0.84 * r * bump * a.sin()]
        })
        .collect()
}
