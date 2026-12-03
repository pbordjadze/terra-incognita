//! The program's frame: what it writes into the display file each time round its loop (25 times a
//! second, every other television frame, as many games did). First every pixel's wanted colour: the
//! dawn sky in dithered bands with the sun on the horizon, then the field from a low angle, each screen
//! column read near to far (`view::ray`), the tops of salt and pools bright, the faces turned from the
//! sky (terraces' risers, chimneys' flanks) not, and the pale plain beyond. Then cell by cell, each
//! given the two colours most of its pixels want (`Screen::paint_cell`); then the moving figures drawn
//! over in ink, which turns each cell they touch to their colour: the clash, kept.

use crate::brine::{at, Field, PLAIN as UNTOUCHED, RUST};
use crate::colour::{self, Kind, B, BLACK, BLUE, MAGENTA, PLAIN, RED, WHITE, YELLOW};
use crate::guide::Guide;
use crate::screen::{Screen, H, W};
use crate::sprites::{Caravan, Sprite, GUIDE};
use crate::view;

/// The horizon (the Spectrum's pixel row) and the sun on it.
pub const HORIZON: usize = view::HORIZON as usize;
pub const SUN: [f32; 2] = [206.0, 48.0];
const SUN_R: f32 = 11.0;
/// Brine shallower than this shows the salt under it.
const WET: f32 = 0.05;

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

/// The salt plain round the dome, pale, its polygons' ridges in dashed lines that open out toward you.
fn plain(x: usize, y: usize) -> u8 {
    let r = y.saturating_sub(HORIZON);
    let k = ((2.0 * r as f32 + 0.25).sqrt() - 0.5) as usize;
    let ridge = r > 0 && k * (k + 1) / 2 == r;
    let gap = 6 + 2 * k;
    if ridge && (x + k * 7) % gap < gap / 2 + 1 {
        YELLOW
    } else {
        PLAIN
    }
}

/// A bubble's burst, drawn for a moment: where on the screen, and how long it has left (s).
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
    pixels: Vec<u8>,
    wanted: [u8; 64],
}

impl Default for Program {
    fn default() -> Self {
        Program::new()
    }
}

/// What a cell of the field shows from above: its kind, its age, and the height of its top.
fn look(f: &Field, gx: usize, j: usize) -> (Option<(Kind, f32)>, f32) {
    let i = at(gx, j);
    let (h, w) = (f.height[i], f.brine[i]);
    if w > WET {
        (Some((Kind::Brine, f.t - f.welled[i])), h + w)
    } else if f.born[i] == UNTOUCHED {
        (None, h)
    } else {
        (Some((Kind::Salt, f.t - f.born[i])), h)
    }
}

impl Program {
    pub fn new() -> Program {
        Program {
            pixels: vec![0; W * H],
            wanted: [0; 64],
        }
    }

    /// One screen column of the field, near to far, each sample filling the rows it shows above
    /// what nearer ones hid.
    fn column(&mut self, f: &Field, sx: usize) {
        let rust = f.on[RUST];
        let mut floor = H as f32;
        let mut last_z = 1.0;
        for s in view::ray(sx as f32 + 0.5) {
            let (what, top) = match view::on_grid(s.gx, s.j) {
                Some((gx, j)) => look(f, gx, j),
                None => (None, 0.0),
            };
            let y_top = view::row(top, s.z).max(view::HORIZON);
            if y_top < floor {
                // rows below where this top would stand one sample nearer are its face
                let y_face = view::row(top, last_z).clamp(y_top, floor);
                let (a, b) = (y_top.ceil() as usize, floor.ceil().min(H as f32) as usize);
                for y in a..b {
                    let c = match what {
                        Some((kind, age)) => {
                            let c = colour::wanted(kind, age, sx, y, rust);
                            if (y as f32) >= y_face && kind == Kind::Salt {
                                colour::dim(c)
                            } else {
                                c
                            }
                        }
                        None => plain(sx, y),
                    };
                    self.pixels[y * W + sx] = c;
                }
                floor = y_top;
            }
            last_z = s.z;
        }
        for y in HORIZON..(floor.ceil() as usize).min(H) {
            self.pixels[y * W + sx] = plain(sx, y);
        }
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
        for y in 0..HORIZON {
            for x in 0..W {
                self.pixels[y * W + x] = sky(x, y);
            }
        }
        for sx in 0..W {
            self.column(f, sx);
        }
        let boiling = boiling_cells(f);
        for cy in 0..H / 8 {
            for cx in 0..W / 8 {
                for k in 0..64 {
                    self.wanted[k] = self.pixels[(cy * 8 + k / 8) * W + cx * 8 + k % 8];
                }
                let flash = boiling.contains(&(cx, cy));
                s.paint_cell(cx, cy, &self.wanted, flash);
            }
        }
        figures(s, f, caravan, guide, splashes);
    }
}

