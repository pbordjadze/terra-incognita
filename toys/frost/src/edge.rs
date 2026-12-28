//! A melt's edge, for the frost that heals it: a point just inside it, at random, and a finger's way kept
//! short enough to walk.

/// The most points a finger's way keeps (one every eight points moved); past it, every other one goes. A long
/// scribble kept them all, and each lift and heal walked them all for every point it tried.
pub const MOST: usize = 2048;

/// How far the print's edge wanders with the angle `a` from a melt of radius `r`, as frost.wgsl's
/// melt_radius has it.
fn wob(a: f64, r: f64) -> f64 {
    r * (1.0
        + 0.16 * (3.0 * a + 1.7).sin()
        + 0.10 * (5.0 * a + 3.4).sin()
        + 0.07 * (8.0 * a + 5.27).sin())
}

/// The furthest `wob` reaches past `r` (1 + 0.16 + 0.10 + 0.07, and a little for rounding).
const WOB_MOST: f64 = 1.34;

/// A point just inside a melt's edge (`inset` points in), at random (`rand` in 0..1), and the index of the
/// way's point it was taken from: a point deeper inside another part of the stroke is not on its edge.
pub fn point(
    path: &[[f64; 3]],
    inset: f64,
    mut rand: impl FnMut() -> f64,
) -> Option<([f64; 2], usize)> {
    if path.is_empty() {
        return None;
    }
    for _ in 0..10 {
        let k = ((rand() * path.len() as f64) as usize).min(path.len() - 1);
        let a = rand() * std::f64::consts::TAU - std::f64::consts::PI;
        let c = path[k];
        let d = wob(a, c[2]) - inset;
        if d < 3.0 {
            continue;
        }
        let p = [c[0] + d * a.cos(), c[1] + d * a.sin()];
        if !deeper(path, p, inset + 1.5) {
            return Some((p, k));
        }
    }
    None
}

/// Whether any of the way's melts reaches more than `depth` past `p`. A melt too far to reach it is passed
/// over before its edge's angle is worked out (the answer is the same: it can't be deeper).
fn deeper(path: &[[f64; 3]], p: [f64; 2], depth: f64) -> bool {
    path.iter().any(|q| {
        let dist = (p[0] - q[0]).hypot(p[1] - q[1]);
        WOB_MOST * q[2].max(0.0) - dist > depth
            && wob((p[1] - q[1]).atan2(p[0] - q[0]), q[2]) - dist > depth
    })
}

/// Keeps a finger's way (and the widest its melt was at each point, which may run a point or two behind)
/// under `MOST`: past it, every other point goes, its width kept by the one that stays. The way's last
/// point stays.
pub fn thin(path: &mut Vec<[f64; 2]>, radii: &mut Vec<f64>) {
    if path.len() <= MOST {
        return;
    }
    let last = path.len() - 1;
    let mut i = 0;
    path.retain(|_| {
        let keep = i % 2 == 0 || i == last;
        i += 1;
        keep
    });
    let mut merged = Vec::with_capacity(radii.len() / 2 + 1);
    for (j, pair) in radii.chunks(2).enumerate() {
        if 2 * j == last + 1 {
            break;
        }
        merged.push(pair.iter().copied().fold(f64::MIN, f64::max));
    }
    merged.truncate(path.len());
    *radii = merged;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rng(mut s: u64) -> impl FnMut() -> f64 {
        move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    /// The old walk: every melt's edge worked out at every point tried.
    fn deeper_whole(path: &[[f64; 3]], p: [f64; 2], depth: f64) -> bool {
        path.iter()
            .map(|q| wob((p[1] - q[1]).atan2(p[0] - q[0]), q[2]) - (p[0] - q[0]).hypot(p[1] - q[1]))
            .fold(f64::MIN, f64::max)
            > depth
    }

    /// Passing over the far melts answers as the whole walk did, point for point.
    #[test]
    fn the_short_walk_answers_as_the_whole_one() {
        let mut r = rng(7);
        let path: Vec<[f64; 3]> = (0..400)
            .map(|i| {
                let a = i as f64 * 0.05;
                [
                    200.0 + a.cos() * 150.0 + r() * 9.0,
                    300.0 + (a * 1.3).sin() * 220.0,
                    30.0 + r() * 42.0,
                ]
            })
            .collect();
        let mut differ = 0;
        for _ in 0..20_000 {
            let p = [r() * 500.0, r() * 700.0];
            let depth = r() * 20.0;
            if deeper(&path, p, depth) != deeper_whole(&path, p, depth) {
                differ += 1;
            }
        }
        assert_eq!(differ, 0);
    }

    /// A scribble of a few minutes (40,000 points of way) is held under `MOST`, its widths beside it, its last
    /// point kept, and a point on its edge still found (steam press: reading 2).
    #[test]
    fn a_long_scribble_is_kept_short() {
        let (mut path, mut radii) = (vec![[0.0, 0.0]], vec![30.0]);
        for i in 1..40_000 {
            let a = i as f64 * 0.013;
            path.push([400.0 + a.cos() * 300.0, 400.0 + (a * 1.7).sin() * 300.0]);
            if i % 3 != 0 {
                radii.resize(path.len(), 30.0 + (i % 40) as f64);
            }
            thin(&mut path, &mut radii);
            assert!(path.len() <= MOST && radii.len() <= path.len());
        }
        assert_eq!(*path.last().unwrap(), {
            let a = 39_999.0 * 0.013_f64;
            [400.0 + a.cos() * 300.0, 400.0 + (a * 1.7).sin() * 300.0]
        });
        assert!(radii.iter().all(|r| (30.0..70.0).contains(r)));
        let way: Vec<[f64; 3]> = path
            .iter()
            .zip(&radii)
            .map(|(p, r)| [p[0], p[1], *r])
            .collect();
        let mut r = rng(3);
        assert!((0..20).any(|_| point(&way, 1.0, &mut r).is_some()));
    }
}
