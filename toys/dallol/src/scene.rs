//! The program's frame: what it writes into the display file each time round its loop (25 times a
//! second, every other television frame, as many games did). Cell by cell: the dawn sky in dithered
//! bands, the sun on the horizon, the salt plain, then the section through the dome, each cell given
//! the two colours most of its pixels want (`Screen::paint_cell`); then the moving figures drawn over
//! in ink, which turns each cell they touch to their colour: the clash, kept.

use crate::brine::{at, Field, AIR, GAS, TOP};
use crate::colour::{self, B, BLACK, BLUE, MAGENTA, PLAIN, RED, WHITE, YELLOW};
use crate::guide::Guide;
use crate::screen::{Screen, H, W};
use crate::sprites::{Caravan, Sprite, GUIDE};

/// The horizon (the Spectrum's pixel row) and the sun on it.
pub const HORIZON: usize = 48;
pub const SUN: [f32; 2] = [206.0, 48.0];
const SUN_R: f32 = 11.0;

/// The dawn: from black overhead through blue, magenta and red to yellow at the horizon, a pair of
/// colours a character row and how far into the second it has come at its top and bottom.
const SKY: [(u8, u8, f32, f32); 6] = [
    (BLACK, BLUE, 0.1, 0.7),
    (BLUE, MAGENTA, 0.1, 0.6),
    (MAGENTA, RED, 0.1, 0.6),
    (RED | B, YELLOW | B, 0.1, 0.5),
    (RED | B, YELLOW | B, 0.6, 1.0),
    (YELLOW | B, YELLOW | B, 0.0, 0.0),
];

/// A 4×4 ordered dither's threshold (0..1) at (x, y).
fn bayer(x: usize, y: usize) -> f32 {
    const M: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    (M[(y & 3) * 4 + (x & 3)] as f32 + 0.5) / 16.0
}

fn sky(x: usize, y: usize) -> u8 {
    let (a, b, t0, t1) = SKY[(y / 8).min(5)];
    let k = (y % 8) as f32 / 7.0;
    let t = t0 + (t1 - t0) * k;
    let dx = x as f32 - SUN[0];
    let dy = y as f32 + 0.5 - SUN[1];
    if dx * dx + dy * dy < SUN_R * SUN_R {
        return WHITE | B;
    }
    if bayer(x, y) < t {
        b
    } else {
        a
    }
}

/// The salt flat round the dome, pale, its polygons' ridges in dashed lines that open out toward you.
fn plain(x: usize, y: usize) -> u8 {
    let r = y.saturating_sub(HORIZON);
    // the ridges' rows, closer together toward the horizon, their dashes longer toward you
    let k = ((2.0 * r as f32 + 0.25).sqrt() - 0.5) as usize;
    let ridge = r > 0 && k * (k + 1) / 2 == r;
    let gap = 6 + 2 * k;
    if ridge && (x + k * 7) % gap < gap / 2 + 1 {
        YELLOW
    } else {
        PLAIN
    }
}

/// What one pixel of the section wants.
fn section(f: &Field, x: usize, y: usize) -> u8 {
    let i = at(x, y - TOP);
    match f.cells[i] {
        AIR | GAS => plain(x, y),
        c => colour::wanted(c, f.t - f.born[i], x, y, f.on[crate::brine::RUST]),
    }
}

/// A bubble's burst, drawn for a moment: where, and how long it has left (s).
#[derive(Clone, Copy)]
pub struct Splash {
    pub x: f32,
    pub y: f32,
    pub big: bool,
    pub left: f32,
}

/// The burst's drawing: a ring of spray, a bigger one for a big bubble.
const SPLASH: [(i32, i32); 6] = [(-1, -1), (1, -1), (0, -2), (-2, 0), (2, 0), (0, -1)];
const SPLASH_BIG: [(i32, i32); 8] = [
    (-2, -2),
    (2, -2),
    (0, -4),
    (-3, 0),
    (3, 0),
    (-1, -3),
    (1, -3),
    (0, -1),
];

pub struct Program {
    wanted: [u8; 64],
}

