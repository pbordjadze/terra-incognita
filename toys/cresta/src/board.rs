//! The board at the finish: over it, the round just ridden, its time brushed large (a flourish under it in
//! the rider's sand if it's the best on the board) or a shuttlecock for a flight out (its fallers are the
//! Shuttlecock Club); each player's row in their tinted sand with their own mark, their best time brushed
//! out in black sand figures as the hand writes them, a shuttlecock for each flight out, a tick a round;
//! below it the next rider waiting at the top beside their toboggan, who leans and crouches as the phone
//! (or a finger) does, and is off when it plainly leans. And the brush's sweep that clears the table
//! between one scene and the next.

use crate::game::{PLAYERS, TINTS};
use crate::run::Hands;
use crate::scene::{grey, tint, DARK};
use toy_kit::paint::Painter;

/// The figures as the brush draws them, in a box 0.6 wide and 1 tall (y down).
fn glyph(ch: char) -> &'static [[f32; 2]] {
    match ch {
        '0' => &[
            [0.3, 0.0],
            [0.08, 0.15],
            [0.02, 0.5],
            [0.1, 0.87],
            [0.3, 1.0],
            [0.5, 0.87],
            [0.58, 0.5],
            [0.52, 0.15],
            [0.3, 0.0],
        ],
        '1' => &[[0.12, 0.22], [0.36, 0.0], [0.36, 1.0]],
        '2' => &[
            [0.04, 0.22],
            [0.25, 0.0],
            [0.52, 0.12],
            [0.52, 0.38],
            [0.04, 1.0],
            [0.6, 0.98],
        ],
        '3' => &[
            [0.05, 0.08],
            [0.52, 0.04],
            [0.24, 0.42],
            [0.55, 0.62],
            [0.45, 0.92],
            [0.2, 1.0],
            [0.0, 0.9],
        ],
        '4' => &[[0.46, 1.0], [0.46, 0.0], [0.0, 0.68], [0.6, 0.68]],
        '5' => &[
            [0.56, 0.0],
            [0.12, 0.0],
            [0.06, 0.44],
            [0.4, 0.4],
            [0.58, 0.66],
            [0.42, 0.96],
            [0.0, 0.92],
        ],
        '6' => &[
            [0.52, 0.04],
            [0.16, 0.36],
            [0.04, 0.74],
            [0.28, 1.0],
            [0.54, 0.82],
            [0.46, 0.55],
            [0.08, 0.6],
        ],
        '7' => &[[0.0, 0.02], [0.6, 0.0], [0.22, 1.0]],
        '8' => &[
            [0.3, 0.48],
            [0.06, 0.24],
            [0.3, 0.0],
            [0.54, 0.24],
            [0.3, 0.48],
            [0.02, 0.74],
            [0.3, 1.0],
            [0.58, 0.74],
            [0.3, 0.48],
        ],
        '9' => &[
            [0.54, 0.38],
            [0.28, 0.5],
            [0.04, 0.3],
            [0.28, 0.0],
            [0.54, 0.2],
            [0.48, 1.0],
        ],
        _ => &[],
    }
}

/// Brushes `text` from `at` (its top left, px), figures `h` px tall, as far as `done` (0..1) of its strokes.
pub fn write(p: &mut Painter, text: &str, at: [f32; 2], h: f32, done: f32, col: [f32; 4]) {
    let n = text.chars().count().max(1) as f32;
    let r = (h * 0.075).max(0.8);
    let mut x = at[0];
    for (i, ch) in text.chars().enumerate() {
        let start = i as f32 / n;
        let k = ((done - start) * n).clamp(0.0, 1.0);
        if k <= 0.0 {
            break;
        }
        if ch == '.' {
            p.disc([x + h * 0.1, at[1] + h * 0.92], r * 1.3, 1.0, col);
            x += h * 0.32;
            continue;
        }
        let g = glyph(ch);
        let segs = g.len().saturating_sub(1).max(1) as f32;
        for (j, w) in g.windows(2).enumerate() {
            let f = ((k * segs) - j as f32).clamp(0.0, 1.0);
            if f <= 0.0 {
                break;
            }
            let a = [x + w[0][0] * h, at[1] + w[0][1] * h];
            let b0 = [x + w[1][0] * h, at[1] + w[1][1] * h];
            let b = [a[0] + (b0[0] - a[0]) * f, a[1] + (b0[1] - a[1]) * f];
            p.line(a, b, r, 1.2, col);
        }
        x += h * 0.8;
    }
}

