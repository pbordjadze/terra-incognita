//! What colour each pixel of the field asks for, from its age: the Spectrum's eight colours, each in
//! two brightnesses (black has one), drawn solid: ochre is yellow without BRIGHT and brown is red
//! without it, the nearest the machine has.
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

/// One stage: up to `until` seconds old, the colour `c`. Each is one of the machine's own colours,
/// solid (no dither inside a pool or a crust: a pool reads as one flat colour, as the period's games
/// drew water).
#[derive(Clone, Copy)]
struct Stage {
    until: f32,
    c: u8,
}

const fn st(until: f32, c: u8) -> Stage {
    Stage { until, c }
}

/// Salt: white, yellow, ochre (yellow without BRIGHT), red, and the brown of the oldest (red without).
const SALT_AGES: [Stage; 5] = [
    st(120.0, WHITE | B),
    st(260.0, YELLOW | B),
    st(400.0, YELLOW),
    st(560.0, RED | B),
    st(f32::MAX, RED),
];

/// Brine: green at the spring, then yellow, ochre, red, brown downstream, and the dark brown of the
/// oldest pools (black, the darkest the machine has).
const BRINE_AGES: [Stage; 6] = [
    st(40.0, GREEN | B),
    st(72.0, YELLOW | B),
    st(100.0, YELLOW),
    st(128.0, RED | B),
    st(200.0, RED),
    st(f32::MAX, BLACK),
];

/// A chimney: white while its spring runs and a while after, then yellow.
const CHIMNEY_AGES: [Stage; 2] = [st(300.0, WHITE | B), st(f32::MAX, YELLOW | B)];

/// Without the air's oxygen the iron stays ferrous: the salt white, the brine green.
const SALT_FERROUS: [Stage; 1] = [st(f32::MAX, WHITE | B)];
const BRINE_FERROUS: [Stage; 1] = [st(f32::MAX, GREEN | B)];

/// The salt plain round the field: pale, the white of salt a long while in the air.
pub const PLAIN: u8 = WHITE;

/// What a pixel shows: the salt, or brine standing on it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Salt,
    Brine,
    /// Salt built up above the land (a chimney or a pillar), and its flanks in shade.
    Chimney,
    Shade,
}

fn staged(stages: &[Stage], age: f32) -> u8 {
    stages
        .iter()
        .find(|s| age < s.until)
        .unwrap_or(&stages[stages.len() - 1])
        .c
}

/// The colour a surface of `kind` and `age` asks for.
pub fn wanted(kind: Kind, age: f32, rust: bool) -> u8 {
    match kind {
        Kind::Salt | Kind::Chimney | Kind::Shade if !rust => staged(&SALT_FERROUS, age),
        Kind::Salt => staged(&SALT_AGES, age),
        Kind::Chimney | Kind::Shade => staged(&CHIMNEY_AGES, age),
        Kind::Brine if rust => staged(&BRINE_AGES, age),
        Kind::Brine => staged(&BRINE_FERROUS, age),
    }
}

/// The same salt on a face turned toward you (a rim's riser): white salt in
/// grey (white without BRIGHT), so a rim's riser reads as a step below its white lip; any other
/// colour without BRIGHT.
pub fn face(code: u8) -> u8 {
    code & 7
}

/// A chimney's flank in shade: white salt grey (white without BRIGHT), yellow salt red.
pub fn shade(code: u8) -> u8 {
    if code == YELLOW | B {
        RED
    } else {
        code & 7
    }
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
