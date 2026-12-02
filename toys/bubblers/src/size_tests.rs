//! The beach's grid stays bounded however thin the window: a sliver one point wide doesn't make tens of
//! millions of cells (nor a texture past the GPU's limits), and a phone's or an iPad's beach is as before.
use super::*;

fn grid(size: [f64; 2]) -> (usize, usize) {
    let k = size[0] as f32 / WIDTH_CM;
    let beach = beach::Beach::new(WIDTH_CM, beach_height(size, k), 1);
    (beach.gw, beach.gh)
}

#[test]
fn a_sliver_of_a_window_keeps_a_small_grid() {
    for size in [[1.0f64, 2532.0], [2532.0, 1.0], [1.0, 1.0e5]] {
        let (gw, gh) = grid(size);
        assert!(gw <= 120 && gh <= 480, "{size:?}: {gw} by {gh}");
    }
}

#[test]
fn ordinary_screens_are_as_before() {
    for size in [
        [390.0f64, 844.0],
        [844.0, 390.0],
        [1024.0, 1366.0],
        [1920.0, 1080.0],
    ] {
        let k = size[0] as f32 / WIDTH_CM;
        assert_eq!(beach_height(size, k), size[1] as f32 / k, "{size:?}");
    }
}
