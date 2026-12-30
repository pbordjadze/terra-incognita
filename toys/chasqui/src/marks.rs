//! Who is who, written as Guaman Poma wrote on his drawings: he lettered names and words inside the
//! frame beside his figures and a line under it, so each runner who is someone's has his name over his
//! head ("YOU", "FRIEND", the same runner on every phone), and the line under the frame says what is
//! happening to you. And the next hut is in sight, as Garcilaso says the huts were set ("de manera que se
//! viesen las unas a las otras"): while it is beyond the frame it is drawn small on its rise ahead, with
//! whoever waits at its door, and comes down to the road as the giver nears.

use crate::ink::{Cut, Ink, Pen, INK, PAPER};
use crate::letters;
use crate::page::Scene;
use crate::relay::Phase;
use crate::road::LEN;
use crate::scenery::Frame;

/// How long a friend's coming or going is told under the frame (s).
const TOLD_S: f32 = 4.5;
/// Where the next hut's door is drawn while it is out of sight: this far right of the anchor (figure
/// heights), and at least this large.
const AHEAD: f32 = 0.6;
const SMALLEST: f32 = 0.3;

/// The frame the next hut and its runners are drawn in: the page's own once the hut is near, else one
/// that sets it small and high on its rise ahead. Returns it and how far along it is (1: arrived).
pub fn ahead(f: &Frame) -> (Frame, f32) {
    let d = LEN - f.cam[0];
    if d <= AHEAD {
        return (*f, 1.0);
    }
    let dp = AHEAD / d;
    let ds = dp.max(SMALLEST);
    let k = f.k * ds;
    // (high, but never above the frame: deep in a valley the hut's own height would be)
    let high = f.anchor[1] + f.cam[1] * f.k - (1.0 - dp) * f.k * 0.9;
    let door = [
        f.anchor[0] + AHEAD * f.k,
        high.max(f.t + f.k * (0.25 + 0.95 * ds)),
    ];
    let far = Frame {
        k,
        anchor: [door[0] - (LEN - f.cam[0]) * k, door[1] - f.cam[1] * k],
        pen: f.pen * (0.6 + 0.4 * ds),
        ..*f
    };
    (far, dp)
}

/// The rise the next hut stands on while it is ahead: a hill cut from paper, outlined and hatched down
/// its side, as the chronicle's hills are.
pub fn rise(ink: &mut Ink, f: &Frame, far: &Frame, dp: f32) {
    if dp >= 1.0 {
        return;
    }
    let door = far.at(LEN, 0.0, 1.0);
    let foot = f.at(f.cam[0], 0.0, 1.0)[1] + f.k * 0.1;
    let w = far.k * 2.6;
    let pts: Vec<[f32; 2]> = (0..=16)
        .map(|i| {
            let s = i as f32 / 16.0;
            let x = door[0] - w * 0.9 + s * w * 2.2;
            let bump = (1.0 - ((s - 0.42) / 0.5).powi(2)).max(0.0).sqrt();
            [x, foot - (foot - door[1]) * bump.max(0.0) - far.k * 0.02]
        })
        .collect();
    let mut fill = pts.clone();
    fill.push([pts[16][0], foot]);
    fill.push([pts[0][0], foot]);
    ink.fill(&fill, PAPER);
    let pen = Pen::hand(dp * 7.0);
    ink.line(&pts, f.pen * 1.3, INK, pen);
    for (i, p) in pts.iter().enumerate().skip(9).step_by(1) {
        let l = far.k * (0.2 + 0.08 * (i % 3) as f32);
        ink.line(
            &[[p[0], p[1] + far.k * 0.05], [p[0] + l * 0.3, p[1] + l]],
            f.pen * 0.7,
            INK,
            pen,
        );
    }
}

