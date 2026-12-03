//! Where the field sits on the Spectrum's screen: seen from a low angle, as a figure standing at its
//! near edge would see it, the far side small under the horizon and the near side wide at the bottom.
//! The field is a grid of cells (`GW` across, `GD` deep, row 0 the farthest); a point of it at a height
//! comes out on the screen by a plain perspective (`screen`), and a column of the screen is read back
//! into the field near to far, each cell hiding what is behind it (`Ray`), as the "voxel" landscapes
//! of the 1980s drew their hills.

/// The field's cells across and deep.
pub const GW: usize = 128;
pub const GD: usize = 64;
/// The horizon's row on the screen.
pub const HORIZON: f32 = 48.0;
/// The nearest and farthest rows' distances (the nearest is 1).
const Z_NEAR: f32 = 1.0;
const Z_FAR: f32 = 3.2;
/// The eye's height above the plain (cells' height units) and the screen rows the plain's nearest
/// edge lies below the horizon.
const EYE: f32 = 22.0;
const DROP: f32 = 146.0;
/// The field's nearest row is this many screen pixels a cell across.
const NEAR_CELL: f32 = 3.0;

/// Row `j`'s distance (fractional rows allowed).
pub fn z_of(j: f32) -> f32 {
    Z_NEAR + (Z_FAR - Z_NEAR) * (GD as f32 - 1.0 - j).max(0.0) / (GD as f32 - 1.0)
}

/// The row at distance `z`.
pub fn j_of(z: f32) -> f32 {
    GD as f32 - 1.0 - (z - Z_NEAR) / (Z_FAR - Z_NEAR) * (GD as f32 - 1.0)
}

/// A point of the field (cell column `gx`, row `j`, height `h`) on the screen.
pub fn screen(gx: f32, j: f32, h: f32) -> [f32; 2] {
    let z = z_of(j);
    [
        128.0 + (gx - GW as f32 * 0.5) * NEAR_CELL / z,
        HORIZON + (EYE - h) * (DROP / EYE) / z,
    ]
}

/// The field's column under screen column `sx` at distance `z`.
pub fn gx_at(sx: f32, z: f32) -> f32 {
    (sx - 128.0) * z / NEAR_CELL + GW as f32 * 0.5
}

/// The samples a screen column takes, near to far.
pub const SAMPLES: usize = 160;

/// One sample of a screen column: the cell it reads and the distance it is at.
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub gx: f32,
    pub j: f32,
    pub z: f32,
}

/// Screen column `sx`'s samples, near to far, the field's cells it crosses (some may be off the grid).
pub fn ray(sx: f32) -> impl Iterator<Item = Sample> {
    (0..SAMPLES).map(move |k| {
        let z = Z_NEAR + (Z_FAR - Z_NEAR) * (k as f32 / (SAMPLES - 1) as f32).powf(1.3);
        Sample {
            gx: gx_at(sx, z),
            j: j_of(z),
            z,
        }
    })
}

/// The screen row a height at distance `z` stands at.
pub fn row(h: f32, z: f32) -> f32 {
    HORIZON + (EYE - h) * (DROP / EYE) / z
}

/// Whether a cell index is on the grid.
pub fn on_grid(gx: f32, j: f32) -> Option<(usize, usize)> {
    if gx < 0.0 || j < 0.0 || gx >= GW as f32 || j >= GD as f32 {
        None
    } else {
        Some((gx as usize, j as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_near_edge_fills_the_bottom_and_the_far_lies_under_the_horizon() {
        let near = screen(GW as f32 * 0.5, GD as f32 - 1.0, 0.0);
        let far = screen(GW as f32 * 0.5, 0.0, 0.0);
        assert!(near[1] > 185.0 && near[1] < 196.0, "{near:?}");
        assert!(far[1] > HORIZON + 30.0 && far[1] < 110.0, "{far:?}");
        let left = screen(0.0, GD as f32 - 1.0, 0.0);
        assert!(left[0] < 0.0, "the near edge runs off the screen: {left:?}");
        assert!((j_of(z_of(17.5)) - 17.5).abs() < 1e-3);
    }
}
