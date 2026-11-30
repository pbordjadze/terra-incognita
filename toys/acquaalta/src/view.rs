//! Where things are: the Piazza's ground in metres and the two projections onto the screen. The décor
//! (`data/slide.png`, tools/toys/acquaalta/slide.py) is painted in its own pixels, the slide's (SW x SH);
//! the figures' square (band.rs) is projected over it at `SQ` slide pixels a side, from `SQ0`, as Reynaud's
//! figure lantern threw his band's frame over the scenery: so a point on the ground has a place on the slide
//! and a texel on the square.
//!
//! The ground: x across (metres, east-west axis to the right is south), z ahead toward the Basilica, from
//! an eye 1.6 m up in the middle of the Piazza. The Basilica's front is 60 m ahead.

/// The slide's size, in its pixels (slide.py's W, H).
pub const SW: f32 = 900.0;
pub const SH: f32 = 1950.0;
/// The horizon and the vanishing point on the slide (slide.py's HORIZON, VX), and its focal length.
pub const VY: f32 = 0.551 * SH;
pub const VX: f32 = 0.47 * SW;
pub const F: f32 = 1755.0;
pub const EYE: f32 = 1.6;
/// The square on the slide: its side and its top left corner.
pub const SQ: f32 = 1.25 * SW;
pub const SQ0: [f32; 2] = [(SW - SQ) * 0.5, SH - SQ];
/// The Basilica's front (m ahead), whose foot the water mirrors about.
pub const FRONT: f32 = 60.0;

/// The slide pixel of a ground point `h` metres up.
pub fn slide(x: f32, z: f32, h: f32) -> [f32; 2] {
    let z = z.max(0.5);
    [VX + F * x / z, VY + F * (EYE - h) / z]
}

/// A slide pixel to a square texel.
pub fn texel(p: [f32; 2]) -> [f32; 2] {
    let k = crate::band::N as f32 / SQ;
    [(p[0] - SQ0[0]) * k, (p[1] - SQ0[1]) * k]
}

/// A ground point (h up) straight to a texel.
pub fn at(x: f32, z: f32, h: f32) -> [f32; 2] {
    texel(slide(x, z, h))
}

/// Texels a metre is at `z` metres ahead.
pub fn scale(z: f32) -> f32 {
    F / z.max(0.5) * crate::band::N as f32 / SQ
}

/// A square texel to the ground it shows (x, z), for a texel below the horizon.
pub fn ground(t: [f32; 2]) -> Option<[f32; 2]> {
    let s = SQ / crate::band::N as f32;
    let p = [SQ0[0] + t[0] * s, SQ0[1] + t[1] * s];
    let dy = p[1] - VY;
    if dy <= 0.5 {
        return None;
    }
    let z = F * EYE / dy;
    Some([(p[0] - VX) * z / F, z])
}

/// The slide pixel of a square texel.
pub fn slide_of(t: [f32; 2]) -> [f32; 2] {
    let s = SQ / crate::band::N as f32;
    [SQ0[0] + t[0] * s, SQ0[1] + t[1] * s]
}

/// The Basilica's foot on the slide: the water's mirror line.
pub fn foot() -> f32 {
    VY + F * EYE / FRONT
}
