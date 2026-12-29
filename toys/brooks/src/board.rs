//! The scene, painted once in clay before the first frame is shot: Brooks Falls seen from the platform
//! downstream, the river coming over the lip toward us. Laid as a painter in clay would lay it, back to
//! front, in presses and drags of the thumb: the overcast sky in long level smears, the far ridge, the
//! spruce of the far bank pressed in tier by tier, the slack river above the falls, the lip, the white
//! face of the falls, the churn below and the dark pool coming on toward us. The rows below are where
//! each lies (cells from the top; see `canvas.rs`).

use crate::canvas::{Canvas, Dab, Rng, NX, NY};

/// Where things lie, in cells from the top.
pub const RIDGE: f32 = 74.0;
pub const TREES: f32 = 118.0;
pub const BANK: f32 = 176.0;
/// Cells a metre at the falls.
pub const M: f32 = 44.0;
/// The slack water above the falls, from the bank to the lip.
pub const UPPER: f32 = 182.0;
/// The lip, where the water bends over, and the foot of the falls' face (1.8 m below).
pub const LIP: f32 = 238.0;
pub const FOOT: f32 = 317.0;
/// The churn at the foot, the plunge pool, and the river coming on toward the platform.
pub const CHURN: f32 = 366.0;
pub const POOL: f32 = 450.0;

pub const SKY: [f32; 3] = [0.70, 0.74, 0.78];
pub const CREAM: [f32; 3] = [0.90, 0.86, 0.76];
pub const LILAC: [f32; 3] = [0.62, 0.61, 0.73];
pub const SPRUCE: [f32; 3] = [0.08, 0.17, 0.12];
pub const NEEDLE: [f32; 3] = [0.16, 0.29, 0.18];
pub const ALDER: [f32; 3] = [0.36, 0.47, 0.22];
pub const SLACK: [f32; 3] = [0.13, 0.29, 0.30];
pub const GLINT: [f32; 3] = [0.52, 0.66, 0.66];
pub const GLASS: [f32; 3] = [0.30, 0.54, 0.46];
pub const WHITE: [f32; 3] = [0.94, 0.95, 0.93];
pub const SHADOW: [f32; 3] = [0.58, 0.68, 0.76];
pub const FOAM: [f32; 3] = [0.95, 0.92, 0.84];
pub const POOLC: [f32; 3] = [0.09, 0.30, 0.29];
pub const DEEP: [f32; 3] = [0.05, 0.17, 0.19];
pub const ROCK: [f32; 3] = [0.24, 0.21, 0.18];

/// The far ridge's top (Dumpling Mountain's shoulder, drawn by eye), in cells.
pub fn ridge(x: f32) -> f32 {
    RIDGE
        - 18.0 * (-(x - 70.0).powi(2) / 5000.0).exp()
        - 10.0 * (x * 0.031).sin()
        - 4.0 * (x * 0.11).sin()
}

/// Boulders breaking the lip, the water parting round them and closing again below: where they stand
/// and how wide they are (cells).
pub const ROCKS: [(f32, f32); 2] = [(24.0, 20.0), (204.0, 24.0)];

/// A row of level smears from `y0` to `y1`, colours chosen from `cols`.
fn level(
    c: &mut Canvas,
    rng: &mut Rng,
    y0: f32,
    y1: f32,
    cols: &[[f32; 3]],
    [len, wide]: [f32; 2],
    n: usize,
) {
    for _ in 0..n {
        let y = rng.range(y0, y1);
        let x = rng.range(-20.0, NX as f32 + 20.0);
        let col = cols[(rng.unit() * cols.len() as f32) as usize % cols.len()];
        let tint = rng.range(0.94, 1.06);
        let d = Dab::new(
            [x, y],
            [rng.range(len * 0.5, len), rng.range(wide * 0.5, wide)],
            rng.range(-0.06, 0.06),
            [col[0] * tint, col[1] * tint, col[2] * tint],
        )
        .seed(rng.unit() * 10.0);
        c.dab(&d);
    }
}