/// A runner's name over his head, if he is someone's: lettered on a slip of paper laid over the scene,
/// so no hatching runs through it.
pub fn name(ink: &mut Ink, sc: &Scene, seat: Option<u8>, feet: [f32; 2], s: f32, alpha: f32) {
    let Some(seat) = seat else {
        return;
    };
    let word = if seat == sc.relay.me { "YOU" } else { "FRIEND" };
    let f = sc.frame;
    let h = (s * 0.1).max(f.h * 0.012);
    let w = letters::width(word, h);
    let at = [feet[0] - w * 0.5, feet[1] - s * 1.3 - h];
    let pad = h * 0.4;
    let tilt = h * 0.12 * if seat % 2 == 0 { 1.0 } else { -1.0 };
    let slip = [
        [at[0] - pad, at[1] - pad + tilt],
        [at[0] + w + pad, at[1] - pad - tilt],
        [at[0] + w + pad, at[1] + h + pad - tilt],
        [at[0] - pad, at[1] + h + pad + tilt],
    ];
    let a = alpha.clamp(0.0, 1.0);
    let cut = Cut {
        margin: 0.0,
        shadow: [f.pen * 1.6, f.pen * 1.2],
        seed: seat as f32 + 0.5,
    };
    ink.cut(cut, |ink| {
        ink.alpha = a;
        ink.fill(&slip, PAPER);
        let mut rim = slip.to_vec();
        rim.push(slip[0]);
        ink.line(&rim, f.pen * 0.6, INK, Pen::hand(seat as f32));
        letters::write(ink, word, at, h, f.pen * 1.15, seat as u32 + 5);
    });
    ink.alpha = 1.0;
    ink.keep_clear([
        slip[0][0],
        slip[1][1].min(slip[0][1]),
        slip[1][0],
        slip[2][1].max(slip[3][1]),
    ]);
}

/// The line under the frame: what is happening, to you.
pub fn caption(ink: &mut Ink, sc: &Scene) {
    let f = sc.frame;
    let text = told(sc);
    let room = f.h - f.b;
    let h = (room * 0.3).min((f.r - f.l) * 0.92 / (text.chars().count() as f32 * 5.3 / 6.0));
    let w = letters::width(text, h);
    letters::write(
        ink,
        text,
        [(f.w - w) * 0.5, f.b + room * 0.3],
        h,
        f.pen * 1.2,
        21,
    );
}

fn told(sc: &Scene) -> &'static str {
    let r = sc.relay;
    let me = r.me;
    if sc.leavers.iter().any(|l| l.age < TOLD_S) {
        return "YOUR FRIEND HAS GONE HOME";
    }
    let came = r
        .here
        .iter()
        .any(|s| *s != me && sc.here_for.get(*s as usize).is_some_and(|t| *t < TOLD_S));
    if came {
        return "A FRIEND HAS COME TO RUN";
    }
    if sc.knot.is_some_and(|k| k.running) {
        return if r.giver.seat == Some(me) {
            "OUT OF BREATH YOU CHANGE A WORD"
        } else {
            "OUT OF BREATH A WORD IS CHANGED"
        };
    }
    let giver = r.giver.seat;
    let taker = if r.last() { None } else { r.receiver.seat };
    match r.phase {
        Phase::Arrive { .. } => match r.result() {
            Some((true, true)) => "IN WHOLE AND BY DAY",
            Some((true, false)) => "WHOLE BUT AFTER DARK",
            Some((false, true)) => "BY DAY BUT WORDS CHANGED",
            _ => "LATE AND WORDS CHANGED",
        },
        Phase::Pass { .. } if giver == Some(me) => "YOU GIVE THE WORDS",
        Phase::Pass { .. } if taker == Some(me) => "YOU TAKE THE WORDS",
        Phase::Pass { .. } => "THE WORDS ARE GIVEN",
        Phase::Run => running(giver, taker, me),
    }
}

/// While the stage is run: who carries the words, and to whom.
fn running(giver: Option<u8>, taker: Option<u8>, me: u8) -> &'static str {
    match (giver, taker) {
        (Some(g), Some(t)) if g == me && t != me => "YOU RUN THE WORDS TO YOUR FRIEND",
        (Some(g), _) if g == me => "YOU CARRY THE WORDS",
        (Some(_), Some(t)) if t == me => "YOUR FRIEND RUNS THEM TO YOU",
        (Some(_), _) => "YOUR FRIEND CARRIES THE WORDS",
        (None, Some(t)) if t == me => "A RUNNER BRINGS THEM TO YOU",
        _ => "THE ROAD CARRIES THE WORDS",
    }
}
