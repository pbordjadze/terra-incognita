//! The sea round Bermuda (`data/sea.bin`, built by `tools/toys/sofar/sea.py` from the globe's own depths and
//! coast; its docstring is the layout): an azimuthal equidistant chart centred on the island, so every
//! distance from it is true, in km east (x) and north (y).

/// The chart's cells across, and km a cell.
pub const SIZE: usize = 640;
pub const KM_CELL: f64 = 7.5;
/// The chart's half width (km).
pub const HALF_KM: f64 = SIZE as f64 * KM_CELL * 0.5;
/// Depth byte to metres.
pub const DEPTH_MAX: f64 = 6500.0;

/// The chart's bytes: depth and coast distance, two a cell, row 0 the north edge.
pub static BYTES: &[u8] = include_bytes!("../data/sea.bin");

/// Where a whale may swim: water this deep or deeper (m).
pub const SWIMMABLE_M: f64 = 150.0;

/// The depth (m) at a point (km), bilinear; 0 on land and off the chart.
pub fn depth(p: [f64; 2]) -> f64 {
    sample(p, 0) / 255.0 * DEPTH_MAX
}

/// Whether a whale can be at `p`.
pub fn open(p: [f64; 2]) -> bool {
    depth(p) >= SWIMMABLE_M && p[0].abs() < HALF_KM - 50.0 && p[1].abs() < HALF_KM - 50.0
}

fn sample(p: [f64; 2], ch: usize) -> f64 {
    if !(p[0].is_finite() && p[1].is_finite()) {
        return 0.0;
    }
    let fx = (p[0] + HALF_KM) / KM_CELL - 0.5;
    let fy = (HALF_KM - p[1]) / KM_CELL - 0.5;
    if fx < 0.0 || fy < 0.0 || fx >= (SIZE - 1) as f64 || fy >= (SIZE - 1) as f64 {
        return 0.0;
    }
    let (x0, y0) = (fx as usize, fy as usize);
    let (ax, ay) = (fx - x0 as f64, fy - y0 as f64);
    let at = |x: usize, y: usize| BYTES.get((y * SIZE + x) * 2 + ch).copied().unwrap_or(0) as f64;
    let top = at(x0, y0) * (1.0 - ax) + at(x0 + 1, y0) * ax;
    let bot = at(x0, y0 + 1) * (1.0 - ax) + at(x0 + 1, y0 + 1) * ax;
    top * (1.0 - ay) + bot * ay
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bermuda_is_shallow_and_the_plain_deep() {
        assert_eq!(BYTES.len(), SIZE * SIZE * 2);
        assert!(depth([0.0, 0.0]) < 1500.0, "{}", depth([0.0, 0.0]));
        assert!(depth([300.0, -300.0]) > 4000.0);
        // Cape Hatteras, about 1,100 km west-north-west, is land
        assert!(!open([-1060.0, 300.0]));
    }
}
