//! What colour each pixel of the field asks for, from its age: the Spectrum's eight colours, each in
//! two brightnesses (black has one), so a colour between two of them is a dither of both, as the
//! period's artists drew orange (red on yellow) and brown (red on black).
//!
//! Fresh salt is white; as the iron in it oxidises it goes green, yellow, and finally red, and old dry
//! springs dark brown (Kotopoulou et al. 2018). The brine goes from light green at the spring toward
//! brown downstream. The ages are a few seconds and minutes here; at Dallol they are hours and days.

pub const BLACK: u8 = 0;
pub const BLUE: u8 = 1;
pub const RED: u8 = 2;
pub const MAGENTA: u8 = 3;
pub const GREEN: u8 = 4;
pub const CYAN: u8 = 5;
pub const YELLOW: u8 = 6;
pub const WHITE: u8 = 7;
/// The BRIGHT bit, as a colour code carries it here (ink 0..7, plus 8 when bright).
pub const B: u8 = 8;

/// One stage: up to `until` seconds old, the colour `a`, dithered with `b` over `mix` of its pixels.
#[derive(Clone, Copy)]
struct Stage {
    until: f32,
    a: u8,
    b: u8,
    mix: u8,
}

const fn st(until: f32, a: u8, b: u8, mix: u8) -> Stage {
    Stage { until, a, b, mix }
}

/// Salt: white, pale green, green, yellow-green, yellow, orange, red, brown, dark brown.
const SALT_AGES: [Stage; 9] = [
    st(8.0, WHITE | B, WHITE | B, 0),
    st(19.2, WHITE | B, GREEN | B, 2),
    st(35.2, GREEN | B, GREEN | B, 0),
    st(54.4, GREEN | B, YELLOW | B, 2),
    st(88.0, YELLOW | B, YELLOW | B, 0),
    st(128.0, YELLOW | B, RED | B, 2),
    st(184.0, RED, RED, 0),
    st(272.0, RED, BLACK, 2),
    st(f32::MAX, BLACK, RED, 1),
];

/// Brine: light green at the spring, green, yellow, orange, brown.
const BRINE_AGES: [Stage; 6] = [
    st(20.0, GREEN | B, CYAN | B, 1),
    st(60.0, GREEN | B, GREEN | B, 0),
    st(100.0, GREEN | B, YELLOW | B, 2),
    st(160.0, YELLOW | B, GREEN | B, 1),
    st(240.0, YELLOW | B, RED | B, 2),
    st(f32::MAX, RED, BLACK, 2),
];

/// Without the air's oxygen the iron stays ferrous: the salt white and pale green, the brine green.
const SALT_FERROUS: [Stage; 2] = [
    st(8.0, WHITE | B, WHITE | B, 0),
    st(f32::MAX, WHITE | B, GREEN | B, 2),
];
const BRINE_FERROUS: [Stage; 2] = [
    st(9.6, GREEN | B, CYAN | B, 1),
    st(f32::MAX, GREEN | B, GREEN | B, 0),
];

/// The salt plain round the dome: pale, the white of salt a long while in the air.
pub const PLAIN: u8 = WHITE;

/// What a pixel shows: the salt, or brine standing on it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Salt,
    Brine,
}

/// A dither's pattern: of four pixels in a 2×2, `mix` of them take the second colour (0 none, 1 one,
/// 2 a checkerboard, 3 three, 4 all).
#[inline]
pub fn dither(x: usize, y: usize, mix: u8) -> bool {
    let k = ((x & 1) + 2 * (y & 1)) as u8;
    // ordered: 0, 3, 1, 2 (a 2×2 Bayer)
    let order = [0u8, 2, 3, 1][k as usize];
    order < mix
}

fn staged(stages: &[Stage], age: f32, x: usize, y: usize) -> u8 {
    let s = stages
        .iter()
        .find(|s| age < s.until)
        .unwrap_or(&stages[stages.len() - 1]);
    if dither(x, y, s.mix) {
        s.b
    } else {
        s.a
    }
}

/// The colour a pixel of `kind` and `age` asks for at (x, y).
pub fn wanted(kind: Kind, age: f32, x: usize, y: usize, rust: bool) -> u8 {
    match kind {
        Kind::Salt if rust => staged(&SALT_AGES, age, x, y),
        Kind::Salt => staged(&SALT_FERROUS, age, x, y),
        Kind::Brine if rust => staged(&BRINE_AGES, age, x, y),
        Kind::Brine => staged(&BRINE_FERROUS, age, x, y),
    }
}

/// The same colour on a face turned from the sky (a terrace's riser, a chimney's flank): not bright.
pub fn dim(code: u8) -> u8 {
    code & 7
}

/// The colours as a modern screen shows them: 0xD7 for a lit gun, 0xFF bright (an emulator's choice;
/// the ULA's own levels varied by board).
pub fn rgb(code: u8) -> [u8; 3] {
    let v = if code & B != 0 { 0xFF } else { 0xD7 };
    let c = code & 7;
    [
        if c & 2 != 0 { v } else { 0 },
        if c & 4 != 0 { v } else { 0 },
        if c & 1 != 0 { v } else { 0 },
    ]
}