/// The ground coat: each band's own colour laid flat first, so nothing of the bare board shows.
fn ground(c: &mut Canvas) {
    for y in 0..NY {
        let yf = y as f32;
        let col = if yf < RIDGE {
            SKY
        } else if yf < BANK {
            SPRUCE
        } else if yf < LIP {
            SLACK
        } else if yf < FOOT {
            SHADOW
        } else if yf < CHURN {
            FOAM
        } else if yf < POOL {
            POOLC
        } else {
            [0.07, 0.22, 0.23]
        };
        for x in 0..NX {
            c.cells[y * NX + x] = [col[0], col[1], col[2], 0.6];
        }
    }
}

/// A finger run level across a band many times, blending what was pressed there into one buttery skin.
fn blend(c: &mut Canvas, rng: &mut Rng, y0: f32, y1: f32, n: usize) {
    for _ in 0..n {
        let y = rng.range(y0, y1);
        let x = rng.range(-10.0, NX as f32);
        let len = rng.range(20.0, 60.0);
        c.smear(
            [x, y],
            [x + len, y + rng.range(-2.0, 2.0)],
            rng.range(2.0, 4.0),
            0.45,
        );
    }
}

fn sky(c: &mut Canvas, rng: &mut Rng) {
    ground(c);
    level(c, rng, -4.0, RIDGE + 10.0, &[SKY], [50.0, 14.0], 160);
}

fn sky_light(c: &mut Canvas, rng: &mut Rng) {
    level(
        c,
        rng,
        0.0,
        RIDGE - 4.0,
        &[CREAM, LILAC, SKY],
        [40.0, 8.0],
        150,
    );
}

fn sky_skin(c: &mut Canvas, rng: &mut Rng) {
    blend(c, rng, 0.0, RIDGE - 10.0, 160);
    // the far ridge, pressed in violet-grey and smoothed along its top
    for x in (0..NX + 8).step_by(3) {
        let x = x as f32;
        let top = ridge(x);
        let d = Dab::new(
            [x, top + 22.0],
            [24.0, 5.0],
            std::f32::consts::FRAC_PI_2 + rng.range(-0.2, 0.2),
            [0.40 + rng.range(0.0, 0.04), 0.41, 0.52],
        )
        .seed(x);
        c.dab(&d);
    }
}

/// The dark of the forest under the trees, in two halves (top, then bottom: `half` 0 or 1).
fn spruce(c: &mut Canvas, rng: &mut Rng, half: usize) {
    let mid = (TREES - 12.0 + BANK + 2.0) * 0.5;
    let (y0, y1) = if half == 0 {
        (TREES - 12.0, mid + 6.0)
    } else {
        (mid - 6.0, BANK + 2.0)
    };
    level(c, rng, y0, y1, &[SPRUCE], [36.0, 10.0], 60);
}

/// One spruce of the far bank: where it stands, how tall, and each of its tiers' two presses' colour and
/// skin.
#[derive(Clone)]
pub struct Tree {
    pub x: f32,
    pub base: f32,
    pub h: f32,
    presses: [([f32; 3], f32); 20],
}

/// The spruce of row `row` (0 the back), drawn from the stream that paints them.
fn row_of_trees(rng: &mut Rng, row: usize) -> Vec<Tree> {
    let n = 26 + row * 6;
    (0..n)
        .map(|_| {
            let x = rng.range(-6.0, NX as f32 + 6.0);
            let base = TREES + 14.0 + row as f32 * 10.0 + rng.range(-4.0, 4.0);
            let h = rng.range(40.0, 70.0) - row as f32 * 6.0;
            let lit = row as f32 * 0.25 + rng.range(0.0, 0.3);
            let mut presses = [(SPRUCE, 0.0); 20];
            for p in presses.iter_mut() {
                let col = if rng.unit() < lit * 0.5 {
                    NEEDLE
                } else {
                    SPRUCE
                };
                *p = (col, rng.unit() * 9.0);
            }
            Tree {
                x,
                base,
                h,
                presses,
            }
        })
        .collect()
}

