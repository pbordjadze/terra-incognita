//! The program's frame: what it writes into the display file each time round its loop (25 times a
//! second, every other television frame, as many games did). First every pixel's wanted colour: the
//! dawn sky in dithered bands with the sun on the horizon, then the field from low down, each screen
//! column read near to far (`view::ray`): each pool one solid colour (its brine's mean age), the salt of
//! rims and chimneys white on top and yellow on the faces turned toward you, and the pale plain beyond. Then cell by cell, each
//! given the two colours most of its pixels want (`Screen::paint_cell`); then the moving figures drawn
//! over in ink, which turns each cell they touch to their colour: the clash, kept.

use crate::brine::{at, Field, RUST};
use crate::colour::{self, Kind, B, BLACK, BLUE, MAGENTA, PLAIN, RED, WHITE, YELLOW};
use crate::guide::Guide;
use crate::land::{self, POOLS};
use crate::screen::{Screen, H, W};
use crate::sprites::{Caravan, Sprite, GUIDE};
use crate::view::{self, GW};

/// The horizon (the Spectrum's pixel row) and the sun on it.
pub const HORIZON: usize = view::HORIZON as usize;
pub const SUN: [f32; 2] = [200.0, view::HORIZON];
const SUN_R: f32 = 14.0;
/// Brine shallower than this shows the salt under it.
const WET: f32 = 0.05;

/// The dawn, from black overhead through blue, magenta and red to yellow at the horizon: each band
/// dithered into the next.
const SKY: [u8; 5] = [BLACK, BLUE, MAGENTA, RED | B, YELLOW | B];

/// A 4×4 ordered dither's threshold (0..1) at (x, y).
fn bayer(x: usize, y: usize) -> f32 {
    const M: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    (M[(y & 3) * 4 + (x & 3)] as f32 + 0.5) / 16.0
}

fn sky(x: usize, y: usize) -> u8 {
    let dx = x as f32 - SUN[0];
    let dy = y as f32 + 0.5 - SUN[1];
    if dx * dx + dy * dy < SUN_R * SUN_R {
        return WHITE | B;
    }
    // the night's share of the sky first, then the bands closing up toward the horizon
    let p = (y as f32 / HORIZON as f32).powf(1.6) * 4.6;
    let k = (p as usize).min(SKY.len() - 1);
    if k + 1 >= SKY.len() {
        return SKY[k];
    }
    if k == 0 && star(x, y) {
        return WHITE;
    }
    if bayer(x, y) < p.fract() {
        SKY[k + 1]
    } else {
        SKY[k]
    }
}

/// The last stars, in the black at the top.
fn star(x: usize, y: usize) -> bool {
    let h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    (h ^ (h >> 13)).wrapping_mul(0x2C1B_3C6D) >> 24 == 7 && y < HORIZON / 3
}

/// The salt plain beyond the pools, pale, its polygons' ridges in dashed lines that open out toward you.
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
    /// Each pool's brine age as its springs give it (negative: no spring reaches it).
    aged: Vec<f32>,
}

impl Default for Program {
    fn default() -> Self {
        Program::new()
    }
}

/// Seconds of age a cell further from a spring, and how fast a new spring's brine reaches outward
/// (cells a second): so round each spring the rings step green, yellow, ochre, red, and a new one's
/// rings spread out over about ten seconds.
const AGE_PER_CELL: f32 = 6.0;
const REACH: f32 = 2.0;
/// The age (s) where a spring's rings end, at the red.
const RINGS: f32 = 128.0;

/// The age of brine at `c` from the nearest spring whose brine has reached it, or none.
fn radial(f: &Field, c: (f32, f32)) -> Option<f32> {
    f.vents
        .iter()
        .filter(|v| v.alive)
        .filter_map(|v| {
            let d = (v.gx as f32 + 0.5 - c.0).hypot(v.j as f32 + 0.5 - c.1);
            // past the red ring a spring's brine has no say: the pool is as old as its place
            let age = d * AGE_PER_CELL;
            (d <= v.age * REACH + 1.5 && age < RINGS).then_some(age)
        })
        .min_by(f32::total_cmp)
}

/// The salt's age a dry crust at `c` shows: white near a spring, older outward, as the brine's rings.
fn crust(f: &Field, c: (f32, f32), dead: f32) -> f32 {
    radial(f, c).map_or(dead, |a| (a * 4.4).min(dead))
}

