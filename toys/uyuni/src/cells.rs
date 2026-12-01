//! Where the sinking sheets lie: the convection's field (salt.rs) wells up in round patches, and the salty
//! water goes down in the narrow sheets between them, joined into a closed polygonal network (Lasser et al.,
//! their Fig. 3e). Here each upwelling patch is found as a peak of the field, and the sheets are drawn as the
//! boundaries between neighbouring patches: every point of the ground belongs to the patch it is nearest, and
//! a sheet runs where two patches meet. That gives the straight-sided polygons the crust shows, finer than
//! the convection's own grid.

/// The peaks of an `n` by `n` periodic field above `floor`, in grid cells (fractional: a parabola through
/// each peak and its neighbours places it between cells).
pub fn peaks(u: &[f32], n: usize, floor: f32) -> Vec<[f32; 2]> {
    let at = |x: isize, y: isize| -> f32 {
        let (x, y) = (
            x.rem_euclid(n as isize) as usize,
            y.rem_euclid(n as isize) as usize,
        );
        u[y * n + x]
    };
    let mut out = Vec::new();
    for y in 0..n as isize {
        for x in 0..n as isize {
            let v = at(x, y);
            if v < floor {
                continue;
            }
            let mut top = true;
            'n: for dy in -1..=1 {
                for dx in -1..=1 {
                    if (dx, dy) != (0, 0) {
                        let w = at(x + dx, y + dy);
                        // ties go to the first in scan order, so a flat top gives one peak
                        if w > v || (w == v && (dy < 0 || (dy == 0 && dx < 0))) {
                            top = false;
                            break 'n;
                        }
                    }
                }
            }
            if top {
                let off = |a: f32, b: f32| {
                    let d = a - 2.0 * v + b;
                    if d < -1e-6 {
                        (0.5 * (a - b) / d).clamp(-0.5, 0.5)
                    } else {
                        0.0
                    }
                };
                let ox = off(at(x - 1, y), at(x + 1, y));
                let oy = off(at(x, y - 1), at(x, y + 1));
                out.push([x as f32 + ox, y as f32 + oy]);
            }
        }
    }
    out
}

/// The sheets on an `m` by `m` grid over the same square as the `n`-cell field the peaks came from: 1 on a
/// boundary between two patches, falling to 0 at `width` (in output cells) from it, times `k`; only the rows
/// `rows` are written, so the work can be spread over frames.
pub fn sheets(
    peaks: &[[f32; 2]],
    n: usize,
    m: usize,
    width: f32,
    k: f32,
    rows: std::ops::Range<usize>,
    out: &mut [f32],
) {
    let rows = rows.start.min(m)..rows.end.min(m);
    if peaks.len() < 2 || out.len() < m * m {
        for v in out.iter_mut().skip(rows.start * m).take(rows.len() * m) {
            *v = 0.0;
        }
        return;
    }
    let s = m as f32 / n as f32;
    let pts: Vec<[f32; 2]> = peaks.iter().map(|p| [p[0] * s, p[1] * s]).collect();
    // buckets of the peaks, so each point looks only near itself
    const B: usize = 8;
    let size = m as f32 / B as f32;
    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); B * B];
    for (i, p) in pts.iter().enumerate() {
        let bx = ((p[0] / size) as usize).min(B - 1);
        let by = ((p[1] / size) as usize).min(B - 1);
        buckets[by * B + bx].push(i);
    }
    let mf = m as f32;
    for y in rows {
        for x in 0..m {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let (bx, by) = ((px / size) as isize, (py / size) as isize);
            let (mut d1, mut d2) = (f32::MAX, f32::MAX);
            for dy in -1..=1isize {
                for dx in -1..=1isize {
                    let b = ((by + dy).rem_euclid(B as isize) as usize) * B
                        + (bx + dx).rem_euclid(B as isize) as usize;
                    for &i in &buckets[b] {
                        let mut ddx = (pts[i][0] - px).abs();
                        let mut ddy = (pts[i][1] - py).abs();
                        if ddx > mf * 0.5 {
                            ddx = mf - ddx;
                        }
                        if ddy > mf * 0.5 {
                            ddy = mf - ddy;
                        }
                        let d = (ddx * ddx + ddy * ddy).sqrt();
                        if d < d1 {
                            d2 = d1;
                            d1 = d;
                        } else if d < d2 {
                            d2 = d;
                        }
                    }
                }
            }
            if d2 == f32::MAX {
                out[y * m + x] = 0.0;
                continue;
            }
            // half the gap between the two nearest is the distance to the boundary between them
            let g = ((d2 - d1) * 0.5 / width).clamp(0.0, 1.0);
            out[y * m + x] = (1.0 - g) * (1.0 - g) * k;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_patches_meet_halfway() {
        let n = 64;
        let mut u = vec![0.0; n * n];
        u[4 * n + 24] = 1.0;
        u[4 * n + 40] = 1.0;
        let p = peaks(&u, n, 0.5);
        assert_eq!(p.len(), 2);
        let mut s = vec![0.0; n * n];
        sheets(&p, n, n, 1.0, 1.0, 0..n, &mut s);
        assert!(s[4 * n + 32] > 0.2, "{}", s[4 * n + 32]);
        assert!(s[4 * n + 25] < 0.01);
    }
}
