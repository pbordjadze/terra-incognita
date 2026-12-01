//! The eye and the sky's light: what a human eye can see against a sky of a given brightness, after Andrew
//! Crumey, "Human contrast threshold and astronomical visibility", MNRAS 442 (2014) 2600 (SOURCES.md), and the
//! natural night sky it starts from. Luminance is in candelas a square metre throughout; the sky's surface
//! brightness in V magnitudes a square arcsecond (Crumey's conversion, `mu = -2.5 log10 B + 12.58`).

/// The natural sky at the zenith on a clear moonless night, from 2,600 m (airglow, zodiacal light and the
/// unresolved stars: Crumey takes 21.83 mag/arcsec² as "a truly dark sky").
pub const NATURAL_ZENITH: f32 = 2.0e-4;
/// The observer's field factor (Crumey's F: 1 is an experienced observer at a dark site, 2 his "notional" typical one).
const FIELD_F: f32 = 1.0;
/// Extinction at Flagstaff's height, V magnitudes an airmass (a dry site at 2,100 to 2,600 m; my reading).
pub const EXTINCTION: f32 = 0.17;

/// Surface brightness (mag/arcsec²) of a luminance.
pub fn mu(b: f32) -> f32 {
    -2.5 * b.max(1e-9).log10() + 12.58
}

/// Luminance of a surface brightness.
pub fn lum(mu: f32) -> f32 {
    10f32.powf((12.58 - mu) / 2.5)
}

/// The natural sky at altitude `alt` (degrees): brighter toward the horizon, where the eye looks through more
/// airglow (van Rhijn's layer; 21.83 at the zenith to about 21.0 at the horizon, my fit).
pub fn natural(alt: f32) -> f32 {
    let s = alt.max(0.0).to_radians().sin();
    NATURAL_ZENITH * (1.0 + 1.15 * (1.0 - s).powi(3))
}

/// The faintest star (V) an eye adapted to a background of surface brightness `mu` sees: Crumey's linear fits
/// to his model (eqs. 55, 90, 91), F = 2; brighter than 18 mag/arcsec² the 18–20 fit is carried on.
pub fn limiting_magnitude(mu: f32) -> f32 {
    let f = 2.5 * FIELD_F.log10();
    let m = if mu >= 22.0 {
        0.426 * mu - 2.365
    } else if mu >= 19.75 {
        0.383 * mu - 1.44
    } else {
        0.27 * mu + 0.8
    };
    m - f
}

/// The faintest wide glow (luminance added to the background) the eye sees against background `mu`: Crumey's
/// limiting surface brightness for a large target, his Table 1's supplement (17.13 at 19.25 mag/arcsec² to
/// 18.06 at 22, near linear) added to the point-source limit.
pub fn glow_threshold(mu: f32) -> f32 {
    let sup = 17.13 + (mu.clamp(16.0, 22.5) - 19.25) * 0.338;
    lum(limiting_magnitude(mu) + sup)
}

/// Airmass toward altitude `alt` degrees (Kasten & Young 1989).
pub fn airmass(alt: f32) -> f32 {
    let h = alt.max(-0.5);
    1.0 / (h.to_radians().sin() + 0.50572 * (h + 6.07995).powf(-1.6364))
}

/// How much of the scotopic (rod) vision is at work at an adaptation luminance: all of it below 0.005 cd/m²,
/// none above 5 (the mesopic range, CIE 2010, as Crumey gives it), log-linear between.
pub fn scotopic(b: f32) -> f32 {
    let x = (b.max(1e-9).log10() - 0.005f32.log10()) / (5f32.log10() - 0.005f32.log10());
    1.0 - x.clamp(0.0, 1.0)
}

/// A star's altitude and azimuth (degrees) from its right ascension and declination (degrees), the local
/// sidereal time (hours) and the latitude (degrees).
pub fn alt_az(ra: f32, dec: f32, lst_h: f64, lat: f32) -> (f32, f32) {
    let ha = ((lst_h * 15.0) as f32 - ra).to_radians();
    let (d, l) = (dec.to_radians(), lat.to_radians());
    let s = d.sin() * l.sin() + d.cos() * l.cos() * ha.cos();
    let alt = s.clamp(-1.0, 1.0).asin();
    let az = (-d.cos() * ha.sin()).atan2(d.sin() * l.cos() - d.cos() * l.sin() * ha.cos());
    (alt.to_degrees(), az.to_degrees())
}

/// The same for the shaders: `natural_sky(alt)`, `lum_mu`, `mu_lum`, `limiting(mu)`, `glow_threshold(mu)`,
/// `airmass(alt)`.
pub const WGSL: &str = r#"
const NATURAL_ZENITH = 2.0e-4;
fn mu_lum(b: f32) -> f32 { return -2.5 * log2(max(b, 1e-9)) * 0.30103 + 12.58; }
fn lum_mu(m: f32) -> f32 { return exp2((12.58 - m) / 2.5 * 3.321928); }
fn natural_sky(alt: f32) -> f32 {
  let s = sin(radians(max(alt, 0.0)));
  let k = 1.0 - s;
  return NATURAL_ZENITH * (1.0 + 1.15 * k * k * k);
}
fn limiting(m: f32) -> f32 {
  let f = 2.5 * 0.30103;
  var r = 0.27 * m + 0.8;
  if (m >= 19.75) { r = 0.383 * m - 1.44; }
  if (m >= 22.0) { r = 0.426 * m - 2.365; }
  return r - f;
}
fn glow_threshold(m: f32) -> f32 {
  let sup = 17.13 + (clamp(m, 16.0, 22.5) - 19.25) * 0.338;
  return lum_mu(limiting(m) + sup);
}
fn airmass(alt: f32) -> f32 {
  let h = max(alt, -0.5);
  return 1.0 / (sin(radians(h)) + 0.50572 * pow(h + 6.07995, -1.6364));
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dark_sky_shows_seventh_magnitude_and_a_bright_sky_less() {
        // Crumey: 21.83 mag/arcsec² gives 6.93 - 2.5 log F, 6.93 for F = 1
        assert!((limiting_magnitude(21.83) - 6.93).abs() < 0.05);
        assert!(limiting_magnitude(18.0) < 6.0);
        assert!(limiting_magnitude(18.0) > limiting_magnitude(16.0));
        assert!((mu(lum(20.5)) - 20.5).abs() < 1e-3);
    }

    #[test]
    fn the_milky_way_fades_as_the_sky_brightens() {
        // a glow of fixed brightness is above the threshold on a dark sky and below it on a city's (the large-target
        // threshold is a contrast of a few per cent, so the band goes only under a bright sky)
        let band = lum(21.2);
        assert!(band > glow_threshold(21.8));
        assert!(band < glow_threshold(16.0));
        assert!(glow_threshold(18.5) / lum(18.5) < glow_threshold(21.8) / lum(21.8));
    }

    #[test]
    fn polaris_stands_at_the_latitude() {
        let (alt, az) = alt_az(37.95, 89.26, 5.0, 35.16);
        assert!((alt - 35.16).abs() < 1.0 && (az.abs() < 2.0 || (az.abs() - 360.0).abs() < 2.0));
        assert!(airmass(90.0) < 1.01 && airmass(5.0) > 9.0);
        assert!(scotopic(1e-4) > 0.99 && scotopic(10.0) < 0.01);
    }
}