/// A shuttlecock: its cork and its feathers.
fn shuttlecock(p: &mut Painter, at: [f32; 2], h: f32) {
    let cork = [at[0], at[1] + h * 0.85];
    for k in 0..5 {
        let a = -0.5 + k as f32 * 0.25;
        p.line(
            cork,
            [at[0] + a * h * 0.7, at[1]],
            (h * 0.05).max(0.7),
            1.0,
            grey(0.3),
        );
    }
    p.line(
        [at[0] - h * 0.33, at[1] + h * 0.1],
        [at[0] + h * 0.33, at[1] + h * 0.1],
        (h * 0.04).max(0.6),
        1.0,
        grey(0.3),
    );
    p.disc(cork, h * 0.16, 1.0, grey(DARK));
}

/// A player's own mark, in black sand on their seat: a ring, a cross, a bar, two dots.
fn emblem(p: &mut Painter, at: [f32; 2], w: f32, player: usize) {
    let r = w * 0.055;
    let ink = grey(DARK);
    let th = (w * 0.018).max(0.7);
    match player % PLAYERS {
        0 => p.ring(at, r, th, 0.8, ink),
        1 => {
            p.line([at[0] - r, at[1] - r], [at[0] + r, at[1] + r], th, 0.8, ink);
            p.line([at[0] - r, at[1] + r], [at[0] + r, at[1] - r], th, 0.8, ink);
        }
        2 => p.line(
            [at[0] - r * 1.6, at[1]],
            [at[0] + r * 1.6, at[1]],
            th * 1.4,
            0.8,
            ink,
        ),
        _ => {
            p.disc([at[0] - r * 0.9, at[1]], r * 0.45, 0.8, ink);
            p.disc([at[0] + r * 0.9, at[1]], r * 0.45, 0.8, ink);
        }
    }
}

/// A toboggan from above, as an emblem: its seat in its player's sand, their mark on it.
fn sled(p: &mut Painter, at: [f32; 2], w: f32, player: usize) {
    let col = TINTS[player % PLAYERS];
    p.line(
        [at[0] - w * 0.5, at[1]],
        [at[0] + w * 0.5, at[1]],
        w * 0.16,
        1.0,
        tint(col, 0.85),
    );
    for y in [-0.2, 0.2] {
        p.line(
            [at[0] - w * 0.58, at[1] + w * y],
            [at[0] + w * 0.58, at[1] + w * y],
            (w * 0.025).max(0.6),
            1.0,
            grey(DARK),
        );
    }
    emblem(p, at, w, player);
}

/// Each player's row, for the board.
pub struct Row {
    pub runs: usize,
    pub best: Option<f64>,
    pub out: usize,
}

/// The board's place on the table (px): its sides, its top, a row's height and its foot.
struct Place {
    w: f32,
    h: f32,
    left: f32,
    right: f32,
    top: f32,
    row_h: f32,
    bottom: f32,
    snow: f32,
}

impl Place {
    fn new(size: [f32; 2]) -> Place {
        let [w, h] = size;
        let top = h * 0.2;
        let row_h = h * 0.085;
        Place {
            w,
            h,
            left: w * 0.12,
            right: w * 0.88,
            top,
            row_h,
            bottom: top + row_h * (PLAYERS as f32 + 0.6),
            snow: h * 0.72,
        }
    }
}

/// The snow the board stands in, the valley's far edge and a few trees on it.
fn snowfield(p: &mut Painter, at: &Place) {
    let (w, h, snow) = (at.w, at.h, at.snow);
    p.line(
        [-w * 0.2, snow + h * 0.2],
        [w * 1.2, snow + h * 0.2],
        h * 0.2,
        h * 0.02,
        grey(0.93),
    );
    for (x, tall) in [
        (0.06, 0.07),
        (0.16, 0.05),
        (0.84, 0.06),
        (0.93, 0.08),
        (0.27, 0.035),
        (0.74, 0.04),
    ] {
        let (x, tall) = (w * x, h * tall);
        for k in 0..6 {
            let f = (k as f32 + 0.5) / 6.0;
            let y = snow - tall * (0.1 + 0.9 * f) + tall * 0.04;
            let half = tall * 0.32 * (1.0 - f);
            p.line(
                [x - half, y],
                [x + half, y],
                (tall / 10.0).max(0.8),
                1.0,
                grey(0.3),
            );
        }
        p.line(
            [x, snow],
            [x, snow - tall],
            (tall * 0.03).max(0.6),
            0.8,
            grey(0.3),
        );
    }
}

