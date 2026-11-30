//! The globe's geometry, the date, a demo's strokes and a shake, held to their invariants.

use super::{each, near, Rng};
use crate::info::Stroke;
use crate::model::{Camera, Clock, Disc, LonLat};
use crate::shake::Shake;

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// A place anywhere, the poles and the date line among them now and then.
fn place(r: &mut Rng) -> LonLat {
    let lon = match r.below(10) {
        0 => 180.0,
        1 => -180.0,
        _ => r.range(-180.0, 180.0),
    };
    let lat = match r.below(12) {
        0 => 90.0,
        1 => -90.0,
        2 => 90.0 - 1e-9,
        _ => r.range(-90.0, 90.0),
    };
    LonLat::new(lon, lat)
}

/// A camera anywhere, looking at a pole now and then, turned any way, near or far.
fn camera(r: &mut Rng) -> Camera {
    let p = place(r);
    Camera {
        lon: p.lon,
        lat: p.lat,
        zoom: r.tame(0.3, 40.0),
        roll: if r.chance(0.3) {
            0.0
        } else {
            r.range(-360.0, 360.0)
        },
    }
}

/// A rotation's columns: unit length, at right angles, right-handed.
fn is_rotation(m: [[f64; 3]; 3], tol: f64) -> bool {
    let unit = m.iter().all(|c| (dot(*c, *c) - 1.0).abs() <= tol);
    let square = dot(m[0], m[1]).abs() <= tol
        && dot(m[1], m[2]).abs() <= tol
        && dot(m[0], m[2]).abs() <= tol;
    unit && square && near(cross(m[0], m[1]), m[2], tol)
}

#[test]
fn a_place_survives_the_round_trip_through_its_vector() {
    each("lonlat xyz", 20_000, |r| {
        let p = place(r);
        let v = p.to_xyz();
        assert!(
            (dot(v, v) - 1.0).abs() < 1e-12,
            "{p:?} is off the unit sphere"
        );
        let q = LonLat::from_xyz(v);
        assert!((q.lat - p.lat).abs() < 1e-6, "{p:?} came back as {q:?}");
        // the longitude is the same place (at a pole any longitude is)
        if p.lat.abs() < 90.0 - 1e-6 {
            let d = (q.lon - p.lon).rem_euclid(360.0);
            assert!(d.min(360.0 - d) < 1e-6, "{p:?} came back as {q:?}");
        }
        // and any vector, of any length, reads as a place on the globe
        let w = [r.wild(-5.0, 5.0), r.wild(-5.0, 5.0), r.wild(-5.0, 5.0)];
        let q = LonLat::from_xyz(w);
        if w.iter().all(|x| x.is_finite() && x.abs() < 1e100) {
            assert!(
                q.lat.is_finite() && q.lon.is_finite(),
                "{w:?} read as {q:?}"
            );
            assert!((-90.0..=90.0).contains(&q.lat) && (-180.0..=180.0).contains(&q.lon));
        }
    });
}

#[test]
fn a_longitude_folds_into_its_one_turn() {
    each("normalized", 50_000, |r| {
        let p = LonLat::new(r.wild(-1e6, 1e6), r.wild(-200.0, 200.0));
        let n = p.normalized();
        if p.lon.is_finite() && p.lon.abs() < 1e15 {
            assert!(
                (-180.0..180.0).contains(&n.lon),
                "{} folded to {}",
                p.lon,
                n.lon
            );
            let d = (n.lon - p.lon).rem_euclid(360.0);
            assert!(
                d.min(360.0 - d) < 1e-6 * p.lon.abs().max(1.0),
                "{} folded to {}",
                p.lon,
                n.lon
            );
        }
        if !p.lat.is_nan() {
            assert!((-90.0..=90.0).contains(&n.lat));
        }
    });
}

#[test]
fn distance_is_a_distance() {
    each("distance", 20_000, |r| {
        let (a, b, c) = (place(r), place(r), place(r));
        let (ab, ba) = (a.distance_m(b), b.distance_m(a));
        assert!(
            ab.is_finite() && ab >= 0.0 && (ab - ba).abs() < 1e-6,
            "{a:?} {b:?}"
        );
        assert!(ab <= std::f64::consts::PI * crate::EARTH_RADIUS_M + 1e-3);
        assert!(a.distance_m(a) < 1.0, "{a:?} from itself");
        // the triangle inequality, to a few millimetres
        assert!(a.distance_m(c) <= ab + b.distance_m(c) + 0.01);
    });
}

