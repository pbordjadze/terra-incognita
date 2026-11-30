//! What Terra's own demo says on the Earth, once, on a first launch (each toy's own take its place while it is open).

use toy_kit::info::{Demo, Stroke};

/// A fingertip touches the light at `at`, and its card comes up.
pub fn earth_demo(at: [f64; 2]) -> Demo {
    Demo::new(
        "Each light is a toy. Touch one to see it.",
        vec![Stroke::tap(0.6, at)],
    )
}