/// Every spruce of the far bank, back row first (as `trees` paints them).
pub fn all_trees() -> Vec<Tree> {
    (0..3)
        .flat_map(|row| row_of_trees(&mut Rng::new(1979 + 5 + row as u64), row))
        .collect()
}

/// Presses a spruce: a stem with tiers of downswept presses, its top `sway` cells over (the tiers below
/// less, the foot not at all), `cover` how much it hides.
pub fn press_tree(c: &mut Canvas, t: &Tree, sway: f32, cover: f32) {
    for k in 0..10 {
        let f = k as f32 / 10.0;
        let y = t.base - t.h * (1.0 - f);
        let w = 2.0 + 11.0 * f;
        let lean = sway * (1.0 - f) * (1.0 - f);
        for (j, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let (col, seed) = t.presses[k * 2 + j];
            let d = Dab::new(
                [t.x + lean + side * w * 0.5, y + 2.0],
                [w * 0.6 + 1.0, 1.6],
                side * 0.45 + lean * 0.04,
                col,
            )
            .cover(cover)
            .seed(seed);
            c.dab(&d);
        }
    }
}

/// The trees: each a stem with tiers of downswept presses, darker behind, lit in front (`row` 0 the back).
fn trees(c: &mut Canvas, rng: &mut Rng, row: usize) {
    for t in row_of_trees(rng, row) {
        press_tree(c, &t, 0.0, 1.0);
    }
}

fn alder(c: &mut Canvas, rng: &mut Rng) {
    // alder and willow along the bank, lighter and rounder
    for _ in 0..40 {
        let x = rng.range(0.0, NX as f32);
        let d = Dab::new(
            [x, BANK - rng.range(2.0, 9.0)],
            [rng.range(5.0, 11.0), rng.range(3.0, 6.0)],
            0.0,
            ALDER,
        )
        .seed(rng.unit() * 9.0);
        c.dab(&d);
    }
    level(
        c,
        rng,
        BANK - 1.0,
        BANK + 5.0,
        &[[0.44, 0.41, 0.30], [0.30, 0.35, 0.22]],
        [20.0, 3.0],
        50,
    );
}

fn water(c: &mut Canvas, rng: &mut Rng) {
    level(c, rng, UPPER - 4.0, LIP - 2.0, &[SLACK], [46.0, 6.0], 90);
    level(c, rng, UPPER, LIP - 4.0, &[GLINT, SLACK], [30.0, 1.6], 70);
    // the lip: glassy green as the water bends over, a bright line along its edge
    level(c, rng, LIP - 3.0, LIP + 3.0, &[GLASS], [30.0, 3.0], 50);
    level(
        c,
        rng,
        LIP + 1.0,
        LIP + 2.0,
        &[[0.80, 0.90, 0.86]],
        [26.0, 1.0],
        30,
    );
    level(
        c,
        rng,
        LIP + 2.0,
        FOOT + 2.0,
        &[SHADOW, [0.80, 0.86, 0.88]],
        [20.0, 6.0],
        260,
    );
}

fn face(c: &mut Canvas, rng: &mut Rng) {
    // the face: falling white, its folds blue-grey in shadow, pressed top to bottom
    for _ in 0..620 {
        let x = rng.range(-4.0, NX as f32 + 4.0);
        let y = rng.range(LIP + 4.0, FOOT + 4.0);
        let col = if rng.unit() < 0.35 { SHADOW } else { WHITE };
        let d = Dab::new(
            [x, y],
            [rng.range(8.0, 20.0), rng.range(1.8, 3.4)],
            std::f32::consts::FRAC_PI_2,
            col,
        )
        .seed(rng.unit() * 9.0);
        c.dab(&d);
    }
    for (x, w) in ROCKS {
        rock(c, x, w);
    }
}