#[test]
fn a_camera_is_a_rotation_and_reads_back_as_itself() {
    each("camera", 20_000, |r| {
        let cam = camera(r);
        let m = cam.rotation();
        assert!(is_rotation(m, 1e-12), "{cam:?}: {m:?}");
        let back = Camera::from_rotation(m, cam.zoom);
        // the same picture (a pole's longitude may come back as any, the roll making up the rest)
        assert!(
            near(back.rotation().concat_rows(), m.concat_rows(), 1e-9),
            "{cam:?} came back as {back:?}"
        );
        assert_eq!(back.zoom, cam.zoom);
        // world and view are each other's inverse
        let w = place(r).to_xyz();
        assert!(near(cam.world(cam.view(w)), w, 1e-12));
    });
}

#[test]
fn a_turn_is_undone_by_its_opposite_and_never_drifts() {
    each("turned", 5_000, |r| {
        let cam = camera(r);
        let axis = [r.wild(-1.0, 1.0), r.wild(-1.0, 1.0), r.range(-1.0, 1.0)];
        let angle = r.wild(-4.0, 4.0);
        let t = cam.turned(axis, angle);
        let fine = axis.iter().all(|x| x.is_finite() && x.abs() < 1e100) && angle.is_finite();
        if !fine {
            return;
        }
        assert!(
            is_rotation(t.rotation(), 1e-9),
            "{cam:?} turned {axis:?} {angle}: {t:?}"
        );
        // (to a hundred-millionth of a turn: a camera read back within a hair of a pole loses a little to
        // asin's slope there, a millimetre of the Earth)
        let back = t.turned(axis, -angle);
        assert!(
            near(
                back.rotation().concat_rows(),
                cam.rotation().concat_rows(),
                1e-7
            ),
            "{cam:?} turned {axis:?} by {angle} and back: {back:?}"
        );
        // a drag's many small turns (a minute of a finger at 60 Hz) stay a rotation, and finite
        let mut c = cam;
        for _ in 0..3600 {
            c = c.turned(
                [r.range(-1.0, 1.0), r.range(-1.0, 1.0), 0.0],
                r.range(-0.05, 0.05),
            );
        }
        assert!(is_rotation(c.rotation(), 1e-9), "drifted: {c:?}");
        assert!(c.lon.is_finite() && c.lat.is_finite() && c.roll.is_finite());
    });
}

#[test]
fn a_place_on_the_disc_is_found_again_under_its_point() {
    each("disc", 20_000, |r| {
        let cam = camera(r);
        let disc = Disc {
            cx: r.range(0.0, 1400.0),
            cy: r.range(0.0, 1400.0),
            r: r.tame(10.0, 4000.0),
        };
        let p = place(r);
        let (s, facing) = disc.project(&cam, p);
        assert!(
            s[0].is_finite() && s[1].is_finite() && (-1.0..=1.0).contains(&facing.clamp(-1.0, 1.0))
        );
        if facing > 1e-3 {
            let q = disc
                .unproject(&cam, s[0], s[1])
                .unwrap_or_else(|| panic!("{p:?} faces at {s:?} but nothing is under it"));
            assert!(p.distance_m(q) < 1.0, "{p:?} at {s:?} unprojected to {q:?}");
        }
        // off the disc is nothing; any point at all never panics
        let (x, y) = (r.wild(-1e4, 1e4), r.wild(-1e4, 1e4));
        if let Some(q) = disc.unproject(&cam, x, y) {
            assert!(
                q.lon.is_finite() && q.lat.is_finite(),
                "[{x}, {y}] read as {q:?}"
            );
        }
    });
}

