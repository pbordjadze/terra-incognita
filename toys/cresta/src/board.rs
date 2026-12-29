//! The board by the finish: a slab of dark sand heaped on the glass beside the run, and each player's row
//! brushed out of it so the light shows through: their toboggan in their tinted sand with their own mark,
//! their best time large (the newest written as the hand goes, a flourish under it in the rider's sand
//! if it's the board's best), a large shuttlecock for each flight out (its fallers are the Shuttlecock
//! Club), a tick a round; the rows not yet ridden hold only their toboggans, waiting. On the run below,
//! the next rider steps up carrying their toboggan, sets it down and waits, leaning and crouching as the
//! phone (or a finger) does, and is off when it plainly leans. And the brush's sweep that clears the
//! table between one scene and the next.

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

/// A shuttlecock: its cork and its feathers, in `col`.
fn shuttlecock(p: &mut Painter, at: [f32; 2], h: f32, col: [f32; 4]) {
    let cork = [at[0], at[1] + h * 0.85];
    for k in 0..5 {
        let a = -0.5 + k as f32 * 0.25;
        p.line(
            cork,
            [at[0] + a * h * 0.7, at[1]],
            (h * 0.05).max(0.7),
            1.0,
            col,
        );
    }
    p.line(
        [at[0] - h * 0.33, at[1] + h * 0.1],
        [at[0] + h * 0.33, at[1] + h * 0.1],
        (h * 0.04).max(0.6),
        1.0,
        col,
    );
    p.disc(cork, h * 0.16, 1.0, col);
}

