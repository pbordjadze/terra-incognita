//! The bow's optics: where each colour stands, from the refraction of moonlight in a drop of water.
//!
//! A ray that enters a round drop, reflects once inside and leaves is turned back toward where it came
//! from; the rays bunch at the angle of least deviation (Descartes, 1637), which for water is about 42°
//! from the point opposite the moon, so the bow is a circle of that radius round the antilunar point. A
//! ray that reflects twice bunches near 51° on the other side, its colours reversed: the second bow. No
//! ray leaves between the two at all, so the sky there is darker (Alexander's band), and the light that
//! misses the angle of least deviation falls inside the first bow, brightening it.
//!
//! Each colour has its own refractive index (water's dispersion), so its angle of least deviation, so its
//! own circle: red outside on the first bow, inside on the second. The angles here are computed from
//! the index, not typed in.

/// Water's refractive index at a wavelength (nm): a Cauchy fit, 1.3311 at 700 nm, 1.3328 at the sodium
/// line (589 nm), 1.3430 at 400 nm (the measured values are 1.3311, 1.3330 and 1.3435).
pub fn water_index(nm: f64) -> f64 {
    1.3240 + 3046.0 / (nm * nm)
}

/// The bow's radius (degrees from the antilunar point) for light that reflects `k` times inside a drop of
/// index `n`: the angle of least deviation. k = 1 the first bow (about 42°), k = 2 the second (about 51°).
pub fn bow_radius(n: f64, k: u32) -> f64 {
    let k = k as f64;
    // the angle of incidence that deviates least: cos² i = (n² − 1) / (k² + 2k)
    let cos_i = ((n * n - 1.0) / (k * k + 2.0 * k)).sqrt();
    let i = cos_i.acos();
    let r = (i.sin() / n).asin();
    // deviation D = 2(i − r) + k(π − 2r); the bow stands at |π − D| from the antilunar point (mod 2π)
    let d = 2.0 * (i - r) + k * (std::f64::consts::PI - 2.0 * r);
    let a = (d - std::f64::consts::PI).rem_euclid(2.0 * std::f64::consts::PI);
    a.min(2.0 * std::f64::consts::PI - a).to_degrees()
}

/// The bow's six colours, outside in on the first bow, each a colourist's paint: its wavelength (nm).
/// The paints are Paint by Moonlight's six pots, in the rainbow's order.
pub const COLOURS: [f64; 6] = [680.0, 610.0, 575.0, 530.0, 470.0, 420.0];

/// How many times wider the bow is drawn than it is (a true moonbow's colours span under two degrees,
/// a few pixels on a phone; a painter at Méliès's scale would never see them). Invented; SOURCES.md says.
pub const WIDEN: f64 = 5.0;

/// The moon's disc, degrees: every colour's circle is smeared by it.
pub const MOON_DEG: f64 = 0.52;

/// One band of colour as the colourists paint it: from `inner` to `outer` degrees from the antilunar point
/// (already widened).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub inner: f32,
    pub outer: f32,
}

/// The six bands of bow `k` (1 or 2), in the colourists' order (the pots' order: red's band first),
/// widened about the bow's middle by `WIDEN`.
pub fn bands(k: u32) -> [Band; 6] {
    let radius: Vec<f64> = COLOURS
        .iter()
        .map(|&nm| bow_radius(water_index(nm), k))
        .collect();
    let mid = (radius[0] + radius[5]) * 0.5;
    let widen = |a: f64| mid + (a - mid) * WIDEN;
    // each colour's circle is its own angle; a band runs halfway to its neighbours, the two ends a moon's
    // breadth past the last colour
    let step = (radius[5] - radius[0]) / 5.0;
    let mut out = [Band {
        inner: 0.0,
        outer: 0.0,
    }; 6];
    for c in 0..6 {
        let lo_neighbour = if c > 0 {
            radius[c - 1]
        } else {
            radius[0] - step
        };
        let hi_neighbour = if c < 5 {
            radius[c + 1]
        } else {
            radius[5] + step
        };
        let a = widen((radius[c] + lo_neighbour) * 0.5);
        let b = widen((radius[c] + hi_neighbour) * 0.5);
        let pad = MOON_DEG * 0.5;
        out[c] = Band {
            inner: (a.min(b) - if c == 0 && k == 2 { pad } else { 0.0 }) as f32,
            outer: (a.max(b) + if c == 0 && k == 1 { pad } else { 0.0 }) as f32,
        };
    }
    out
}

/// The first bow's middle and the second's (degrees), for the white bow the eye sees.
pub fn middles() -> [f32; 2] {
    let m = |k| {
        let r: f64 = COLOURS
            .iter()
            .map(|&nm| bow_radius(water_index(nm), k))
            .sum();
        (r / 6.0) as f32
    };
    [m(1), m(2)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_bow_is_about_42_degrees_red_outside() {
        let red = bow_radius(water_index(680.0), 1);
        let violet = bow_radius(water_index(420.0), 1);
        assert!((red - 42.3).abs() < 0.3, "red {red}");
        assert!((violet - 40.7).abs() < 0.4, "violet {violet}");
        assert!(red > violet);
    }

    #[test]
    fn the_second_bow_is_about_51_degrees_reversed() {
        let red = bow_radius(water_index(680.0), 2);
        let violet = bow_radius(water_index(420.0), 2);
        assert!((50.0..51.5).contains(&red), "red {red}");
        assert!((52.5..54.5).contains(&violet), "violet {violet}");
        assert!(red < violet);
    }

    #[test]
    fn bands_tile_the_bow_without_gaps() {
        for k in [1, 2] {
            let b = bands(k);
            for c in 0..5 {
                let (x, y) = (b[c], b[c + 1]);
                let touch = (x.inner - y.outer).abs().min((x.outer - y.inner).abs());
                assert!(touch < 1e-3, "bow {k} band {c} gap {touch}");
            }
        }
        let first = bands(1);
        assert!(
            first[0].outer > first[5].outer,
            "red outside on the first bow"
        );
        let second = bands(2);
        assert!(
            second[0].outer < second[5].outer,
            "red inside on the second bow"
        );
    }
}
