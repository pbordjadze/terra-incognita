//! The moving figures, one bit a pixel as a Spectrum program kept them, drawn in ink only (so each
//! takes the colour of the cells it crosses, or turns their ink its own): a salt caravan on the
//! horizon, camels loaded with slabs and a man leading, walking to Berahile; and a guide on the dome.

pub struct Sprite {
    pub w: usize,
    pub rows: &'static [&'static str],
}

const CAMEL_TOP: [&str; 8] = [
    "................",
    ".....#####......",
    "....#.#.#.#..##.",
    "...#########.###",
    "..##########.#..",
    ".###########.#..",
    "#############...",
    ".###########....",
];

pub const CAMEL: [Sprite; 2] = [
    Sprite {
        w: 16,
        rows: &[
            CAMEL_TOP[0],
            CAMEL_TOP[1],
            CAMEL_TOP[2],
            CAMEL_TOP[3],
            CAMEL_TOP[4],
            CAMEL_TOP[5],
            CAMEL_TOP[6],
            CAMEL_TOP[7],
            "..#..#...#..#...",
            "..#..#...#..#...",
            "..#..#...#..#...",
            ".##.##..##.##...",
        ],
    },
    Sprite {
        w: 16,
        rows: &[
            CAMEL_TOP[0],
            CAMEL_TOP[1],
            CAMEL_TOP[2],
            CAMEL_TOP[3],
            CAMEL_TOP[4],
            CAMEL_TOP[5],
            CAMEL_TOP[6],
            CAMEL_TOP[7],
            "...##....##.....",
            "...#.#..#.#.....",
            "..#...##...#....",
            ".##..##.##..#...",
        ],
    },
];

pub const LEADER: [Sprite; 2] = [
    Sprite {
        w: 7,
        rows: &[
            "..##...", "..##...", ".####..", "#.##.#.", "#.##..#", "..##..#", "..##..#", ".#..#.#",
            ".#..#.#", ".#..#.#", "#....##", "#.....#",
        ],
    },
    Sprite {
        w: 7,
        rows: &[
            "..##...", "..##...", ".####..", "#.##.#.", "#.##..#", "..##..#", "..##..#", "..##..#",
            "..##..#", "..#.#.#", ".#..#.#", ".#..#.#",
        ],
    },
];

pub const GUIDE: [Sprite; 2] = [
    Sprite {
        w: 8,
        rows: &[
            "..###...", ".#####..", "..###...", "...#....", "..###...", ".#####..", "#.###.#.",
            "#.###.#.", "#.###.#.", "..###...", "..#.#...", "..#.#...", ".#...#..", ".#...#..",
            ".#...#..", "##...##.",
        ],
    },
    Sprite {
        w: 8,
        rows: &[
            "..###...", ".#####..", "..###...", "...#....", "..###...", ".#####..", ".####...",
            ".####...", "..###.#.", "..###...", "..#.#...", "..#.#...", "..#.#...", "..#.#...",
            "..#.#...", ".##.##..",
        ],
    },
];

impl Sprite {
    pub fn h(&self) -> usize {
        self.rows.len()
    }

    /// Each inked pixel, at (x, y) from its top left; mirrored when `flip`.
    pub fn each(&self, flip: bool, mut f: impl FnMut(i32, i32)) {
        for (y, row) in self.rows.iter().enumerate() {
            for (x, c) in row.bytes().enumerate() {
                if c == b'#' {
                    let x = if flip { self.w - 1 - x } else { x };
                    f(x as i32, y as i32);
                }
            }
        }
    }
}

/// The caravan: a man leading four camels left to right along the horizon, then a while empty.
pub struct Caravan {
    pub x: f32,
    pub wait: f32,
    pub step: f32,
}

pub const CARAVAN_SPEED: f32 = 7.0;
pub const CAMELS: usize = 4;
const SPACING: f32 = 19.0;

impl Caravan {
    pub fn new() -> Caravan {
        Caravan {
            x: 150.0,
            wait: 0.0,
            step: 0.0,
        }
    }

    /// Walks on; true on each footfall heard.
    pub fn walk(&mut self, dt: f32) -> bool {
        if self.wait > 0.0 {
            self.wait -= dt;
            return false;
        }
        self.x += CARAVAN_SPEED * dt;
        if self.x > 256.0 + SPACING * CAMELS as f32 + 30.0 {
            self.x = -10.0;
            self.wait = 14.0;
        }
        self.step += dt;
        if self.step > 0.55 {
            self.step = 0.0;
            return self.x > 0.0 && self.x < 256.0 + SPACING * CAMELS as f32;
        }
        false
    }

    /// Each figure's left edge and sprite: the leader first.
    pub fn figures(&self) -> impl Iterator<Item = (i32, &'static Sprite)> + '_ {
        let k = ((self.x / 3.0) as i32 & 1) as usize;
        let lead = std::iter::once((self.x as i32, &LEADER[k]));
        let camels = (0..CAMELS).map(move |i| {
            let x = self.x - 18.0 - SPACING * i as f32;
            (x as i32, &CAMEL[(k + i) & 1])
        });
        lead.chain(camels)
    }
}

impl Default for Caravan {
    fn default() -> Self {
        Caravan::new()
    }
}