/// A boulder sitting in the lip: the wet dark below where the water comes off it, the rounded body, its
/// dry top catching the light, and under it a short dark gap in the sheet before the water closes.
fn rock(c: &mut Canvas, x: f32, w: f32) {
    // its shadow on the sheet below, the rounded body, the wet dark where the water comes off it, and its
    // dry top catching the light
    c.dab(
        &Dab::new(
            [x + 2.0, LIP + 9.0],
            [w * 0.5, 3.5],
            0.0,
            [0.30, 0.36, 0.40],
        )
        .cover(0.6)
        .seed(x + 1.0),
    );
    c.dab(
        &Dab::new([x, LIP - 1.0], [w * 0.6, 9.0], 0.0, ROCK)
            .thick(1.8)
            .seed(x),
    );
    c.dab(
        &Dab::new(
            [x + 1.0, LIP + 4.0],
            [w * 0.52, 3.8],
            0.0,
            [0.13, 0.13, 0.12],
        )
        .thick(1.7)
        .seed(x + 2.0),
    );
    c.dab(
        &Dab::new(
            [x - 2.0, LIP - 6.0],
            [w * 0.38, 3.0],
            -0.05,
            [0.62, 0.58, 0.50],
        )
        .thick(2.0)
        .seed(x + 3.0),
    );
}

fn churn(c: &mut Canvas, rng: &mut Rng) {
    // the churn at the foot
    level(
        c,
        rng,
        FOOT - 4.0,
        CHURN,
        &[FOAM, WHITE, SHADOW],
        [16.0, 6.0],
        640,
    );
}

fn pool(c: &mut Canvas, rng: &mut Rng) {
    // the plunge pool and the river coming on, darkening toward us, foam trailing down it
    level(c, rng, CHURN - 6.0, POOL, &[POOLC], [40.0, 8.0], 200);
    level(
        c,
        rng,
        POOL - 10.0,
        NY as f32 + 6.0,
        &[[0.07, 0.22, 0.23], POOLC],
        [50.0, 9.0],
        160,
    );
}

fn pool_skin(c: &mut Canvas, rng: &mut Rng) {
    for _ in 0..60 {
        let x = rng.range(0.0, NX as f32);
        let y = rng.range(CHURN, NY as f32);
        let d = Dab::new(
            [x, y],
            [rng.range(10.0, 22.0), 1.6],
            rng.range(-0.25, 0.25),
            [0.48, 0.62, 0.62],
        )
        .cover(0.35)
        .seed(rng.unit() * 9.0);
        c.dab(&d);
    }
    // boulders at the near corners, wet on top
    for (x, y, r) in [
        (8.0, 500.0, 24.0),
        (232.0, 486.0, 18.0),
        (220.0, 514.0, 22.0),
    ] {
        c.dab(&Dab::new([x, y], [r, r * 0.6], 0.1, ROCK).seed(x));
        c.dab(
            &Dab::new(
                [x - 3.0, y - r * 0.35],
                [r * 0.6, r * 0.18],
                0.1,
                [0.42, 0.38, 0.32],
            )
            .seed(y),
        );
    }
}

/// Paints the whole scene into the canvas and keeps it as the board. `part` 0..3 paints one part (so
/// the work can be cut into slices); every part done in order is the scene.
pub fn paint(c: &mut Canvas, part: usize) {
    let mut rng = Rng::new(1979 + part as u64);
    let r = &mut rng;
    match part {
        0 => sky(c, r),
        1 => sky_light(c, r),
        2 => sky_skin(c, r),
        3 | 4 => spruce(c, r, part - 3),
        5..=7 => trees(c, r, part - 5),
        8 => alder(c, r),
        9 => water(c, r),
        10 => face(c, r),
        11 => churn(c, r),
        12 => pool(c, r),
        13 => blend(c, r, CHURN + 10.0, NY as f32, 160),
        _ => {
            pool_skin(c, r);
            c.keep_as_board();
        }
    }
}

/// The scene is painted in this many parts, one a slice of warming.
pub const PARTS: usize = 15;
