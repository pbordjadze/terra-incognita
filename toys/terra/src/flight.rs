//! The camera on its way somewhere: a flight from one view to another, eased, along the great circle.

use crate::card;
use toy_kit::Camera;

/// The camera on its way somewhere (a light brought above its card, a gathering come down toward).
#[derive(Clone, Copy)]
pub(crate) struct Flight {
    pub(crate) from: Camera,
    pub(crate) to: Camera,
    pub(crate) t0: f64,
    pub(crate) dur: f64,
}

pub(crate) fn ease(u: f64) -> f64 {
    card::ease(u)
}

/// A camera on the way from `a` to `b` (`u` 0..1, eased): the centre along the great circle, the zoom
/// in its logarithm.
pub(crate) fn fly(a: Camera, b: Camera, u: f64) -> Camera {
    let e = ease(u);
    let (pa, pb) = (
        toy_kit::LonLat::new(a.lon, a.lat).to_xyz(),
        toy_kit::LonLat::new(b.lon, b.lat).to_xyz(),
    );
    let w = (pa[0] * pb[0] + pa[1] * pb[1] + pa[2] * pb[2])
        .clamp(-1.0, 1.0)
        .acos();
    let ll = if w < 1e-6 {
        toy_kit::LonLat::new(b.lon, b.lat)
    } else {
        let (sa, sb) = (((1.0 - e) * w).sin() / w.sin(), (e * w).sin() / w.sin());
        toy_kit::LonLat::from_xyz([
            pa[0] * sa + pb[0] * sb,
            pa[1] * sa + pb[1] * sb,
            pa[2] * sa + pb[2] * sb,
        ])
    };
    Camera {
        lon: ll.lon,
        lat: ll.lat,
        zoom: (a.zoom.ln() * (1.0 - e) + b.zoom.ln() * e).exp(),
        roll: a.roll * (1.0 - e) + b.roll * e,
    }
}