/// What a cell shows from above: its kind, its age (as its colour has it), and the height of its top.
/// `w` is a cell's width on the screen there: too small to show a rim, the rim takes its pool's colour.
fn look(f: &Field, pools: &[f32], gx: f32, j: f32, w: f32) -> (Kind, f32, f32) {
    let Some((gx, j)) = view::on_grid(gx, j) else {
        // the far terraces, as they were laid, coloured by the springs' reach
        let g = land::ground(gx.floor() as i32, j.floor() as i32, f.seed);
        let top = g.height + g.brine;
        return if g.mound {
            (Kind::Chimney, 400.0, top)
        } else if g.brine > 0.0 || (g.rim && w < 1.1) {
            (Kind::Brine, radial(f, g.centre).unwrap_or(g.brine_age), top)
        } else if g.rim {
            (Kind::Salt, g.salt_age, top)
        } else {
            (Kind::Salt, crust(f, g.centre, g.salt_age), top)
        };
    };
    let i = at(gx, j);
    let (h, wet, g) = (f.height[i], f.brine[i], &f.ground[i]);
    if g.mound {
        return (Kind::Chimney, 400.0, h);
    }
    if wet > WET {
        // a pool is one colour: as old as the nearest spring reaching it makes it, or dead
        let p = pools[g.pool as usize];
        let age = if p >= 0.0 { p } else { g.brine_age };
        (Kind::Brine, age, h + wet)
    } else if h < g.height + 0.6 {
        // the salt as it was laid: rims white, dry floors by the springs' reach
        let age = if g.rim {
            (f.t - f.born[i]).min(g.salt_age + 40.0)
        } else {
            crust(f, g.centre, g.salt_age)
        };
        (Kind::Salt, age, h)
    } else {
        // built up (a chimney): it ages on its own; its flank away from the sun (right) in shade
        let right = f.height[at((gx + 1).min(GW - 1), j)];
        let kind = if right - h > 0.25 {
            Kind::Shade
        } else {
            Kind::Chimney
        };
        (kind, f.t - f.born[i], h)
    }
}

impl Program {
    pub fn new() -> Program {
        Program {
            pixels: vec![0; W * H],
            wanted: [0; 64],
            aged: vec![-1.0; POOLS],
        }
    }

    /// Each pool's age from the springs reaching it, -1 where none does.
    fn pools(&mut self, f: &Field) {
        self.aged.fill(f32::NAN);
        for g in &f.ground {
            let p = g.pool as usize;
            if self.aged[p].is_nan() {
                self.aged[p] = radial(f, g.centre).unwrap_or(-1.0);
            }
        }
    }

    /// One screen column of the field, near to far, each sample filling the rows it shows above
    /// what nearer ones hid; the rows of its top seen from the sample before are its near face.
    fn column(&mut self, f: &Field, sx: usize) {
        let rust = f.on[RUST];
        let mut floor = H as f32;
        let mut last: Option<view::Sample> = None;
        let mut top_row = H;
        for s in view::ray(sx as f32 + 0.5) {
            let (kind, age, top) = look(f, &self.aged, s.gx, s.j, s.w);
            let y_top = view::row(top, &s).max(view::HORIZON);
            if y_top < floor {
                let y_face = last.map_or(floor, |l| view::row(top, &l).clamp(y_top, floor));
                let (a, b) = (y_top.ceil() as usize, floor.ceil().min(H as f32) as usize);
                let c = match kind {
                    Kind::Shade => colour::shade(colour::wanted(Kind::Chimney, age, rust)),
                    _ => colour::wanted(kind, age, rust),
                };
                for y in a..b {
                    self.pixels[y * W + sx] = if (y as f32) >= y_face && kind == Kind::Salt {
                        colour::face(c)
                    } else {
                        c
                    };
                }
                floor = y_top;
                top_row = a;
            }
            last = Some(s);
        }
        for y in HORIZON..top_row.min(H) {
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
        self.pools(f);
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
            if (0..32).contains(&x) && ((HORIZON / 8) as i32..(H / 8) as i32).contains(&y) {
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
            Some((gx, j)) => f.top(gx, j),
            None => 0.0,
        };
        let y_top = view::row(top, &s);
        if y_top < floor {
            if sy >= y_top - 0.5 && sy < floor + 0.5 {
                return view::on_grid(s.gx, s.j).map(|_| (s.gx, s.j));
            }
            floor = y_top;
        }
    }
    None
}
