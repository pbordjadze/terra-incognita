//! The picture the page is to show, at mosaic resolution, before it is written as teletext (`encode.rs`):
//! a cross-section of the plateau at Finse, the sky and Hardangerjøkulen's ice cap above, the snowpack, its
//! loose crystals at the bottom where the lemmings run, the ground; and below it the years as a bar chart.
//! Each block says the colour it wants and how much it matters (a lemming more than the sky).

use crate::encode::{want, W};
use crate::life::{Flight, Life, BAND, ROCK};
use crate::teletext::{BLACK, BLUE, CYAN, GREEN, MAGENTA, RED, WHITE, YELLOW};
use crate::years::{Years, YEARS};

/// The page's rows and where its parts are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub rows: usize,
    pub scene0: usize,
    pub scene_rows: usize,
    pub chart0: usize,
}

/// The chart's rows (mosaic bars).
pub const CHART_ROWS: usize = 3;
/// The block where the chart's first winter stands; one block a winter.
pub const CHART_X: usize = 4;

impl Layout {
    pub fn new(rows: usize) -> Layout {
        let rows = rows.max(18);
        // header, the title's two rows; at the foot the chart, its years, the numbers and the links
        let scene0 = 3;
        let chart0 = rows - 3 - CHART_ROWS;
        Layout {
            rows,
            scene0,
            scene_rows: chart0 - scene0,
            chart0,
        }
    }