/// The figures over the picture, in ink: the geyser's drops, bubbles bursting, the caravan, the guide.
fn figures(s: &mut Screen, f: &Field, caravan: &Caravan, guide: &Guide, splashes: &[Splash]) {
    // the geyser's drops in flight: white foam going up (green over the pale plain), green brine
    // coming down, two pixels square
    for d in &f.drops {
        let p = view::screen(d.gx, d.j, d.h);
        let (x, y) = (p[0].round() as i32, p[1].round() as i32);
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let ink = if d.vh > 0.0 {
                spray(s, x + dx, y + dy)
            } else {
                colour::GREEN
            };
            s.plot(x + dx, y + dy, ink);
        }
    }
    for p in splashes {
        let (x, y) = (p.x.round() as i32, p.y.round() as i32);
        let ring: &[(i32, i32)] = if p.big { &SPLASH_BIG } else { &SPLASH };
        for (dx, dy) in ring {
            let ink = spray(s, x + dx, y + dy);
            s.plot(x + dx, y + dy, ink);
        }
    }
    for (x, sp) in caravan.figures() {
        draw(s, sp, x, HORIZON as i32 - sp.h() as i32, false, BLACK);
    }
    let feet = guide.feet(f);
    let g = &GUIDE[guide.frame & 1];
    let gx = feet[0].round() as i32 - 4;
    let fy = feet[1].round() as i32;
    let ink = contrast(s, gx + 4, fy - 8);
    draw(s, g, gx, fy - g.h() as i32, guide.facing_left, ink);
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

/// The spray's ink: white, or green over the pale plain and white salt where white would not show.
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

/// The cells over a spring near the boil (they FLASH).
fn boiling_cells(f: &Field) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for v in f.vents.iter().filter(|v| v.alive && v.heat > 0.6) {
        let m = crate::vent::mouth(f, v);
        let (cx, cy) = ((m[0] / 8.0) as i32, (m[1] / 8.0) as i32);
        for (dx, dy) in [(0i32, 0i32), (0, -1), (-1, 0), (1, 0)] {
            let (x, y) = (cx + dx, cy + dy);
            if (0..32).contains(&x) && ((HORIZON / 8) as i32..24).contains(&y) {
                out.push((x as usize, y as usize));
            }
        }
    }
    out
}

/// The screen point a finger is on, read back into the field: the cell that shows there (near to far,
/// as `Program::column` draws it), or None off the field.
pub fn pick(f: &Field, sx: f32, sy: f32) -> Option<(f32, f32)> {
    let mut floor = H as f32;
    for s in view::ray(sx.clamp(0.0, W as f32 - 1.0)) {
        let top = match view::on_grid(s.gx, s.j) {
            Some((gx, j)) => look(f, gx, j).1,
            None => 0.0,
        };
        let y_top = view::row(top, s.z);
        if y_top < floor {
            if sy >= y_top - 0.5 && sy < floor + 0.5 {
                return view::on_grid(s.gx, s.j).map(|_| (s.gx, s.j));
            }
            floor = y_top;
        }
    }
    None
}