/// A player's own mark on their seat: a ring, a cross, a bar, two dots.
fn emblem(p: &mut Painter, at: [f32; 2], w: f32, player: usize, ink: [f32; 4]) {
    let r = w * 0.055;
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

/// A toboggan from the side, as an emblem: its seat in its player's sand (`k` how bright), their mark on
/// it, its runners in `ink`.
fn sled(p: &mut Painter, at: [f32; 2], w: f32, player: usize, k: f32, ink: [f32; 4]) {
    let col = TINTS[player % PLAYERS];
    p.line(
        [at[0] - w * 0.5, at[1]],
        [at[0] + w * 0.5, at[1]],
        w * 0.16,
        1.0,
        tint(col, k),
    );
    for y in [-0.2, 0.2] {
        p.line(
            [at[0] - w * 0.58, at[1] + w * y],
            [at[0] + w * 0.58, at[1] + w * y],
            (w * 0.025).max(0.6),
            1.0,
            ink,
        );
    }
    emblem(p, at, w, player, grey(DARK));
}

/// Each player's row, for the board.
pub struct Row {
    pub runs: usize,
    pub best: Option<f64>,
    pub out: usize,
}

/// The board's place on the table (px): the slab's sides, top and foot, a row's height, the run below it.
struct Place {
    w: f32,
    h: f32,
    left: f32,
    right: f32,
    top: f32,
    row_h: f32,
    bottom: f32,
    ice: f32,
}

impl Place {
    fn new(size: [f32; 2]) -> Place {
        let [w, h] = size;
        let top = h * 0.07;
        let row_h = h * 0.145;
        Place {
            w,
            h,
            left: w * 0.05,
            right: w * 0.95,
            top,
            row_h,
            bottom: top + row_h * PLAYERS as f32 + h * 0.03,
            ice: h * 0.82,
        }
    }
}

/// Brushed-out light, on the slab's dark sand.
const LIGHT: f32 = 0.93;

/// The slab: dark sand heaped on the glass beside the run, its edges ragged where the brush left them,
/// the two stakes it stands on.
fn slab(p: &mut Painter, at: &Place) {
    let (w, h) = (at.w, at.h);
    for x in [at.left + w * 0.12, at.right - w * 0.12] {
        p.line(
            [x, at.bottom],
            [x, at.ice - h * 0.035],
            w * 0.014,
            1.5,
            grey(0.22),
        );
    }
    let n = 40;
    let bh = (at.bottom - at.top) / n as f32;
    for i in 0..n {
        let y = at.top + bh * (i as f32 + 0.5);
        let j = (i * 7919 % 13) as f32 / 13.0 - 0.5;
        let k = (i * 104_729 % 11) as f32 / 11.0 - 0.5;
        p.line(
            [at.left + j * w * 0.025, y],
            [at.right + k * w * 0.025, y + j * bh * 0.4],
            bh * 1.1,
            bh * 0.9,
            grey(0.17 + 0.05 * (j * k + 0.25)),
        );
    }
    // a few grains thrown off its edges
    for i in 0..24 {
        let f = i as f32 / 24.0;
        let side = if i % 2 == 0 { at.left } else { at.right };
        let y = at.top + (at.bottom - at.top) * ((f * 7.3).fract());
        let dx =
            (((i * 31) % 7) as f32 / 7.0 + 0.3) * w * 0.02 * if i % 2 == 0 { -1.0 } else { 1.0 };
        p.disc([side + dx, y], w * 0.004, 0.8, grey(0.25));
    }
}

/// The run below the board, side on: its last stretch going uphill past the finish, the lip of its bank,
/// and the snow.
fn run_below(p: &mut Painter, at: &Place) {
    let (w, h, y) = (at.w, at.h, at.ice);
    p.line(
        [-w * 0.1, y + h * 0.012],
        [w * 1.1, y - h * 0.04],
        h * 0.018,
        h * 0.01,
        grey(0.84),
    );
    p.line(
        [-w * 0.1, y + h * 0.03],
        [w * 1.1, y - h * 0.022],
        (h * 0.004).max(0.8),
        1.2,
        grey(0.3),
    );
    for k in 0..5 {
        let x = w * (0.08 + 0.22 * k as f32);
        let yy = y + h * 0.03 - (x + w * 0.1) / (w * 1.2) * h * 0.052;
        p.line(
            [x, yy],
            [x, yy - h * 0.05],
            (w * 0.007).max(0.7),
            1.0,
            grey(0.3),
        );
    }
}

/// One player's row: their toboggan, their best time written as far as `done`, a large shuttlecock for
/// each flight out, a tick a round; a row no one has ridden yet holds only their toboggan, faint in the
/// slab's sand, a little brighter for the rider waiting to go (`next`).
#[allow(clippy::too_many_arguments)] // one row's place, its player, its record and the moment it's drawn at
fn row(
    p: &mut Painter,
    at: &Place,
    i: usize,
    r: &Row,
    done: f32,
    fresh: Option<Fresh>,
    next: bool,
    b: f64,
) {
    let w = at.w;
    let y = at.top + at.h * 0.015 + at.row_h * (i as f32 + 0.5);
    let col = TINTS[i];
    let light = grey(LIGHT);
    let sw = w * 0.2;
    let sx = at.left + w * 0.14;
    if r.runs == 0 {
        let (k, ink) = if next { (0.5, 0.36) } else { (0.27, 0.25) };
        sled(p, [sx, y], sw * 0.85, i, k, grey(ink));
        return;
    }
    if fresh.is_some_and(|f| f.player == i) {
        // the newest round's row: the sand brushed thinner behind it, so the light comes up through
        let k = ((b - 0.4) / 0.4).clamp(0.0, 1.0) as f32;
        p.line(
            [at.left + w * 0.02, y],
            [at.left + (at.right - at.left - w * 0.02) * k, y],
            at.row_h * 0.42,
            at.row_h * 0.12,
            grey(0.3),
        );
    }
    sled(p, [sx, y], sw, i, 0.95, light);
    let x = at.left + w * 0.31;
    // the figures as large as the row holds: five of them, and a tick's room after
    let fig = (at.row_h * 0.6).min((at.right - w * 0.06 - x) / 3.6);
    // the newest round's time as it is written (even if it isn't the rider's best); the others' best
    let shown = match fresh {
        Some(f) if f.player == i && f.time.is_some() => f.time,
        _ => r.best,
    };
    if let Some(t) = shown {
        let text = format!("{t:.2}");
        write(p, &text, [x, y - fig * 0.5], fig, done, light);
        if fresh.is_some_and(|f| f.best && f.player == i) {
            // the best's flourish, in the rider's sand, brushed once the figures are done
            let k = ((b - 2.1) / 0.5).clamp(0.0, 1.0) as f32;
            let wide = fig * (0.8 * 4.0 + 0.32);
            if k > 0.0 {
                let y2 = y + fig * 0.68;
                p.line(
                    [x - fig * 0.1, y2],
                    [x - fig * 0.1 + wide * k, y2 - fig * 0.05 * k],
                    fig * 0.08,
                    1.2,
                    tint(col, 0.95),
                );
            }
        }
    }
    let falls = r.out.min(3);
    for k in 0..falls {
        // the newest flight out comes last, drawn as its round is kept
        let grow = if fresh.is_some_and(|f| f.player == i && f.time.is_none()) && k + 1 == falls {
            ((b - 0.6) / 0.3).clamp(0.0, 1.0) as f32
        } else {
            1.0
        };
        if grow <= 0.0 {
            continue;
        }
        // large in a row of falls only; small under the toboggan beside a time
        let (hh, at_x, at_y) = if shown.is_some() {
            let hh = fig * 0.42 * (0.6 + 0.4 * grow);
            (hh, sx - sw * 0.3 + k as f32 * fig * 0.45, y + sw * 0.12)
        } else {
            let hh = fig * 1.25 * (0.6 + 0.4 * grow);
            (hh, x + fig * 0.5 + k as f32 * fig * 1.15, y - hh * 0.5)
        };
        shuttlecock(p, [at_x, at_y], hh, light);
    }
    for k in 0..r.runs.min(8) {
        let tx = at.right - w * 0.03 - k as f32 * w * 0.016;
        p.line(
            [tx, y + fig * 0.62],
            [tx - w * 0.005, y + fig * 0.9],
            0.9,
            0.8,
            tint(col, 0.9),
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

/// The next rider: whose turn, and the hands the phone (or a finger) gives now.
#[derive(Clone, Copy)]
pub struct Waiting {
    pub player: usize,
    pub hands: Hands,
}

/// The board, `b` s after it came: a slab of dark sand by the run, each player's row brushed out of it
/// (the newest written as the hand goes), and on the run below it the next rider stepping up to go.
pub fn draw(
    p: &mut Painter,
    size: [f32; 2],
    rows: &[Row; PLAYERS],
    fresh: Option<Fresh>,
    waiting: Waiting,
    b: f64,
) {
    let at = Place::new(size);
    run_below(p, &at);
    slab(p, &at);
    let done = ((b - 0.6) / 1.4).clamp(0.0, 1.0) as f32;
    for (i, r) in rows.iter().enumerate() {
        let d = if fresh.is_some_and(|f| f.player == i) {
            done
        } else {
            1.0
        };
        row(p, &at, i, r, d, fresh, waiting.player == i, b);
    }
    rider(p, &at, waiting, b);
}

/// When the next rider has stepped up, carrying their toboggan in from the left (s into the board).
pub const STEPPED_UP: f64 = 2.2;

/// The next rider on the run below the board: they walk in carrying their toboggan, set it down at the
/// line and stand behind it with their hands on it, crouching and leaning as the phone (or the finger)
/// does, and now and then rocking it, ready.
fn rider(p: &mut Painter, at: &Place, wt: Waiting, b: f64) {
    let (w, h) = (at.w, at.h);
    let walk = ((b - 0.6) / (STEPPED_UP - 0.6)).clamp(0.0, 1.0) as f32;
    let walking = walk < 1.0;
    let a = wt.hands.lean.abs().max(wt.hands.rake).min(1.0) as f32;
    let ready = ((b * 1.1).sin().max(0.0).powi(6)) as f32 * 0.5;
    let push = if walking { 0.0 } else { a.max(ready) };
    let lean = if walking { 0.0 } else { wt.hands.lean as f32 };
    let sw = w * 0.3;
    let home = w * 0.42;
    let ease = walk * walk * (3.0 - 2.0 * walk);
    let cx = -w * 0.25 + (home + w * 0.25) * ease + push * sw * 0.08 + lean * sw * 0.05;
    let ground = |x: f32| at.ice + h * 0.03 - (x + w * 0.1) / (w * 1.2) * h * 0.052;
    let y = ground(cx) - sw * 0.12;
    let stride = if walking {
        ((b * 9.0).sin() as f32) * sw * 0.1
    } else {
        0.0
    };
    // carried: the toboggan held up at the hip; set down: on the ice
    let carry = if walking { sw * 0.3 } else { 0.0 };
    sled(p, [cx, y - carry], sw, wt.player, 0.85, grey(DARK));
    let ink = grey(DARK);
    let bend = if walking { 0.02 } else { 0.12 + 0.2 * push };
    let foot = [cx - sw * 0.78, ground(cx - sw * 0.78)];
    let hip = [
        cx - sw * 0.74 + push * sw * 0.04,
        y - sw * (0.42 - bend * 0.4),
    ];
    let sh = [
        hip[0] + sw * (0.12 + bend * 0.6) - if walking { sw * 0.08 } else { 0.0 },
        hip[1] - sw * (0.26 - bend * 0.5) + lean * sw * 0.02,
    ];
    let r = (sw * 0.045).max(0.8);
    p.line([foot[0] + stride, foot[1]], hip, r * 1.1, 1.0, ink);
    p.line(
        [foot[0] - sw * 0.08 - stride, foot[1]],
        hip,
        r * 1.1,
        1.0,
        ink,
    );
    p.line(hip, sh, r * 1.8, 1.0, ink);
    let hand = if walking {
        [cx - sw * 0.5, y - carry]
    } else {
        [cx - sw * 0.5, y - sw * 0.05]
    };
    p.line(sh, hand, r * 0.8, 1.0, ink);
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
