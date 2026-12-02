//! The water's grid stays bounded however thin the window: a sliver one point wide doesn't make millions
//! of cells (nor a texture past the GPU's limits), and a phone's, an iPad's or a desktop's grid is as before.
use super::*;

fn grid(size: [f64; 2]) -> (usize, usize) {
    let k = scale(size);
    let bay = Bay::new(size[0] as f32 / k, size[1] as f32 / k, 1);
    (bay.gw, bay.gh)
}

#[test]
fn a_sliver_of_a_window_keeps_a_small_grid() {
    for size in [[1.0f64, 2532.0], [2532.0, 1.0], [0.0, 900.0], [1.0, 1.0e5]] {
        let (gw, gh) = grid(size);
        assert!(gw <= 302 && gh <= 302, "{size:?}: {gw} by {gh}");
    }
}

#[test]
fn ordinary_screens_are_scaled_as_before() {
    // the shorter side is 60 cm of water, whatever the longer
    for size in [
        [390.0f64, 844.0],
        [844.0, 390.0],
        [1024.0, 1366.0],
        [1920.0, 1080.0],
        [3440.0, 1440.0],
    ] {
        let short = size[0].min(size[1]) as f32;
        assert_eq!(scale(size), short / WIDTH_CM, "{size:?}");
    }
    assert_eq!(grid([390.0, 844.0]), (76, 164));
}
