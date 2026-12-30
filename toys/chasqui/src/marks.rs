//! Who is who, written as Guaman Poma wrote on his drawings: he lettered names and words inside the
//! frame beside his figures and a line under it, so each runner who is someone's has his name over his
//! head ("YOU", "FRIEND", the same runner on every phone), and the line under the frame says what is
//! happening to you. And the next hut is in sight, as Garcilaso says the huts were set ("de manera que se
//! viesen las unas a las otras"): while it is beyond the frame it is drawn small on its rise ahead, with
//! whoever waits at its door, and comes down to the road as the giver nears.

use crate::ink::{Cut, Ink, Label, Pen, INK, LABELS, PAPER};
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

/// A runner's name over his head, if he is someone's: asked for here, lettered by `names` once the
/// scene is laid.
pub fn name(ink: &mut Ink, seat: Option<u8>, feet: [f32; 2], s: f32, alpha: f32) {
    let Some(seat) = seat else {
        return;
    };
    let ok = feet.iter().all(|v| v.is_finite()) && s.is_finite() && s > 0.0;
    if ok && ink.labels.len() < LABELS {
        ink.labels.push(Label {
            seat,
            feet,
            s,
            alpha,
        });
    }
}

/// A name's slip as it is laid: its letters' height and where they start, and the box it covers
/// (its paper, its tilt and its shadow).
#[derive(Clone, Copy)]
struct Slip {
    h: f32,
    w: f32,
    at: [f32; 2],
}

impl Slip {
    fn new(word: &str, l: &Label, f: &Frame) -> Slip {
        let h = (l.s * 0.1).max(f.h * 0.012);
        let w = letters::width(word, h);
        Slip {
            h,
            w,
            at: [l.feet[0] - w * 0.5, l.feet[1] - l.s * 1.3 - h],
        }
    }

    fn moved(self, at: [f32; 2]) -> Slip {
        Slip { at, ..self }
    }

    /// The box it covers, with its shadow (left, top, right, bottom).
    fn bounds(&self, f: &Frame) -> [f32; 4] {
        let pad = self.h * 0.4 + self.h * 0.12;
        [
            self.at[0] - pad,
            self.at[1] - pad,
            self.at[0] + self.w + pad + f.pen * 1.6,
            self.at[1] + self.h + pad + f.pen * 1.2,
        ]
    }
}

/// The box a seat's name would cover over a runner whose feet are at `feet`, before it is moved
/// aside for another.
pub fn over(sc: &Scene, seat: u8, feet: [f32; 2], s: f32) -> [f32; 4] {
    let word = if seat == sc.relay.me { "YOU" } else { "FRIEND" };
    let l = Label {
        seat,
        feet,
        s,
        alpha: 1.0,
    };
    Slip::new(word, &l, &sc.frame).bounds(&sc.frame)
}

fn apart(a: &[f32; 4], b: &[f32; 4], gap: f32) -> bool {
    a[2] + gap <= b[0] || b[2] + gap <= a[0] || a[3] + gap <= b[1] || b[3] + gap <= a[1]
}

/// Where a slip goes: as near over its runner as it can lie inside the frame and clear of the slips
/// already laid, moved aside along its row first, then a row up (or down) at a time.
fn place(slip: Slip, laid: &[[f32; 4]], off: &[[f32; 4]], f: &Frame) -> Slip {
    let inset = f.pen * 3.0;
    let b = slip.bounds(f);
    let (bw, bh) = (b[2] - b[0], b[3] - b[1]);
    let shift = [slip.at[0] - b[0], slip.at[1] - b[1]];
    let lo = [f.l + inset, f.t + inset];
    let hi = [(f.r - inset - bw).max(lo[0]), (f.b - inset - bh).max(lo[1])];
    let gap = slip.h * 0.3;
    let fits = |x: f32, y: f32| {
        let c = [x, y, x + bw, y + bh];
        x >= lo[0] - 0.01
            && x <= hi[0] + 0.01
            && y >= lo[1] - 0.01
            && y <= hi[1] + 0.01
            && laid.iter().chain(off).all(|o| apart(&c, o, gap))
    };
    let want = [b[0].clamp(lo[0], hi[0]), b[1].clamp(lo[1], hi[1])];
    let mut best: Option<([f32; 2], f32)> = None;
    for row in [0.0, -1.0, -2.0, 1.0, -3.0, 2.0] {
        let y = (want[1] + row * (bh + gap)).clamp(lo[1], hi[1]);
        let mut try_x = |x: f32| {
            let x = x.clamp(lo[0], hi[0]);
            if fits(x, y) {
                let d = (x - b[0]).abs() + (y - b[1]).abs() * 1.5;
                if best.is_none_or(|(_, e)| d < e) {
                    best = Some(([x, y], d));
                }
            }
        };
        try_x(want[0]);
        for o in laid.iter().chain(off) {
            try_x(o[0] - gap - bw);
            try_x(o[2] + gap);
        }
    }
    let at = best.map_or(want, |(p, _)| p);
    slip.moved([at[0] + shift[0], at[1] + shift[1]])
}

/// Letters the names asked for, each on a slip of paper laid over the scene (so no hatching runs
/// through it): the nearest runners' first, each as near over its runner as it can lie, none over
/// another and none past the frame.
pub fn names(ink: &mut Ink, sc: &Scene) {
    let f = sc.frame;
    let mut labels = std::mem::take(&mut ink.labels);
    // the nearest (largest) first: they keep their places, the small far ones give way
    labels.sort_unstable_by(|a, b| b.s.total_cmp(&a.s).then(a.feet[0].total_cmp(&b.feet[0])));
    ink.slips.clear();
    for l in &labels {
        let word = if l.seat == sc.relay.me {
            "YOU"
        } else {
            "FRIEND"
        };
        let slip = place(Slip::new(word, l, &f), &ink.slips, &ink.off, &f);
        lay_slip(ink, &f, word, &slip, l);
        let b = slip.bounds(&f);
        ink.slips.push(b);
        ink.keep_clear(b);
    }
    labels.clear();
    ink.labels = labels;
}

fn lay_slip(ink: &mut Ink, f: &Frame, word: &str, s: &Slip, l: &Label) {
    let (at, h, w) = (s.at, s.h, s.w);
    let pad = h * 0.4;
    let tilt = h * 0.12 * if l.seat.is_multiple_of(2) { 1.0 } else { -1.0 };
    let slip = [
        [at[0] - pad, at[1] - pad + tilt],
        [at[0] + w + pad, at[1] - pad - tilt],
        [at[0] + w + pad, at[1] + h + pad - tilt],
        [at[0] - pad, at[1] + h + pad + tilt],
    ];
    let a = l.alpha.clamp(0.0, 1.0);
    let cut = Cut {
        margin: 0.0,
        shadow: [f.pen * 1.6, f.pen * 1.2],
        seed: l.seat as f32 + 0.5,
    };
    ink.cut(cut, |ink| {
        ink.alpha = a;
        ink.fill(&slip, PAPER);
        let mut rim = slip.to_vec();
        rim.push(slip[0]);
        ink.line(&rim, f.pen * 0.6, INK, Pen::hand(l.seat as f32));
        letters::write(ink, word, at, h, f.pen * 1.15, l.seat as u32 + 5);
    });
    ink.alpha = 1.0;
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