#[test]
fn any_day_has_a_month_and_a_date() {
    each("clock", 50_000, |r| {
        let c = Clock {
            day: r.wild(-1e7, 1e7),
            running: r.chance(0.5),
            rate: 1.0,
        };
        let (a, b, f) = c.months();
        let (m, d) = c.calendar();
        assert!(a < 12 && b == (a + 1) % 12, "{c:?}: {a} {b}");
        assert!(
            (1..=12).contains(&m) && (1..=31).contains(&d),
            "{c:?}: {m}/{d}"
        );
        if c.day.is_finite() && c.day.abs() < 1e12 {
            assert!((0.0..1.0).contains(&f), "{c:?}: {f}");
            assert!((0.0..365.25).contains(&c.year_day()), "{c:?}");
        }
    });
}

#[test]
fn a_stroke_stays_on_its_path() {
    each("stroke", 20_000, |r| {
        let n = r.below(6);
        let path: Vec<[f64; 2]> = (0..n)
            .map(|_| [r.range(-100.0, 1500.0), r.range(-100.0, 1500.0)])
            .collect();
        let s = Stroke {
            start: r.range(0.0, 3.0),
            seconds: r.wild(0.0, 3.0),
            path: path.clone(),
        };
        let u = r.wild(-1.0, 2.0);
        let p = s.at(u);
        if path.is_empty() || u.is_nan() {
            return;
        }
        let lo = |k: usize| path.iter().map(|q| q[k]).fold(f64::INFINITY, f64::min);
        let hi = |k: usize| path.iter().map(|q| q[k]).fold(f64::NEG_INFINITY, f64::max);
        for k in 0..2 {
            assert!(
                p[k] >= lo(k) - 1e-9 && p[k] <= hi(k) + 1e-9,
                "{path:?} at {u}: {p:?}"
            );
        }
        // it starts where it starts and ends where it ends
        assert!(near(s.at(0.0), path[0], 1e-9) && near(s.at(1.0), path[n - 1], 1e-9));
    });
}

#[test]
fn a_shake_lands_once_a_rest_whatever_the_motion() {
    each("shake", 2_000, |r| {
        let mut s = Shake::default();
        let mut t = r.range(0.0, 1e6);
        let mut landed: Vec<f64> = Vec::new();
        for _ in 0..600 {
            let a = [r.wild(-4.0, 4.0), r.wild(-4.0, 4.0), r.wild(-4.0, 4.0)];
            if s.sample(a, t) {
                landed.push(t);
            }
            if r.chance(0.01) && s.cooled(t) {
                landed.push(t);
            }
            t += r.range(0.0, 0.05);
        }
        for w in landed.windows(2) {
            assert!(
                w[1] - w[0] >= 1.2 - 1e-9,
                "two shakes {:.3} s apart",
                w[1] - w[0]
            );
        }
    });
}

/// A 3x3's columns as one row of nine (for `near`).
trait Rows {
    fn concat_rows(&self) -> [f64; 9];
}

impl Rows for [[f64; 3]; 3] {
    fn concat_rows(&self) -> [f64; 9] {
        let mut o = [0.0; 9];
        for (i, c) in self.iter().enumerate() {
            o[i * 3..i * 3 + 3].copy_from_slice(c);
        }
        o
    }
}

#[test]
fn a_number_saved_comes_back_exactly() {
    // what a toy saves is JSON text (`Toy::save`): every number given back must be the number it was, or a
    // save given back drifts each time the app goes away (Murmuration's clock moved by its last digit)
    each("saves", 200_000, |r| {
        let x = match r.below(4) {
            0 => r.range(-1e3, 1e3),
            1 => f64::from_bits(r.next()),
            2 => r.range(-1.0, 1.0) * 10f64.powi(r.below(600) as i32 - 300),
            _ => (r.range(-1e6, 1e6) as f32) as f64,
        };
        if !x.is_finite() {
            return;
        }
        let s = serde_json::to_string(&x).unwrap();
        let back: f64 = serde_json::from_str(&s).unwrap();
        assert_eq!(
            back.to_bits(),
            x.to_bits(),
            "{x:e} saved as {s} came back {back:e}"
        );
        let f = x as f32;
        if f.is_finite() {
            let s = serde_json::to_string(&f).unwrap();
            let back: f32 = serde_json::from_str(&s).unwrap();
            assert_eq!(
                back.to_bits(),
                f.to_bits(),
                "{f:e} saved as {s} came back {back:e}"
            );
        }
    });
}