    /// Scene heights in blocks: (top, the far horizon, the ground's top, the full snow's top).
    pub fn heights(&self) -> Geo {
        let top = (self.scene0 * 3) as f32;
        let h = (self.scene_rows * 3) as f32;
        let ground = top + h - (h * 0.10).max(3.0).round();
        Geo {
            top,
            horizon: (top + h * 0.25).round(),
            ground,
            full: (top + h * 0.25).round(),
            band: ((h * 0.50).round() as usize).clamp(8, BAND),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Geo {
    pub top: f32,
    pub horizon: f32,
    pub ground: f32,
    pub full: f32,
    /// blocks of the snowpack, from the ground up, that hold the runs (the loose crystals)
    pub band: usize,
}

impl Geo {
    /// The snow's surface (a block row) at depth `depth` (0..1).
    pub fn surface(&self, depth: f32) -> f32 {
        (self.ground - depth * (self.ground - self.full)).round()
    }
}

/// What the scene needs to know this moment.
pub struct Moment {
    pub depth: f32,
    pub iced: bool,
    /// the winter the page is at (index from FIRST) and how far it is through its season
    pub winter: usize,
    pub sun: f32,
    /// how far the clouds have drifted (blocks)
    pub drift: f32,
}

pub struct Canvas<'a> {
    pub px: &'a mut [u8],
    pub rows: usize,
}

impl Canvas<'_> {
    fn set(&mut self, x: i32, y: i32, colour: u8, grain: bool, weight: u8) {
        if x < 0 || y < 0 || x >= W as i32 || y >= (self.rows * 3) as i32 {
            return;
        }
        self.px[y as usize * W + x as usize] = want(colour, grain, weight);
    }
}

/// Paints the plateau: sky, ice cap, the far plain, the snowpack and its runs, the ground.
pub fn paint_land(c: &mut Canvas, l: &Layout, life: &Life, m: &Moment) {
    let g = l.heights();
    let surface = g.surface(m.depth);
    let bottom = (l.chart0 * 3) as i32;
    for y in g.top as i32..bottom {
        for x in 0..W as i32 {
            let (colour, grain, weight) = land_at(x, y, &g, surface, life, m);
            c.set(x, y, colour, grain, weight);
        }
    }
    // the rock the owl sits on, standing out of the snow
    let r = ROCK as i32;
    for dx in -3i32..=2 {
        let h = if dx.abs() <= 1 { 2 } else { 1 };
        for k in 0..h {
            c.set(
                r + dx,
                (surface + drifts(ROCK, m.depth)) as i32 - 1 - k,
                BLACK,
                false,
                4,
            );
        }
    }
}

/// What the land shows at block (`x`, `y`): the sky and the ice cap above the snow, the snow's surface or
/// the summer's tundra, the snowpack, the ground.
fn land_at(x: i32, y: i32, g: &Geo, surface: f32, life: &Life, m: &Moment) -> (u8, bool, u8) {
    let (xf, yf) = (x as f32, y as f32);
    let top_snow = surface + drifts(xf, m.depth);
    if yf < g.horizon.min(top_snow) {
        sky_at(xf, yf, g, m)
    } else if yf < top_snow.max(g.horizon) && yf < g.ground {
        if m.depth > 0.05 || yf < g.horizon + 1.0 {
            (WHITE, false, 1)
        } else {
            tundra(xf, yf, g)
        }
    } else if yf < g.ground {
        snowpack(life, xf, g.ground - 1.0 - yf, g.band)
    } else if yf < g.ground + 1.0 {
        (GREEN, false, 2)
    } else if hash(x, y) < 0.10 {
        (RED, true, 1)
    } else {
        (BLACK, false, 1)
    }
}

/// The sky at a block: the ice cap standing into it, the sun, the clouds.
fn sky_at(xf: f32, yf: f32, g: &Geo, m: &Moment) -> (u8, bool, u8) {
    let dome = cap(xf, g);
    if yf >= dome {
        let shade = xf < 44.0 && yf > dome + 1.0 || yf > g.horizon - 2.0;
        (if shade { CYAN } else { WHITE }, false, 2)
    } else if sun(xf, yf, g, m.sun) {
        (YELLOW, false, 3)
    } else if cloud(xf, yf, g, m.drift) {
        (WHITE, false, 1)
    } else {
        (BLUE, false, 1)
    }
}

/// The plateau behind in summer, in bands as a page artist layered a landscape: the far fells pale, the
/// ice cap's meltwater lake, nearer ridges green with a dark edge, the near heath with its flowers.
fn tundra(x: f32, y: f32, g: &Geo) -> (u8, bool, u8) {
    let span = (g.ground - g.horizon).max(1.0);
    let ridge = |k: f32, a: f32, f: f32| g.horizon + span * k + a * (x * f + k * 7.0).sin();
    if y < ridge(0.10, 1.5, 0.11) {
        return (CYAN, false, 1);
    }
    if y < g.horizon + span * 0.16 {
        return (BLUE, false, 1);
    }
    let edges = [
        ridge(0.30, 2.0, 0.09),
        ridge(0.52, 2.5, 0.07),
        ridge(0.74, 3.0, 0.05),
    ];
    for e in edges {
        if (y - e).abs() < 0.6 {
            return (BLACK, false, 2);
        }
    }
    if y < edges[0] {
        return (WHITE, hash(x as i32, y as i32) < 0.5, 1);
    }
    let near = y > edges[2];
    if near && hash(x as i32, y as i32) < 0.06 {
        return (MAGENTA, false, 2);
    }
    (GREEN, false, 1)
}

/// The wind's drifts on the snow's surface: blocks below the level surface (negative: a drift standing up).
pub fn drifts(x: f32, depth: f32) -> f32 {
    if depth < 0.05 {
        return 0.0;
    }
    ((1.3 * (x * 0.21).sin() + 0.8 * (x * 0.07 + 1.0).sin()) * depth.min(1.0)).round()
}

/// The ice cap's top edge at column `x` (Hardangerjøkulen, standing back on the right).
fn cap(x: f32, g: &Geo) -> f32 {
    let u = (x - 60.0) / 26.0;
    if u.abs() >= 1.0 {
        return f32::INFINITY;
    }
    // a broad ice cap, its top nearly flat (a superellipse)
    let rise = (g.horizon - g.top) * 0.30;
    g.horizon - rise * (1.0 - u * u).powf(0.45)
}

/// Three low clouds drifting east over the plateau (blocks across, wrapping).
fn cloud(x: f32, y: f32, g: &Geo, drift: f32) -> bool {
    const CLOUDS: [(f32, f32, f32); 3] = [(10.0, 0.30, 7.0), (42.0, 0.55, 5.0), (70.0, 0.18, 6.0)];
    let sky = g.horizon - g.top;
    CLOUDS.iter().any(|&(x0, h, r)| {
        let cx = (x0 + drift).rem_euclid(W as f32 + 20.0) - 10.0;
        let cy = g.top + sky * h;
        let dx = (x - cx) / r;
        let dy = (y - cy) / 1.6;
        dx * dx + dy * dy < 1.0 + 0.35 * (x * 0.9 + drift).sin()
    })
}

fn sun(x: f32, y: f32, g: &Geo, height: f32) -> bool {
    if height <= 0.0 {
        return false;
    }
    let sy = g.horizon - 2.0 - height * (g.horizon - g.top) * 0.5;
    (x - 22.0).abs() <= 1.0 && (y - sy).abs() <= 1.0
}

/// A block of the snowpack `d` blocks above the ground: the runs black, the loose crystals at the bottom
/// grainy, the ice cyan where the winter iced at the ground, the rest packed snow with its layers.
fn snowpack(life: &Life, x: f32, d: f32, band: usize) -> (u8, bool, u8) {
    let di = d as usize;
    if di < band {
        let run = life.tunnel[di][x as usize];
        if life.iced_at(x, d) {
            return (CYAN, false, 3);
        }
        if run {
            return (BLACK, false, 3);
        }
        // the depth hoar's loose cups at the bottom; above them the snow the runs are dug through
        return (WHITE, d < band as f32 * 0.4, 1);
    }
    // the packed snow above: a wind crust or two, faint
    let layer = di == band + 6 && hash(x as i32 / 3, 7) < 0.45;
    (if layer { CYAN } else { WHITE }, false, 1)
}

/// A number 0..1 for a block, the same each time.
fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B9) ^ (y as u32).wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65536.0
}

