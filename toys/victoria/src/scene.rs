//! The stage: where the eye is, the lake's pads and the places flowers come up, and the studio's paints.
//!
//! The eye sits in a canoe on Lago Janauari, 0.9 m over the water, looking level toward the far shore; the
//! horizon is 30% down the screen. A point on the water `z` metres ahead and `x` to the right is drawn at
//! `(cx + f x / z, horizon + f (eye - y) / z)`, the same in the background's painting (wash.wgsl) and on
//! the cels (drawing.rs).

/// The eye's height over the water, metres (sitting in a canoe).
pub const EYE: f32 = 0.9;
/// How far down the screen the horizon is.
pub const HORIZON: f32 = 0.30;
/// The pads the background holds at most (wash.wgsl's array).
pub const MAX_PADS: usize = 48;

/// The camera for a screen of `w` x `h` pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cam {
    pub w: f32,
    pub h: f32,
    pub f: f32,
    pub cx: f32,
    pub horizon: f32,
}

impl Cam {
    pub fn new(w: f32, h: f32) -> Cam {
        // a portrait phone sees about a metre of water across at a metre and a half; a wider screen more
        let f = 1.25 * w.min(h * 0.62);
        Cam {
            w,
            h,
            f,
            cx: 0.5 * w,
            horizon: HORIZON * h,
        }
    }
    /// A point (x right, y up from the water, z ahead; metres) on the screen, pixels; None behind the eye.
    pub fn project(&self, p: [f32; 3]) -> Option<[f32; 2]> {
        if p[2] < 0.05 {
            return None;
        }
        Some([
            self.cx + self.f * p[0] / p[2],
            self.horizon + self.f * (EYE - p[1]) / p[2],
        ])
    }
    /// Where a screen point lands on the water (x, z), if it is below the horizon.
    pub fn water(&self, q: [f32; 2]) -> Option<[f32; 2]> {
        let dy = q[1] - self.horizon;
        if dy < 1.0 {
            return None;
        }
        let z = self.f * EYE / dy;
        Some([(q[0] - self.cx) * z / self.f, z])
    }
    /// Pixels a metre covers at depth z.
    pub fn scale(&self, z: f32) -> f32 {
        self.f / z.max(0.05)
    }
    /// The water's half-width in view at depth z, metres.
    pub fn half_width(&self, z: f32) -> f32 {
        self.cx / self.f * z
    }
}

/// One giant pad: its centre on the water and radius, metres, and a seed for its veins and notch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pad {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    pub seed: f32,
}

/// Where flowers come up: a gap in the pads, metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub x: f32,
    pub z: f32,
}

/// The flowers' places, near to far: chosen in the open water between pads, so no nearer pad hides one.
pub const SLOTS: [Slot; 6] = [
    Slot { x: -0.2, z: 1.22 },
    Slot { x: 0.36, z: 1.8 },
    Slot { x: -0.72, z: 2.9 },
    Slot { x: 0.62, z: 3.9 },
    Slot { x: -0.22, z: 6.0 },
    Slot { x: 1.1, z: 8.6 },
];

/// A small deterministic random stream (xorshift).
#[derive(Clone, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 40) as f32) / ((1u64 << 24) as f32)
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}

/// The pads of the lake: laid near to far in rows, each as big as it can be without touching its neighbours
/// or covering a flower's place (a pad up to 2 m across; the rims of neighbours nearly meet, as on the lake).
pub fn pads(seed: u64) -> Vec<Pad> {
    let mut rng = Rng(seed | 1);
    // the near pads, placed by hand: the frame's corners, as a background painter would compose them
    let mut out: Vec<Pad> = [
        Pad {
            x: 1.05,
            z: 0.95,
            r: 0.62,
            seed: 0.31,
        },
        Pad {
            x: -1.15,
            z: 1.75,
            r: 0.72,
            seed: 0.77,
        },
        Pad {
            x: 0.62,
            z: 0.86,
            r: 0.45,
            seed: 0.13,
        },
    ]
    .into_iter()
    .map(|mut p| {
        p.r = clear_of_flowers([p.x, p.z], p.r);
        p
    })
    .filter(|p| p.r > 0.3)
    .collect();
    let mut z = 1.9;
    while z < 26.0 && out.len() < MAX_PADS {
        let half = 0.45 * z + 1.0;
        let mut x = -half + rng.range(-0.4, 0.4);
        while x < half && out.len() < MAX_PADS {
            let want = rng.range(0.62, 1.0);
            let c = [x + want, z + rng.range(-0.25, 0.35) * want];
            // as big as the neighbours and the flowers allow
            let mut r = want;
            for p in &out {
                let d = (c[0] - p.x).hypot(c[1] - p.z);
                r = r.min(d - p.r - 0.04);
            }
            r = clear_of_flowers(c, r);
            if r > 0.35 {
                out.push(Pad {
                    x: c[0],
                    z: c[1],
                    r,
                    seed: rng.unit(),
                });
                x += want + r + rng.range(0.02, 0.18);
            } else {
                x += 0.35;
            }
        }
        z += rng.range(0.55, 0.85) * (0.8 + 0.12 * z);
    }
    out
}

/// As big as `r` may be at `c` while leaving every flower's place open water (petals spread 0.25 m on it).
fn clear_of_flowers(c: [f32; 2], r: f32) -> f32 {
    SLOTS.iter().fold(r, |r, s| {
        let d = (c[0] - s.x).hypot(c[1] - s.z);
        r.min(d - 0.36 - 0.05 * s.z)
    })
}