/// The board's frame, brushed in four strokes, its lintel and its two legs.
fn frame(p: &mut Painter, at: &Place) {
    let fr = (at.w * 0.012).max(1.0);
    for x in [at.left + at.w * 0.06, at.right - at.w * 0.06] {
        p.line(
            [x, at.bottom],
            [x, at.snow + at.h * 0.015],
            fr * 1.2,
            1.5,
            grey(0.3),
        );
    }
    let (l, r, t, b) = (at.left, at.right, at.top, at.bottom);
    for (a, c) in [
        ([l, t], [r, t]),
        ([r, t], [r, b]),
        ([r, b], [l, b]),
        ([l, b], [l, t]),
    ] {
        p.line(a, c, fr, 1.5, grey(0.28));
    }
    p.line(
        [l - at.w * 0.03, t - fr * 3.0],
        [r + at.w * 0.03, t - fr * 3.0],
        fr * 1.6,
        1.5,
        grey(DARK),
    );
}

/// One player's row: their toboggan, their best time written as far as `done`, a shuttlecock for each
/// flight out, a tick a round.
fn row(p: &mut Painter, at: &Place, i: usize, r: &Row, done: f32) {
    let (w, left, right) = (at.w, at.left, at.right);
    let y = at.top + at.row_h * (i as f32 + 0.8);
    let col = TINTS[i];
    if r.runs == 0 {
        // a row no one has ridden yet: a faint rule
        p.line(
            [left + w * 0.05, y],
            [right - w * 0.05, y],
            0.8,
            1.0,
            grey(0.82),
        );
        return;
    }
    sled(p, [left + w * 0.1, y], w * 0.11 * 1.3, i);
    let fig = at.row_h * 0.55;
    if let Some(t) = r.best {
        write(
            p,
            &format!("{t:.2}"),
            [left + w * 0.22, y - fig * 0.55],
            fig,
            done,
            grey(DARK),
        );
    }
    let x0 = left + w * 0.62;
    for k in 0..r.out.min(3) {
        shuttlecock(p, [x0 + k as f32 * fig * 0.75, y - fig * 0.5], fig * 0.85);
    }
    for k in 0..r.runs.min(8) {
        let x = right - w * 0.04 - k as f32 * w * 0.018;
        p.line(
            [x, y + fig * 0.15],
            [x - w * 0.006, y + fig * 0.55],
            0.9,
            0.8,
            tint(col, 0.6),
        );
    }
}

/// The round just kept: whose, its time (None: out at Shuttlecock), and whether it's the board's best.
#[derive(Clone, Copy)]
pub struct Fresh {
    pub player: usize,
    pub time: Option<f64>,
    pub best: bool,
}

/// The next rider, at the top: whose turn, and the hands the phone (or a finger) gives now.
#[derive(Clone, Copy)]
pub struct Waiting {
    pub player: usize,
    pub hands: Hands,
}

/// The board, `b` s after it came: the round just ridden over it, large; rows of those who have ridden;
/// the newest round's row (`fresh_row`) written out as the hand goes; the next rider waiting at the foot.
pub fn draw(
    p: &mut Painter,
    size: [f32; 2],
    rows: &[Row; PLAYERS],
    fresh: Option<Fresh>,
    fresh_row: Option<usize>,
    waiting: Waiting,
    b: f64,
) {
    let at = Place::new(size);
    snowfield(p, &at);
    frame(p, &at);
    let done = ((b - 0.6) / 1.4).clamp(0.0, 1.0) as f32;
    for (i, r) in rows.iter().enumerate() {
        let d = if fresh_row == Some(i) { done } else { 1.0 };
        row(p, &at, i, r, d);
    }
    if let Some(f) = fresh {
        head(p, &at, f, b);
    }
    rider(p, &at, waiting, b);
}