/// Paints who lives there over the land.
pub fn paint_life(c: &mut Canvas, l: &Layout, life: &Life, m: &Moment) {
    let g = l.heights();
    let surface = g.surface(m.depth);
    let snow = m.depth > 0.05;
    for h in &life.holes {
        let fade = (h.age / 9.0).min(1.0);
        let deep = (h.depth * (1.0 - fade)).min(g.ground - surface);
        for k in 0..deep.round() as i32 {
            c.set(h.x.round() as i32, surface as i32 + k, BLACK, false, 5);
        }
    }
    for n in &life.nests {
        if snow {
            c.set(n.round() as i32, g.ground as i32 - 1, GREEN, false, 4);
            c.set(n.round() as i32 + 1, g.ground as i32 - 1, GREEN, false, 4);
        }
    }
    for s in &life.stoats {
        let y = g.ground as i32 - 1 - s.d.round() as i32;
        let x = s.x.round() as i32;
        let coat = if snow { WHITE } else { RED };
        for k in 0..3 {
            c.set(x - k * s.facing as i32, y, coat, false, 12);
        }
    }
    for le in &life.lemmings {
        let y = g.ground as i32 - 1 - le.d.round() as i32;
        let x = le.x.round() as i32;
        c.set(x, y, YELLOW, false, 15);
        if le.young <= 0.0 {
            c.set(x + 1, y, YELLOW, false, 13);
        }
    }
    for o in &life.owls {
        paint_owl(c, o.x, surface - o.h, o.state, o.wing);
    }
    for s in &life.skuas {
        let x = s.x.round() as i32;
        let y = (surface - s.h).round() as i32;
        let up = (s.phase * 6.0).sin() > 0.0;
        c.set(x, y, WHITE, false, 9);
        c.set(x - 1, y - up as i32, BLACK, false, 8);
        c.set(x + 1, y - up as i32, BLACK, false, 8);
        let back = -s.vx.signum() as i32;
        c.set(x + back, y, BLACK, false, 7);
        c.set(x + 2 * back, y, BLACK, false, 7);
    }
}

/// A snowy owl: a white body two blocks wide and three tall; in flight its wings beat out to the sides.
fn paint_owl(c: &mut Canvas, x: f32, feet: f32, state: Flight, wing: f32) {
    let x = x.round() as i32;
    let y = feet.round() as i32 - 1;
    if state == Flight::Down {
        for dx in -2..=2 {
            c.set(x + dx, y + 1, BLACK, false, 6);
            c.set(x + dx, y + 2, BLACK, false, 6);
        }
        c.set(x, y + 1, WHITE, false, 12);
        c.set(x + 1, y + 1, WHITE, false, 12);
        return;
    }
    for dy in 0..3 {
        c.set(x, y - dy, WHITE, false, 12);
        c.set(x + 1, y - dy, WHITE, false, 12);
    }
    c.set(x, y - 2, YELLOW, false, 6); // an eye
    if matches!(state, Flight::Flying | Flight::Rising | Flight::Dropping) {
        let up = wing.sin() > 0.0;
        let wy = if up { y - 2 } else { y - 1 };
        for k in 1..=2 {
            c.set(x - k, wy + (k == 2 && !up) as i32, WHITE, false, 10);
            c.set(x + 1 + k, wy + (k == 2 && !up) as i32, WHITE, false, 10);
        }
    }
}

/// The chart: a bar for each winter so far (its spring's lemmings, on a log scale); the iced ones cyan,
/// the page's own winter yellow.
pub fn paint_chart(c: &mut Canvas, l: &Layout, years: &Years, now: usize) {
    let y0 = (l.chart0 * 3) as i32;
    let tall = (CHART_ROWS * 3) as f32;
    for y in y0..y0 + tall as i32 {
        for x in 0..W as i32 {
            c.set(x, y, BLACK, false, 1);
        }
    }
    for k in 0..=now.min(YEARS - 1) {
        let w = years.winters[k];
        let v = (w.spring.max(0.3) / 0.3).ln() / (120.0f32 / 0.3).ln();
        let h = (v * tall).round().clamp(1.0, tall) as i32;
        let colour = if k == now {
            YELLOW
        } else if w.iced {
            CYAN
        } else {
            GREEN
        };
        let x = (CHART_X + k) as i32;
        for j in 0..h {
            c.set(x, y0 + tall as i32 - 1 - j, colour, false, 6);
        }
    }
}
