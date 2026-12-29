//! A phone in the room: one ant, yours. Drawn on the same board in the same cut paper: the near leaf's
//! edge at the top in your chain's jaws, your chain hanging below it with you in it (ringed in chalk, your
//! number beside you), the far leaf at the foot where the back of the chain stands. Hold anywhere and pull
//! down: your ant leans back and stretches, the edge bends to you as the whole room's pull comes through,
//! and your phone plays your ant's part. Your eyes belong on the big screen; this is for your hand.

use crate::ant::{ant, Pose};
use crate::chalk;
use crate::dye::{Dye, LEAF, LEAF_OLD};
use crate::room::{stage_of, Mine, World};
use crate::sim::Stage;
use crate::stand::{Kind, Stand};

/// The finger on the pad.
#[derive(Clone, Copy, Debug, Default)]
pub struct Grip {
    pub id: u64,
    /// Where it came down (points, y).
    pub from: f64,
    /// How far down it has pulled (points).
    pub down: f64,
}

/// How hard a finger pulls: held, a little; dragged down a quarter of the screen, its hardest.
pub fn effort(g: Option<Grip>, height_pt: f64) -> f32 {
    match g {
        None => 0.0,
        Some(g) => (0.25 + 0.75 * (g.down / (0.25 * height_pt).max(1.0)).clamp(0.0, 1.0)) as f32,
    }
}

/// The pad's picture for one exposure.
#[allow(clippy::too_many_arguments)] // (one picture reads the finger, the world heard and the clock)
pub fn draw(
    st: &mut Stand,
    dye: &mut Dye,
    size: [f32; 2],
    ppp: f32,
    world: Option<&World>,
    mine: Option<&Mine>,
    e: f32,
    t: f32,
    frame: f32,
    work: &mut Vec<[f32; 2]>,
) {
    let [w, h] = size;
    st.board(size, 5.0);
    let n = mine.map_or(3, |m| m.c.len().max(2)) as f32;
    // the chain fills the board between the leaves: a short one drawn bigger
    let a = ((0.62 * h) / (n * 0.95 + 0.4)).min(w * 0.5).min(h * 0.2);
    let x = 0.68 * w;
    let tension = world.map_or(0.0, |w| w.t.min(1.5));
    let edge = 0.2 * h + a * (0.08 * e + 0.12 * tension * e.clamp(0.3, 1.0));
    let foot = leaves(st, dye, size, [x, edge], a, e, n);
    // the chain: as the screen says it is, or you alone with two of the colony while it is away
    let grips: Vec<bool> = match mine {
        Some(m) if !m.c.is_empty() => m.c.chars().map(|c| c == '1').collect(),
        _ => vec![true, e > 0.08, true],
    };
    let me = mine
        .map_or(1, |m| m.i as usize)
        .min(grips.len().saturating_sub(1));
    let stage = world.map_or(Stage::Pull, |w| stage_of(w.st));
    let rain = matches!(stage, Stage::Rain(_));
    let sp = 0.95 * a;
    for (k, &g) in grips.iter().enumerate() {
        let you = k == me;
        let g = if you { e > 0.08 } else { g } && !rain;
        let cy = edge + 0.45 * a + k as f32 * sp;
        let pull = if you {
            e
        } else if g {
            0.6
        } else {
            0.0
        };
        let cx = x + if g { 0.0 } else { 0.3 * a };
        let pose = Pose {
            pull,
            hang: if cy < foot - 0.5 * a { 1.0 } else { 0.0 },
            limp: if g { 0.0 } else { 1.0 },
            walk: 0.0,
            t,
            scale: 1.0,
            tone: if you { 0.98 } else { 0.8 },
            seed: 40 + k as u32,
        };
        let shake = if you {
            (crate::stand::hash(frame, 3.0) - 0.5) * 0.04 * a * e
        } else {
            0.0
        };
        ant(st, dye, [cx + shake, cy], [0.0, -1.0], a, pose);
        if you {
            ring(st, dye, work, [cx, cy], a, ppp, mine);
        }
    }
    if rain {
        chalk::rain(st, dye, size, frame, 0.8, ppp);
    }
}