impl Default for Program {
    fn default() -> Self {
        Program::new()
    }
}

impl Program {
    pub fn new() -> Program {
        Program { wanted: [0; 64] }
    }

    /// One time round the loop: the whole screen from the field and the figures.
    pub fn frame(
        &mut self,
        s: &mut Screen,
        f: &Field,
        caravan: &Caravan,
        guide: &Guide,
        splashes: &[Splash],
    ) {
        let boiling = boiling_cells(f);
        for cy in 0..H / 8 {
            for cx in 0..W / 8 {
                for k in 0..64 {
                    let (x, y) = (cx * 8 + k % 8, cy * 8 + k / 8);
                    self.wanted[k] = if y < HORIZON {
                        sky(x, y)
                    } else if y < TOP {
                        plain(x, y)
                    } else {
                        section(f, x, y)
                    };
                }
                let flash = boiling.iter().any(|&(bx, by)| bx == cx && by == cy);
                s.paint_cell(cx, cy, &self.wanted, flash);
            }
        }
        // the geyser's drops in flight, plotted in green ink wherever they are, two pixels long
        for d in &f.drops {
            let (x, y) = (d.x.round() as i32, TOP as i32 + d.y.round() as i32);
            s.plot(x, y, colour::GREEN);
            s.plot(x, y + d.vy.signum() as i32, colour::GREEN);
        }
        // bubbles bursting: a ring of white spray for a moment
        for p in splashes {
            let (x, y) = (p.x.round() as i32, TOP as i32 + p.y.round() as i32);
            let ring: &[(i32, i32)] = if p.big { &SPLASH_BIG } else { &SPLASH };
            for (dx, dy) in ring {
                let ink = spray(s, x + dx, y + dy);
                s.plot(x + dx, y + dy, ink);
            }
        }
        for (x, sp) in caravan.figures() {
            draw(s, sp, x, HORIZON as i32 - sp.h() as i32, false, BLACK);
        }
        let feet = (TOP + guide.feet(f)) as i32;
        let g = &GUIDE[guide.frame & 1];
        let gx = guide.x as i32 - 4;
        let ink = contrast(s, gx + 4, feet - 8);
        draw(s, g, gx, feet - g.h() as i32, guide.facing_left, ink);
    }
}

/// The guide's ink: black on a bright cell, white on a dark one (as a program picked its sprite's ink).
fn contrast(s: &Screen, x: i32, y: i32) -> u8 {
    let (cx, cy) = (
        (x.clamp(0, W as i32 - 1) / 8) as usize,
        (y.clamp(0, H as i32 - 1) / 8) as usize,
    );
    let paper = (s.attr_at(cx, cy) >> 3) & 7;
    if matches!(paper, WHITE | YELLOW | colour::CYAN | colour::GREEN) {
        BLACK
    } else {
        WHITE
    }
}

/// The spray's ink: white, or green over the pale plain where white would not show.
fn spray(s: &Screen, x: i32, y: i32) -> u8 {
    let (cx, cy) = (
        (x.clamp(0, W as i32 - 1) / 8) as usize,
        (y.clamp(0, H as i32 - 1) / 8) as usize,
    );
    if (s.attr_at(cx, cy) >> 3) & 7 == WHITE {
        colour::GREEN
    } else {
        WHITE
    }
}

fn draw(s: &mut Screen, sp: &Sprite, x: i32, y: i32, flip: bool, ink: u8) {
    sp.each(flip, |dx, dy| s.plot(x + dx, y + dy, ink));
}

/// The cells over a spring at the boil (they FLASH).
fn boiling_cells(f: &Field) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for v in f.vents.iter().filter(|v| v.alive && v.heat > 0.6) {
        let cx = v.x / 8;
        let cy = (TOP + v.level) / 8;
        for (dx, dy) in [(0i32, 0i32), (0, -1), (-1, 0), (1, 0)] {
            let (x, y) = (cx as i32 + dx, cy as i32 + dy);
            if (0..32).contains(&x) && ((TOP / 8) as i32..24).contains(&y) {
                out.push((x as usize, y as usize));
            }
        }
    }
    out
}
