//! A boulder's modes: the lowest of a free elastic sphere's, from Lamb's two frequency equations (1882),
//! solved for diabase's Poisson's ratio by `tools/toys/ringingrocks/lamb.py 0.29 12`. Each is x = ω a / c_s,
//! with its kind (torsional or spheroidal) and angular order l. A sphere's mode of order l is 2l + 1 modes
//! at one pitch; a boulder is no sphere, so they split into close lines, and the lines beat.

/// x = ω a / c_s, kind (b'T' torsional, b'S' spheroidal), order l.
pub const MODES: [(f32, u8, u8); 12] = [
    (2.5011, b'T', 2),
    (2.6450, b'S', 2),
    (3.5095, b'S', 1),
    (3.8647, b'T', 3),
    (3.9334, b'S', 3),
    (4.8700, b'S', 0),
    (4.9793, b'S', 2),
    (5.0389, b'S', 4),
    (5.0946, b'T', 4),
    (5.7635, b'T', 1),
    (6.0737, b'S', 5),
    (6.2658, b'T', 5),
];

/// The shear-wave speed (m/s) of diabase at the surface, its microcracks open: between the Karoo dolerite
/// cores (2.7 km/s) and fresh diabase under pressure (about 3.7 km/s; SOURCES.md).
pub const C_S: f32 = 2900.0;

/// The lowest mode's pitch (Hz) of a boulder whose volume is a sphere of radius `a` (m).
pub fn fundamental(a: f32) -> f32 {
    MODES[0].0 * C_S / (std::f32::consts::TAU * a)
}
