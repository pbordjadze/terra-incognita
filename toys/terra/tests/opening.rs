//! The opening's zoom on every shape of screen (steam press: regression). A window wider than 1.8:1 once
//! took the tall phone's 1.4, and the Earth ran off the screen; the 13-inch iPad's ran off all four sides.

/// The Earth's disc radius in points at the opening (the kit's: short side / 2 - 14, times the zoom).
fn radius(pts: [f64; 2]) -> f64 {
    (pts[0].min(pts[1]) / 2.0 - 14.0) * terra::opening_zoom(pts)
}

#[test]
fn the_whole_earth_fits_a_wide_window_or_an_ipad() {
    for pts in [
        [1920.0_f64, 1080.0],
        [2560.0, 1080.0],
        [3440.0, 1440.0],
        [1280.0, 720.0],
        [1366.0, 1024.0],
        [1180.0, 820.0],
    ] {
        let short = pts[0].min(pts[1]);
        assert!(radius(pts) <= 0.46 * short, "{pts:?}: {}", radius(pts));
    }
    // an iPad upright: the Earth just the screen's width
    for pts in [[820.0_f64, 1180.0], [1024.0, 1366.0], [768.0, 1024.0]] {
        assert!(radius(pts) <= 0.54 * pts[0], "{pts:?}: {}", radius(pts));
    }
}

#[test]
fn a_tall_phone_opens_close() {
    for pts in [[390.0_f64, 844.0], [430.0, 932.0], [375.0, 812.0]] {
        assert_eq!(terra::opening_zoom(pts), 1.4, "{pts:?}");
    }
    for pts in [[1.0_f64, 1.0], [1.0, 2000.0], [2000.0, 1.0], [0.0, 0.0]] {
        let z = terra::opening_zoom(pts);
        assert!(z.is_finite() && z > 0.0, "{pts:?}: {z}");
    }
}