/// The near leaf at the top, its edge in your chain's jaws (tented where they bite), and the far leaf at the
/// foot, just under the back of the chain; gives the far leaf's edge.
fn leaves(
    st: &mut Stand,
    dye: &mut Dye,
    size: [f32; 2],
    [x, edge]: [f32; 2],
    a: f32,
    e: f32,
    n: f32,
) -> f32 {
    let [w, h] = size;
    let mut top = Vec::with_capacity(40);
    top.push([-0.05 * w, -0.05 * h]);
    top.push([1.05 * w, -0.05 * h]);
    for k in 0..=24 {
        let xx = 1.05 * w - k as f32 / 24.0 * 1.1 * w;
        let d = (xx - x) / (0.6 * a);
        let tent = 0.12 * a * e * (-d * d).exp();
        top.push([xx, edge + 0.02 * h * ((xx / w) * 3.0).sin() + tent]);
    }
    st.piece(
        &top,
        [1.2 * w, edge + 0.3 * h],
        std::f32::consts::PI,
        [0.88, Kind::Leaf as u32 as f32, 1.4 * h, 2.0],
    );
    dye.wash(&top, LEAF_OLD, 0.85, 0.01 * w, 2.0);
    let foot = (edge + (n * 0.95 + 0.25) * a).min(0.86 * h);
    let mut low = Vec::with_capacity(40);
    for k in 0..=24 {
        let xx = -0.05 * w + k as f32 / 24.0 * 1.1 * w;
        low.push([xx, foot + 0.015 * h * ((xx / w) * 2.0 + 1.0).sin()]);
    }
    low.push([1.05 * w, 1.05 * h]);
    low.push([-0.05 * w, 1.05 * h]);
    st.piece(
        &low,
        [-0.2 * w, foot - 0.25 * h],
        0.0,
        [0.92, Kind::Leaf as u32 as f32, 1.4 * h, 1.0],
    );
    dye.wash(&low, LEAF, 0.85, 0.01 * w, 1.0);
    foot
}

/// Your ant's chalk ring, and the card tag with its inked number that the big screen shows beside it too.
fn ring(
    st: &mut Stand,
    dye: &mut Dye,
    work: &mut Vec<[f32; 2]>,
    [cx, cy]: [f32; 2],
    a: f32,
    ppp: f32,
    mine: Option<&Mine>,
) {
    let ring: Vec<[f32; 2]> = (0..=26)
        .map(|j| {
            let u = j as f32 / 26.0 * std::f32::consts::TAU + 0.5;
            [cx + 0.46 * a * u.cos(), cy + 0.62 * a * u.sin()]
        })
        .collect();
    st.chalk(&ring, 2.4 * ppp, 0.95, 8.0, Kind::Chalk, 0.95);
    if let Some(m) = mine {
        let digits = if m.a >= 10 { 2.0 } else { 1.0 };
        let th = 0.3 * a;
        let tc = [cx + 0.5 * a, cy - 0.1 * a];
        let tag =
            crate::stand::ellipse(tc, [0.15 * a + 0.1 * a * (digits - 1.0), 0.2 * a], 0.0, 16);
        st.piece(&tag, tc, 0.0, [0.97, Kind::Paper as u32 as f32, 0.0, 600.0]);
        dye.wash(&tag, [1.0, 1.0, 1.0], 1.0, 0.03 * a, 6.0);
        let w = th * 0.62 * digits * 1.05;
        chalk::number(
            st,
            work,
            u32::from(m.a),
            [tc[0] - 0.5 * w, tc[1] - 0.5 * th],
            th,
            0.95,
            21.0,
            Kind::Ink,
        );
    }
}

/// The pad's words: a heading and what to do now, plain.
pub fn words(world: Option<&World>, mine: Option<&Mine>, e: f32, away: bool) -> Vec<String> {
    let head = match mine {
        Some(m) if m.a > 0 => format!("You are ant {}.", m.a),
        _ => "You are an ant.".to_string(),
    };
    let held = e > 0.08;
    let line = if away {
        "The screen is away. Keep hold."
    } else {
        match (world, mine) {
            (Some(w), Some(m)) => {
                let run = m.c.chars().take_while(|c| *c == '1').count();
                match stage_of(w.st) {
                    Stage::Rain(_) => "Rain. Let go and wait.",
                    Stage::Done(_) => "The nest is done.",
                    Stage::Shift(_) => "Woven. On to the next leaf.",
                    Stage::Weave if held => "Hold it shut. They are spinning silk.",
                    Stage::Weave => "Hold anywhere. Keep it shut.",
                    _ if !held => "Hold anywhere and pull down.",
                    _ if run < m.q as usize => "Your chain is broken. Someone let go.",
                    _ if w.m < 0 => "It's coming. Keep pulling.",
                    _ if w.m > 0 => "Too few pulling. It springs back.",
                    _ => "Pull harder, all of you.",
                }
            }
            _ => "Hold anywhere and pull down.",
        }
    };
    vec![head, line.to_string()]
}
