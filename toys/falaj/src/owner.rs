//! Each garden's owner, standing at his gate by his stones as al-Jazari's figures stand at his machines:
//! drawn flat, a robe in one colour with a gold band on the upper arm (the tiraz of a court robe), a white
//! turban, each arm on a pin at the shoulder, set to one of a few poses as an automaton's arm is. He
//! clutches his turban and shakes his head when his garden thirsts with time still his (its shut gate lit
//! beside him), spreads his hands low when his stones are spent, bows his head over a garden gone dry, and
//! raises both arms and hops when the go is won. And the cause of a loss, shown as it comes: the gate that stayed shut, or the
//! stones that ran out, marked in gold.

use crate::brush::{ink, mix, oval, Brush};
use crate::garden::{branch, gate, stone_c};
use crate::page::SPINE_X;
use crate::sim::{Phase, Water, DRY};

/// The figure's size against the units it is drawn in.
const SCALE: f64 = 1.45;

const ROBES: [[f32; 3]; 6] = [
    ink::LAPIS,
    ink::VERMILION,
    ink::VERDIGRIS,
    ink::OCHRE,
    ink::LILAC,
    ink::PINK,
];

/// Where an arm's hand goes from its shoulder: (out from the body, up), in folio units.
#[derive(Clone, Copy)]
enum Arm {
    Down,
    Up,
    /// out low, the hand open
    Open,
    /// to the face
    Face,
    /// clutching the turban: alarm
    Head,
}

impl Arm {
    fn hand(self) -> [f64; 2] {
        match self {
            Arm::Down => [2.5, -7.5],
            Arm::Up => [3.5, 9.5],
            Arm::Open => [6.5, -4.5],
            Arm::Face => [-0.5, 5.5],
            Arm::Head => [-1.8, 8.8],
        }
    }
}

/// The colour garden `i`'s owner wears (his stones lie on a cloth of it).
pub fn robe(i: usize) -> [f32; 3] {
    ROBES[i % ROBES.len()]
}

/// Whether garden `i` is thirsting now (its palms about to brown, or browning).
pub fn thirsty(w: &Water, i: usize) -> bool {
    let g = &w.gardens[i];
    w.phase == Phase::Running && g.palms > 0.0 && g.wet < DRY + 0.05 && g.flow <= 0.0
}

pub fn draw(b: &mut Brush, w: &Water, i: usize, drawing: i64) {
    let n = w.gardens.len();
    let g = &w.gardens[i];
    let (a, _) = branch(n, g);
    // below his branch, in the strip between the spine and his wall, by his gate
    let s = g.side;
    let step = drawing.rem_euclid(4) < 2;
    let hop = if matches!(w.phase, Phase::Won(_)) && step {
        -3.0
    } else {
        0.0
    };
    let foot = [SPINE_X + g.side * 18.0, a[1] + 40.0 + hop];
    let lost_here = matches!(w.phase, Phase::Lost(j, _) if j == i);
    let spent = w.on[2] && g.done(w.gold);
    // (toward the gate, away from it)
    let won = matches!(w.phase, Phase::Won(_));
    // joy is both arms up and a hop; worry is never an arm raised high, but a hand to the head
    let (near, far, bow) = if lost_here {
        (Arm::Down, Arm::Face, 1.0)
    } else if won {
        (Arm::Up, Arm::Up, 0.0)
    } else if thirsty(w, i) && spent {
        (Arm::Open, Arm::Open, 0.0)
    } else if thirsty(w, i) {
        (Arm::Head, Arm::Head, 0.0)
    } else if g.open {
        (Arm::Up, Arm::Down, 0.0)
    } else {
        (Arm::Down, Arm::Down, 0.0)
    };
    let robe = ROBES[i % ROBES.len()];
    // the figure in its own units, scaled up from a point at its feet
    let k = SCALE;
    let p = |dx: f64, dy: f64| [foot[0] + dx * k, foot[1] + dy * k];
    let body = [p(-4.6, 0.0), p(4.6, 0.0), p(3.0, -15.0), p(-3.0, -15.0)];
    b.fill(&body, robe, 1.0);
    b.outline(&body, 0.8);
    // the robe's folds, drawn in with the pen as the painter drew them, and its hem
    b.pen(&[p(-1.0, -13.0), p(-1.8, -1.0)], 0.45, ink::INK, 0.6);
    b.pen(&[p(1.2, -12.0), p(1.6, -1.0)], 0.45, ink::INK, 0.6);
    b.pen(&[p(-4.4, -1.4), p(4.4, -1.4)], 0.9, ink::GOLD, 0.9);
    // a thirsting garden's owner shakes his head, a step each way
    let shake = if thirsty(w, i) && !spent && !lost_here {
        if step {
            0.9
        } else {
            -0.9
        }
    } else {
        0.0
    };
    let head = p(s * bow * 1.6 + shake, -18.5 + bow * 2.5);
    b.oval(
        head,
        [3.0 * k, 3.4 * k],
        mix(ink::PINK, ink::WHITE, 0.4),
        0.6,
    );
    let turban = oval(
        [head[0], head[1] - 2.8 * k],
        [3.8 * k, 2.3 * k],
        0.0,
        std::f64::consts::TAU,
        10,
    );
    b.fill(&turban, ink::WHITE, 1.0);
    b.outline(&turban, 0.6);
    for (side, arm) in [(s, near), (-s, far)] {
        let h = arm.hand();
        let sh = p(side * 3.0, -13.0);
        let hand = p(side * (3.0 + h[0]), -13.0 - h[1]);
        let elbow = [
            sh[0] + (hand[0] - sh[0]) * 0.4,
            sh[1] + (hand[1] - sh[1]) * 0.4,
        ];
        b.pen(&[sh, hand], 2.0 * k, robe, 1.0);
        b.pen(&[sh, elbow], 2.0 * k, ink::GOLD, 1.0);
        b.pen(&[sh, hand], 0.45, ink::INK, 0.9);
        b.dab(hand, 1.1 * k, mix(ink::PINK, ink::WHITE, 0.4), 1.0);
    }
    cause(b, w, i);
}

/// What is drying a garden, marked as it happens: a gold light round its shut gate while time is still
/// its owner's, or round its spent stones when there is none left. Steady once the garden is lost.
fn cause(b: &mut Brush, w: &Water, i: usize) {
    let lost_here = matches!(w.phase, Phase::Lost(j, _) if j == i);
    if !lost_here && !thirsty(w, i) {
        return;
    }
    let n = w.gardens.len();
    let g = &w.gardens[i];
    let k = if lost_here {
        match w.phase {
            Phase::Lost(_, at) => (w.t - at).min(1.0),
            _ => 1.0,
        }
    } else {
        0.45 + 0.35 * (w.t * 5.0).sin().max(0.0)
    };
    let spent = w.on[2] && g.done(w.gold);
    if !spent {
        let c = gate(n, g);
        b.glint([c[0], c[1] - 6.0], 22.0, 0.75 * k as f32);
        b.ring([c[0], c[1] - 6.0], 15.0, 1.1, ink::GOLD, k as f32);
        // and the time still his, unspent: each stone left catches the light
        for s in g.spent.ceil() as usize..g.share.round() as usize {
            b.glint(stone_c(n, g, s), 10.0, 0.45 * k as f32);
        }
    } else {
        let all = g.share.round() as usize + g.rented.ceil() as usize;
        for s in 0..all {
            let c = stone_c(n, g, s);
            b.ring(c, 8.6, 1.0, ink::GOLD, k as f32);
        }
    }
}
