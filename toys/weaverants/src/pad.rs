//! A phone in the room: one ant, yours. Drawn on the same board in the same cut paper: the near leaf's
//! edge at the top in your chain's jaws, your chain hanging below it with you in it (inside a big ring
//! chalked in your own colour, your badge beside you, the same colour and number the big screen hangs on
//! your ant), the far leaf at the foot where the back of the chain stands. Until your first good pull (and
//! after a long while untouched), the artist's hand shows what to do: a finger pressing and dragging down, a chalk arrow beside it. Hold anywhere and
//! pull down: your ant leans back and stretches, the edge bends to you as the whole room's pull comes
//! through, and your phone plays your ant's part. Your eyes belong on the big screen; this is for your hand.

use crate::ant::{ant, Pose};
use crate::dye::{self, Dye, LEAF, LEAF_OLD};
use crate::room::{stage_of, Mine, World};
use crate::sim::Stage;
use crate::stand::{Kind, Stand};
use crate::{chalk, hand};

/// The finger on the pad.
#[derive(Clone, Copy, Debug, Default)]
pub struct Grip {
    pub id: u64,
    /// Where it came down (points, y).
    pub from: f64,
    /// How far down it has pulled (points).
    pub down: f64,
}

/// How hard a finger pulls: held, some; dragged down a quarter of the screen, its hardest.
pub fn effort(g: Option<Grip>, height_pt: f64) -> f32 {
    match g {
        None => 0.0,
        Some(g) => (0.4 + 0.6 * (g.down / (0.25 * height_pt).max(1.0)).clamp(0.0, 1.0)) as f32,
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
    hint: bool,
    t: f32,
    frame: f32,
    work: &mut Vec<[f32; 2]>,
) {
    let [w, h] = size;
    st.board(size, 5.0);
    // the chain: as the screen says it is, or you alone with two of the colony while it is away
    let grips: Vec<bool> = match mine {
        Some(m) if !m.c.is_empty() => m.c.chars().map(|c| c == '1').collect(),
        _ => vec![true, e > 0.08, true],
    };
    let me = mine
        .map_or(1, |m| m.i as usize)
        .min(grips.len().saturating_sub(1));
    // the camera on you: your ant big in the middle, the near leaf's edge above the chain's front, the far
    // leaf under its back
    let a = (0.36 * w).min(0.16 * h);
    let sp = 0.95 * a;
    let x = 0.5 * w;
    let you = 0.5 * h;
    let tension = world.map_or(0.0, |w| w.t.min(1.5));
    let pull = a * (0.1 * e + 0.15 * tension * e.clamp(0.3, 1.0));
    let edge = you - me as f32 * sp - 0.45 * a - pull;
    let foot = (you + (grips.len() - 1 - me) as f32 * sp + 0.5 * a).min(FOOT * h);
    leaves(st, dye, size, [x, edge, foot], a, e);
    mount(st, dye, [x, you], a, ppp);
    let stage = world.map_or(Stage::Pull, |w| stage_of(w.st));
    let rain = matches!(stage, Stage::Rain(_));
    let n = mine.map_or(1, |m| m.a);
    for (k, &g) in grips.iter().enumerate() {
        let is_you = k == me;
        let g = if is_you { e > 0.08 } else { g } && !rain;
        let cy = you + (k as f32 - me as f32) * sp - if is_you { pull * 0.5 } else { 0.0 };
        if cy < -a || cy > h + a {
            continue;
        }
        let pose = Pose {
            pull: if is_you {
                e
            } else if g {
                0.6
            } else {
                0.0
            },
            hang: if cy < foot - 0.5 * a { 1.0 } else { 0.0 },
            limp: if g { 0.0 } else { 1.0 },
            walk: 0.0,
            t,
            scale: 1.0 + 0.12 * f32::from(u8::from(is_you)),
            tone: if is_you { 0.98 } else { 0.8 },
            seed: 40 + k as u32,
            frame,
            ink: 1.0,
            mark: is_you.then(|| dye::player(n)),
        };
        let cx = x + if g || is_you { 0.0 } else { 0.3 * a };
        let shake = if is_you {
            (crate::stand::hash(frame, 3.0) - 0.5) * 0.05 * a * e
        } else {
            0.0
        };
        ant(st, dye, [cx + shake, cy], [0.0, -1.0], a, pose);
    }
    ring(st, dye, work, [x, you], a, ppp, mine);
    if hint && !rain {
        // the finger comes down at the disc's edge, so your ant stays in sight under it
        show(st, dye, [x, you], a, h, t, ppp, [0.62, 1.0]);
    }
    if rain {
        chalk::rain(st, dye, size, frame, 0.8, ppp);
    }
}

/// Your place in the chain mounted on a white card disc, rimmed in ink, clear of the leaves and the gap.
fn mount(st: &mut Stand, dye: &mut Dye, [x, you]: [f32; 2], a: f32, ppp: f32) {
    let disc = crate::stand::ellipse([x, you], [1.0 * a, 1.08 * a], 0.0, 40);
    st.piece(
        &disc,
        [x, you],
        0.0,
        [0.97, Kind::Paper as u32 as f32, 0.0, 31.0],
    );
    dye.wash(&disc, [1.0, 1.0, 1.0], 1.0, 0.01 * a, 31.0);
    let mut rim = disc.clone();
    rim.push(disc[0]);
    st.chalk(&rim, 4.0 * ppp, 1.0, 32.0, Kind::Ink, 1.0);
}

/// The far leaf's top never lower than this share of the phone (the words sit on it).
pub const FOOT: f32 = 0.86;

/// The gesture, shown by the artist's hand while nobody holds: a finger comes down on your ant, drags
/// down, lifts, again; a chalk arrow beside it.
/// `beside`: how far beside the ant the finger comes down (ant lengths, signed) and which side the arrow is.
#[allow(clippy::too_many_arguments)] // (the ant, the screen, the clock and where beside it)
pub fn show(
    st: &mut Stand,
    dye: &mut Dye,
    [cx, cy]: [f32; 2],
    a: f32,
    h: f32,
    t: f32,
    ppp: f32,
    [dx, side]: [f32; 2],
) {
    let cycle = 1.8;
    let u = (t / cycle).fract();
    let drag = 0.2 * h;
    let down = ((u - 0.2) / 0.55).clamp(0.0, 1.0);
    let lift = if u < 0.15 {
        1.0 - u / 0.15
    } else if u > 0.85 {
        (u - 0.85) / 0.15
    } else {
        0.0
    };
    let tip = [
        cx + dx * a,
        cy + down * down * (3.0 - 2.0 * down) * drag - 0.3 * a * lift,
    ];
    let x = cx + dx * a + side * 0.8 * a;
    let arrow = [[x, cy - 0.3 * a], [x, cy + drag + 0.1 * a]];
    let head = [
        [x - 0.22 * a, cy + drag - 0.12 * a],
        [x, cy + drag + 0.14 * a],
        [x + 0.22 * a, cy + drag - 0.12 * a],
    ];
    let w = 10.0 * ppp;
    let upto = (u / 0.6).min(1.0);
    st.chalk(&arrow, w, 0.95, 500.0, Kind::Chalk, upto);
    if upto >= 1.0 {
        st.chalk(&head, w, 0.95, 501.0, Kind::Chalk, 1.0);
    }
    hand::hand(st, dye, tip, 1.1 * a, 0.25 * side, false, 9.0);
}

/// The near leaf above, its edge in your chain's jaws (tented where they bite), and the far leaf below,
/// under the back of the chain.
fn leaves(
    st: &mut Stand,
    dye: &mut Dye,
    size: [f32; 2],
    [x, edge, foot]: [f32; 3],
    a: f32,
    e: f32,
) {
    let [w, h] = size;
    if edge > -0.05 * h {
        let mut top = Vec::with_capacity(40);
        top.push([-0.05 * w, -0.05 * h]);
        top.push([1.05 * w, -0.05 * h]);
        for k in 0..=24 {
            let xx = 1.05 * w - k as f32 / 24.0 * 1.1 * w;
            let d = (xx - x) / (0.6 * a);
            let tent = 0.14 * a * e * (-d * d).exp();
            top.push([xx, edge + 0.02 * h * ((xx / w) * 3.0).sin() + tent]);
        }
        st.piece(
            &top,
            [1.2 * w, edge + 0.3 * h],
            std::f32::consts::PI,
            [0.88, Kind::Leaf as u32 as f32, 1.4 * h, 2.0],
        );
        dye.wash(&top, LEAF_OLD, 0.85, 0.01 * w, 2.0);
    }
    if foot < 1.05 * h {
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
    }
}

/// Your ant's ring, chalked big in your colour, and the badge the big screen hangs on your ant too.
fn ring(
    st: &mut Stand,
    dye: &mut Dye,
    work: &mut Vec<[f32; 2]>,
    [cx, cy]: [f32; 2],
    a: f32,
    ppp: f32,
    mine: Option<&Mine>,
) {
    let ring: Vec<[f32; 2]> = (0..=48)
        .map(|j| {
            let u = j as f32 / 48.0 * std::f32::consts::TAU + 0.5;
            [cx + 0.86 * a * u.cos(), cy + 0.94 * a * u.sin()]
        })
        .collect();
    let n = mine.map_or(1, |m| m.a);
    let w = 12.0 * ppp;
    st.chalk(&ring, w, 1.0, 8.0, Kind::Chalk, 0.97);
    // the chalk takes the colourist's dye: your ring is your colour
    for p in ring.windows(2) {
        dye.wash(
            &crate::stand::bar(p[0], p[1], 1.3 * w, 1.3 * w),
            dye::player(n),
            1.0,
            0.2 * w,
            9.0,
        );
    }
    if mine.is_some() {
        let tc = [cx - 0.98 * a, cy - 1.0 * a];
        crate::marks::badge(st, dye, work, tc, 0.3 * a, n, 0.95);
    }
}

/// The pad's words: two at most, big, only when they help (the picture does the rest). `left`: the room
/// has gone and this phone waits for its reader's touch.
pub fn words(world: Option<&World>, e: f32, hint: bool, away: bool, left: bool) -> Vec<String> {
    if left {
        return vec![
            "The room is gone.".to_string(),
            "Touch to pull alone.".to_string(),
        ];
    }
    let stage = world.map_or(Stage::Pull, |w| stage_of(w.st));
    let line = if away {
        "Keep hold."
    } else {
        match stage {
            Stage::Rain(_) => "Rain. Wait.",
            Stage::Done(_) => "Nest done.",
            _ if e <= 0.0 && hint => "Pull down.",
            _ => "",
        }
    };
    if line.is_empty() {
        Vec::new()
    } else {
        vec![line.to_string()]
    }
}