/// A colour from its hex, 0..1 (the target is plain 8-bit, so these are the values written).
pub const fn hex(v: u32) -> [f32; 3] {
    [
        ((v >> 16) & 255) as f32 / 255.0,
        ((v >> 8) & 255) as f32 / 255.0,
        (v & 255) as f32 / 255.0,
    ]
}

pub fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// The pots of Paint by Moonlight's palette (its brand book's tokens).
pub mod pot {
    use super::hex;
    pub const NIGHT: [f32; 3] = hex(0x141117);
    pub const NIGHT2: [f32; 3] = hex(0x1F1B23);
    pub const INK: [f32; 3] = hex(0xEDE6DA);
    pub const PAPER: [f32; 3] = hex(0xF4EFE6);
    pub const NIGHTSHADE: [f32; 3] = hex(0x7B3F7E);
    pub const GOLD: [f32; 3] = hex(0xC9A24A);
    pub const MIDNIGHT: [f32; 3] = hex(0x2F3F70);
    pub const OXBLOOD: [f32; 3] = hex(0x8A2E3F);
    pub const MOSS: [f32; 3] = hex(0x5B7543);
    pub const ROSE: [f32; 3] = hex(0xC08A8F);
    pub const LAVENDER: [f32; 3] = hex(0x9B8AB4);
}

/// The three light models the studio painted to (a separate colour model for dusk, night and dawn, as
/// Disney made separate night models): each cel paint has one colour for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    Dusk,
    Night,
    Dawn,
}

/// A numbered cel paint (the studio's paint lab numbered its shades) and its colour under each light.
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    pub no: u16,
    pub dusk: [f32; 3],
    pub night: [f32; 3],
    pub dawn: [f32; 3],
}

impl Paint {
    /// Its colour with the camera's dissolve from one light model to the next at `k`.
    pub fn at(&self, a: Light, b: Light, k: f32) -> [f32; 3] {
        mix(self.of(a), self.of(b), k)
    }
    pub fn of(&self, l: Light) -> [f32; 3] {
        match l {
            Light::Dusk => self.dusk,
            Light::Night => self.night,
            Light::Dawn => self.dawn,
        }
    }
}

const fn paint(no: u16, dusk: u32, night: u32, dawn: u32) -> Paint {
    Paint {
        no,
        dusk: hex(dusk),
        night: hex(night),
        dawn: hex(dawn),
    }
}

/// The colour model's paints (numbers as a paint lab's; the colours PBM's pots, shaded for each light).
pub mod paints {
    use super::{paint, Paint};
    /// The ink: Paint by Moonlight's night, the darkest thing on a cel.
    pub const INK: Paint = paint(1, 0x1A1420, 0x120E17, 0x1E1824);
    /// The first night's petals: paper white (the brightest thing under the moon).
    pub const WHITE: Paint = paint(12, 0xF4EFE6, 0xEDE6DA, 0xF1ECE6);
    /// The petals' shade side, a step down (a separate paint, as the studio shaded with paint, not brush).
    pub const WHITE_SHADE: Paint = paint(13, 0xE2D8D0, 0xCFC4CC, 0xDFD6D4);
    /// The second night's petals, outer to inner: rose, then nightshade at the heart.
    pub const BLUSH: Paint = paint(31, 0xE6C3C2, 0xD9B3BA, 0xE3C6C6);
    pub const ROSE: Paint = paint(32, 0xC08A8F, 0xB07986, 0xC2949A);
    pub const NIGHTSHADE: Paint = paint(33, 0x8E4A8E, 0x7B3F7E, 0x8C5590);
    /// The heart: stamens, cream; staminodes, cream then plum.
    pub const STAMEN: Paint = paint(41, 0xEBD9B4, 0xD8C6A6, 0xE6D6B8);
    /// The sepals' prickly outsides (the plant's purple-brown armour) and their pale insides.
    pub const SEPAL: Paint = paint(51, 0x8A2E3F, 0x6A2A3E, 0x83394A);
    pub const SEPAL_IN: Paint = paint(52, 0xB9A3B8, 0x9A88A6, 0xB6A6B8);
    /// The beetles (Cyclocephala hardyi, a straw-brown scarab): a tan shell mixed from the oxblood and gold
    /// pots with paper, a lighter shine, pale wings.
    pub const SHELL: Paint = paint(61, 0xB07A52, 0x9A6E58, 0xB2805C);
    pub const SHELL_HI: Paint = paint(62, 0xE2BC8E, 0xC9A88E, 0xE4C49A);
    pub const WING: Paint = paint(63, 0xD8CCDF, 0xA99BBE, 0xD5CCE0);
    /// Pollen dusting a beetle that leaves a pink flower.
    pub const POLLEN: Paint = paint(64, 0xF1E3C0, 0xE0D2B2, 0xEFE2C4);
    /// The scent drawn as wisps, a cartoon's convention: pale lavender.
    pub const SCENT: Paint = paint(71, 0xD9C9E0, 0x9B8AB4, 0xD6CBE0);
    /// A petal not yet painted: Paint by Moonlight's dark paper, and its pale outline (the template's).
    pub const BARE: Paint = paint(2, 0x2A2430, 0x1F1B23, 0x2A2430);
    pub const OUTLINE: Paint = paint(3, 0xA79FAE, 0x8E8696, 0xA79FAE);
    /// Rings on the water and the reflections' tints.
    pub const RIPPLE: Paint = paint(72, 0xD7BFD0, 0x8C7AA6, 0xD0C2D8);
}
