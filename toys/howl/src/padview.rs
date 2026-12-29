//! A phone's own picture, in the same wax: its wolf, big, on the shore at the foot of the glass, throwing its
//! head back as you hold; your howl's ribbon in your wolf's colour; at the right edge the notes the pack is
//! on now (each wolf's colour at its pitch), with yours, so you can see a note no one has; and its few
//! words scratched through the wax at the top.

use crate::layout::{self, Layout};
use crate::pad::Pad;
use crate::scene::{ribbon, stroke, wolf};
use crate::wax::{Cut, Dab};
use crate::words::{Line, Words};
use toy_kit::together::Line as Room;

/// Where the pitch `p` is on the glass (y), the inverse of `Pad::pitch_at`.
pub fn pitch_y(p: f32, h: f32) -> f32 {
    (0.9 - 0.8 * p.clamp(0.0, 1.0)) * h
}

/// What a phone says, in up to three lines: who you are, then what to do or what just happened.
pub fn lines(pad: &Pad, room: &Room, alone: bool) -> [Option<Line>; 3] {
    if alone {
        return [Some(Line::Hold), Some(Line::Slide), None];
    }
    if !pad.screen_here(room) {
        return [Some(Line::Wait), Some(Line::Hold), Some(Line::Slide)];
    }
    let first = pad.number(room).map(Line::Wolf);
    let t = pad.t;
    if let Some((a, at)) = pad.answered {
        // (for six seconds, and for as long as the screen says the answer is sounding)
        let sounding = pad.world.as_ref().is_some_and(|w| w.k == 4);
        if t >= at && (t - at < 6.0 || sounding) {
            let said = match a {
                2 => Line::Pack,
                1 => Line::Lone,
                _ => Line::None,
            };
            return [first, Some(said), None];
        }
    }
    if pad.near && pad.near_for > 0.25 {
        return [first, Some(Line::Near), Some(Line::Off)];
    }
    if pad.world.as_ref().is_some_and(|w| w.k == 1) && pad.finger.is_none() {
        return [first, Some(Line::Call), None];
    }
    [first, Some(Line::Hold), Some(Line::Slide)]
}

/// The lines as cuts in the wax: the first larger, the rest under it, each fitted to the glass's width.
pub fn cuts(words: &Words, said: &[Option<Line>; 3], w: f32, h: f32, k: f32) -> Vec<Cut> {
    let mut out = Vec::new();
    let mut y = 0.055 * h;
    for (i, l) in said.iter().enumerate() {
        let Some(l) = l else { continue };
        let (row, src) = words.row(*l);
        let big = if i == 0 { 0.050 } else { 0.036 } * h;
        let tall = big.min(0.88 * w * words.row_px / src.max(1.0));
        let wide = src / words.row_px * tall;
        out.push(Cut {
            row,
            at: [(w - wide) * 0.5, y, wide, tall],
            w: src,
            alpha: k,
        });
        y += tall * if i == 0 { 1.05 } else { 0.92 };
    }
    out
}

/// Every figure of this frame of a phone.
pub fn paint(
    out: &mut Vec<Dab>,
    pad: &Pad,
    room: &Room,
    alone_number: Option<u8>,
    w: f32,
    h: f32,
    drawing: i64,
) {
    out.clear();
    let number = alone_number.or_else(|| pad.number(room)).unwrap_or(0);
    let c = if number == 0 {
        layout::BONE
    } else {
        layout::pigment(number)
    };
    let me = number as u16;
    // the notes the pack is on: a short stroke at each one's pitch, at the right edge
    let x = 0.90 * w;
    if let Some(world) = pad.world.as_ref().filter(|_| pad.screen_here(room)) {
        for (i, n) in world.v.iter().enumerate() {
            if n[0] == me && me != 0 {
                continue;
            }
            let y = pitch_y(n[1] as f32 / 1000.0, h);
            let pc = layout::pigment(n[0] as u8);
            stroke(
                out,
                [x - 0.05 * w, y],
                [x + 0.05 * w, y],
                0.006 * h,
                pc,
                0.85,
                i as f32 * 0.7,
                0.7,
            );
        }
    }
    // your note: where the finger asks it, the brightest
    let v = &pad.voice;
    let y = pitch_y(v.pitch, h);
    if v.sounding() {
        let shake = if pad.near {
            0.006 * h * ((drawing as f32) * 2.1).sin()
        } else {
            0.0
        };
        stroke(
            out,
            [x - 0.07 * w, y + shake],
            [x + 0.07 * w, y - shake],
            0.011 * h * (0.5 + 0.5 * v.level),
            c,
            1.0,
            5.0,
            0.6,
        );
    }
    // the wolf on the shore, and its howl
    let len = 0.62 * w;
    let foot = [0.40 * w, 0.835 * h];
    wolf(
        out,
        foot,
        len,
        v.level,
        0.0,
        c,
        0.8 + 0.2 * v.level,
        1.0,
        11.0 + number as f32,
    );
    let l = Layout {
        speed: 0.22 * w,
        ..Layout::new(w, h)
    };
    let py = |p: f32| pitch_y(p, h);
    // (the ribbon starts at the note on the right and drifts left)
    if v.trail() {
        ribbon(out, v, [x - 0.07 * w, y], -1.0, &l, &py, c, 0.008 * h, 3.0);
    }
    // the dark wax band the words are scratched through
    for i in 0..3 {
        let yy = (0.045 + 0.045 * i as f32) * h;
        stroke(
            out,
            [0.03 * w, yy],
            [0.97 * w, yy + 0.004 * h],
            0.034 * h,
            [0.07, 0.07, 0.09],
            0.9,
            40.0 + i as f32,
            0.9,
        );
    }
}