/// Over the board, the round just ridden: its time large, a flourish under a best; or a shuttlecock.
fn head(p: &mut Painter, at: &Place, f: Fresh, b: f64) {
    let (w, h) = (at.w, at.h);
    let col = TINTS[f.player % PLAYERS];
    let fig = h * 0.075;
    let y = h * 0.075;
    match f.time {
        Some(t) => {
            let text = format!("{t:.2}");
            let wide = fig * (0.8 * 4.0 + 0.32);
            let x = w * 0.56 - wide * 0.5;
            let done = ((b - 0.6) / 1.4).clamp(0.0, 1.0) as f32;
            write(p, &text, [x, y], fig, done, grey(DARK));
            if f.best {
                // the flourish, brushed once the figures are done
                let k = ((b - 2.1) / 0.5).clamp(0.0, 1.0) as f32;
                let y2 = y + fig * 1.25;
                let x1 = x - fig * 0.2 + (wide + fig * 0.4) * k;
                if k > 0.0 {
                    p.line(
                        [x - fig * 0.2, y2],
                        [x1, y2 - fig * 0.06 * k],
                        fig * 0.09,
                        1.2,
                        tint(col, 0.9),
                    );
                    p.line(
                        [x, y2 + fig * 0.2],
                        [x + (wide * 0.8) * k, y2 + fig * 0.18],
                        fig * 0.05,
                        1.0,
                        tint(col, 0.8),
                    );
                }
            }
        }
        None => {
            let k = ((b - 0.6) / 0.3).clamp(0.0, 1.0) as f32;
            if k > 0.0 {
                shuttlecock(p, [w * 0.5, y], fig * 1.3 * (0.6 + 0.4 * k));
            }
        }
    }
    // the rider's own mark before it
    sled(p, [w * 0.1, y + fig * 0.55], w * 0.1, f.player);
}

/// The next rider at the top, standing behind their toboggan with their hands on it: they crouch and
/// lean as the phone (or the finger) does, and now and then rock it, ready.
fn rider(p: &mut Painter, at: &Place, wt: Waiting, b: f64) {
    let (w, h) = (at.w, at.h);
    let a = wt.hands.lean.abs().max(wt.hands.rake).min(1.0) as f32;
    let ready = ((b * 1.1).sin().max(0.0).powi(6)) as f32 * 0.5;
    let push = a.max(ready);
    let lean = wt.hands.lean as f32;
    let y = h * 0.84;
    let sw = w * 0.34;
    let cx = w * 0.56 + push * sw * 0.08 + lean * sw * 0.05;
    // the start: the ice leading off down the run
    p.line(
        [w * 0.3, y + sw * 0.12],
        [w * 0.95, y + sw * 0.12],
        sw * 0.09,
        3.0,
        grey(0.84),
    );
    sled(p, [cx, y], sw, wt.player);
    let ink = grey(DARK);
    let bend = 0.12 + 0.2 * push;
    let foot = [cx - sw * 0.78, y + sw * 0.1];
    let hip = [
        cx - sw * 0.74 + push * sw * 0.04,
        y - sw * (0.42 - bend * 0.4),
    ];
    let sh = [
        hip[0] + sw * (0.12 + bend * 0.6),
        hip[1] - sw * (0.26 - bend * 0.5) + lean * sw * 0.02,
    ];
    let r = (sw * 0.045).max(0.8);
    p.line(foot, hip, r * 1.1, 1.0, ink);
    p.line([foot[0] - sw * 0.08, foot[1]], hip, r * 1.1, 1.0, ink);
    p.line(hip, sh, r * 1.8, 1.0, ink);
    p.line(sh, [cx - sw * 0.5, y - sw * 0.05], r * 0.8, 1.0, ink);
    let headc = [sh[0] + sw * 0.07, sh[1] - sw * 0.09];
    p.disc(headc, sw * 0.075, 1.0, ink);
    p.disc(
        [headc[0], headc[1] - sw * 0.03],
        sw * 0.05,
        1.0,
        tint(TINTS[wt.player % PLAYERS], 0.85),
    );
}

/// The brush sweeping the table clean: `k` (0..1) of it covered, top to bottom, in broad strokes.
pub fn sweep(p: &mut Painter, size: [f32; 2], k: f32) {
    let [w, h] = size;
    let bands = 14;
    let bh = h / bands as f32;
    for i in 0..bands {
        let f = (k * bands as f32 - i as f32).clamp(0.0, 1.0);
        if f <= 0.0 {
            break;
        }
        let y = bh * (i as f32 + 0.5);
        let x1 = -w * 0.2 + (w * 1.4) * f;
        let wob = ((i * 37 % 11) as f32 / 11.0 - 0.5) * bh * 0.3;
        p.line(
            [-w * 0.2, y],
            [x1, y + wob],
            bh * 0.75,
            bh * 0.3,
            grey(0.97),
        );
    }
}
