//! A phone's own picture, in the same wax: its wolf, big, on the shore at the foot of the glass, its mark
//! over it (the same pigment and number as on the big screen), throwing its head back as you hold; your
//! note a thick daub where your finger is, its ribbon drifting off behind it; the others' notes as lines
//! of their pigments across the sky, so sitting on someone's note shows as lying on their line. Words only
//! to teach, once, or to say what just happened: a few, scratched through the wax.

use crate::layout::{self, Layout};
use crate::mark::mark;
use crate::pad::Pad;
use crate::scene::{mix3, ribbon, stroke};
use crate::wax::{Cut, Strokes};
use crate::wolf::{wolf, Coat, Pose};
use crate::words::{Line, Words};
use toy_kit::together::Line as Room;

/// Where the pitch `p` is on the glass (y), the inverse of `Pad::pitch_at`.
pub fn pitch_y(p: f32, h: f32) -> f32 {
    (0.9 - 0.8 * p.clamp(0.0, 1.0)) * h
}

/// Taught: howled this long in all (s), the gesture's words go.
const TAUGHT: f32 = 3.5;

/// What a phone says, in up to two lines: what just happened, or (until it has howled a while) who you
/// are and what to do; nothing, mostly.
pub fn lines(pad: &Pad, room: &Room, alone: bool) -> [Option<Line>; 3] {
    let none = [None, None, None];
    if alone {
        return if pad.held < TAUGHT {
            [Some(Line::Hold), None, None]
        } else {
            none
        };
    }
    if !pad.screen_here(room) {
        return [Some(Line::Wait), None, None];
    }
    let t = pad.t;
    if let Some((a, at)) = pad.answered {
        if t >= at && t - at < 5.0 {
            let said = match a {
                2 => Line::Pack,
                1 => Line::Lone,
                _ => Line::None,
            };
            return [Some(said), None, None];
        }
    }
    if pad.near && pad.near_for > 0.5 {
        return [Some(Line::Off), None, None];
    }
    if pad.held < 0.6 {
        let first = pad.number(room).map(Line::Wolf);
        return [first, Some(Line::Hold), None];
    }
    if pad.held < TAUGHT && pad.finger.is_some() {
        return [Some(Line::Slide), None, None];
    }
    if pad.world.as_ref().is_some_and(|w| w.k == 1) && pad.finger.is_none() {
        return [Some(Line::Call), None, None];
    }
    none
}

/// The lines as cuts in the wax: the first larger, the rest under it, each fitted to the glass's width.
pub fn cuts(words: &Words, said: &[Option<Line>; 3], w: f32, h: f32, k: f32) -> Vec<Cut> {
    let mut out = Vec::new();
    let mut y = 0.06 * h;
    for (i, l) in said.iter().enumerate() {
        let Some(l) = l else { continue };
        let (row, src) = words.row(*l);
        let big = if i == 0 { 0.054 } else { 0.046 } * h;
        let tall = big.min(0.9 * w * words.row_px / src.max(1.0));
        let wide = src / words.row_px * tall;
        out.push(Cut {
            row,
            at: [(w - wide) * 0.5, y, wide, tall],
            w: src,
            alpha: k,
        });
        y += tall * 1.0;
    }
    out
}

/// The others' notes: a line of each one's pigment across the sky at its pitch.
fn others(s: &mut Strokes, pad: &Pad, room: &Room, me: u16, w: f32, h: f32) {
    let Some(world) = pad.world.as_ref().filter(|_| pad.screen_here(room)) else {
        return;
    };
    for (i, n) in world.v.iter().enumerate() {
        if n[0] == me && me != 0 {
            continue;
        }
        let y = pitch_y(n[1] as f32 / 1000.0, h);
        let pc = layout::pigment(n[0] as u8);
        stroke(
            &mut s.paint,
            [0.03 * w, y],
            [0.97 * w, y + 0.002 * h],
            0.0055 * h,
            mix3(pc, layout::UMBER, 0.15),
            0.8,
            i as f32 * 0.7,
            1.0,
        );
    }
}

/// Before the first howl: a ring of cream where a thumb goes, swelling and easing like a breath.
fn hint(s: &mut Strokes, w: f32, h: f32, drawing: i64) {
    let k = (drawing as f32 * 0.5).sin() * 0.5 + 0.5;
    let c = [0.5 * w, 0.42 * h];
    let r = (0.11 + 0.025 * k) * w;
    let n = 14;
    for i in 0..n {
        let a0 = i as f32 / n as f32 * std::f32::consts::TAU;
        let a1 = a0 + 0.9 * std::f32::consts::TAU / n as f32;
        stroke(
            &mut s.paint,
            [c[0] + r * a0.cos(), c[1] + r * a0.sin()],
            [c[0] + r * a1.cos(), c[1] + r * a1.sin()],
            0.012 * w,
            layout::CREAM,
            0.5 + 0.4 * k,
            i as f32 * 0.3,
            0.9,
        );
    }
}

/// Every figure of this frame of a phone.
#[allow(clippy::too_many_arguments)] // (a phone's every word)
pub fn paint(
    s: &mut Strokes,
    pad: &Pad,
    room: &Room,
    alone_number: Option<u8>,
    w: f32,
    h: f32,
    drawing: i64,
) {
    s.clear();
    let number = alone_number.or_else(|| pad.number(room)).unwrap_or(0);
    let c = if number == 0 {
        layout::BONE
    } else {
        layout::pigment(number)
    };
    others(s, pad, room, number as u16, w, h);
    let v = &pad.voice;
    if pad.held < 0.6 && pad.finger.is_none() {
        hint(s, w, h, drawing);
    }
    // the wolf on the shore, its mark over it
    let len = 0.62 * w;
    let foot = [0.42 * w, 0.835 * h];
    let pose = Pose {
        lift: v.level,
        gait: 0.0,
        face: 1.0,
    };
    let coat = Coat {
        pigment: (number != 0).then_some(c),
        light: 0.7 + 0.3 * v.level,
    };
    let seed = 11.0 + number as f32 + (drawing % 7) as f32 * 0.013;
    wolf(s, foot, len, pose, coat, 1.0, seed);
    mark(
        s,
        [foot[0] - 0.12 * len, foot[1] - 1.02 * len],
        0.085 * w,
        c,
        number,
        1.0,
        seed,
    );
    // your note: a daub where the finger is, its ribbon drifting off to the left behind it
    let x = 0.84 * w;
    let y = pitch_y(v.pitch, h);
    let l = Layout {
        speed: 0.22 * w,
        climb: 0.01,
        ..Layout::new(w, h)
    };
    let py = |p: f32| pitch_y(p, h);
    if v.trail() {
        ribbon(&mut s.paint, v, [x, y], -1.0, &l, &py, c, 0.011 * h, 3.0);
    }
    if v.sounding() {
        // (shaking as it beats against another's note)
        let shake = if pad.near {
            0.007 * h * ((drawing as f32) * 2.1).sin()
        } else {
            0.0
        };
        stroke(
            &mut s.paint,
            [x - 0.03 * w, y + shake],
            [x + 0.05 * w, y - shake],
            0.017 * h * (0.5 + 0.5 * v.level),
            c,
            1.3,
            5.0,
            0.5,
        );
    }
}
