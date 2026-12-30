//! Where the field sits on the screen: seen from low down and close in, as a figure standing in it
//! would see it, the pools nearest wide at the bottom of the glass and the field running away,
//! foreshortened, to a high horizon. The field is a grid of cells (`GW` across, `GD` deep, row 0 the
//! farthest); beyond its far edge the same terraces carry on, unchanging (`land::far`), to the pale
//! plain under the horizon. A screen row's ground lies at one row of the field, a cell there `w`
//! pixels across and `A·w` deep (so the field always reads as laid flat), shrinking by a constant
//! factor per row away from you (`screen`); a column of the screen is read back into the field near
//! to far, each cell hiding what is behind it (`ray`), as the "voxel" landscapes of the late 1980s
//! drew their hills.

use crate::screen::{H, W};

/// The field's cells across and deep.
pub const GW: usize = 128;
pub const GD: usize = 64;
/// The horizon's row on the screen (where the ground vanishes).
pub const HORIZON: f32 = 136.0;
/// A cell's width at the bottom of the screen (pixels), and its depth on the screen per its width.
const NEAR_W: f32 = 10.0;
const A: f32 = 0.75;
/// A height unit (about a third of a metre) in cells (about half a metre).
const HK: f32 = 0.67;
/// The field's column in the middle of the screen.
const MID: f32 = GW as f32 * 0.5;
/// Where the ground is too far to tell pools apart: a cell narrower than this is the pale plain.
pub const PLAIN_W: f32 = 0.45;

/// The bottom of the screen, below the horizon (pixels).
const DEEP: f32 = H as f32 - HORIZON;
/// Pixels a cell per pixel below the horizon.
const KW: f32 = NEAR_W / DEEP;
/// How fast the ground climbs toward the horizon per row of the field.
const R: f32 = A * KW;

/// The screen row of the ground at field row `j` (the bottom of the screen at `GD`).
pub fn ground_y(j: f32) -> f32 {
    HORIZON + DEEP * (-(GD as f32 - j) * R).exp()
}

/// The field row whose ground lies at screen row `y` (below the horizon).
pub fn j_at(y: f32) -> f32 {
    GD as f32 - ((DEEP / (y - HORIZON).max(1e-3)).ln() / R)
}

/// A cell's width on the screen at field row `j`.
pub fn width(j: f32) -> f32 {
    (ground_y(j) - HORIZON) * KW
}

/// A point of the field (cell column `gx`, row `j`, height `h`) on the screen.
pub fn screen(gx: f32, j: f32, h: f32) -> [f32; 2] {
    let w = width(j);
    [W as f32 * 0.5 + (gx - MID) * w, ground_y(j) - h * HK * w]
}

/// One sample of a screen column: the field's cell it reads, and the ground's row and cell width there.
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub gx: f32,
    pub j: f32,
    pub y: f32,
    pub w: f32,
}

/// Screen column `sx`'s samples, near to far: one for each screen row of ground, from the bottom of
/// the screen up to where the pale plain begins (cells off the grid are the far terraces).
pub fn ray(sx: f32) -> impl Iterator<Item = Sample> {
    let top = HORIZON + PLAIN_W / KW;
    (0..H)
        .rev()
        .map(|y| y as f32 + 0.5)
        .take_while(move |&y| y > top)
        .map(move |y| {
            let w = (y - HORIZON) * KW;
            Sample {
                gx: MID + (sx - W as f32 * 0.5) / w,
                j: j_at(y),
                y,
                w,
            }
        })
}

/// The screen row a height `h` stands at, on a sample's ground.
pub fn row(h: f32, s: &Sample) -> f32 {
    s.y - h * HK * s.w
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
    fn the_near_edge_fills_the_bottom_and_the_field_runs_off_the_sides() {
        let near = screen(MID, GD as f32, 0.0);
        assert!((near[1] - H as f32).abs() < 0.5, "{near:?}");
        let far = screen(MID, 0.0, 0.0);
        assert!(far[1] > HORIZON + 40.0 && far[1] < 300.0, "{far:?}");
        // the grid is wider than the screen at its far edge too: no edge shows at the sides
        assert!(screen(0.0, 0.0, 0.0)[0] < 0.0 && screen(GW as f32, 0.0, 0.0)[0] > W as f32);
        assert!((j_at(ground_y(17.5)) - 17.5).abs() < 1e-3);
        let first = ray(0.0).next().unwrap();
        assert!(first.j > GD as f32 - 0.2 && first.w > NEAR_W - 0.1);
    }
}
