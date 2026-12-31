//! The mate's pen: the log's columns ruled by hand against a rule, and each day's date written in its
//! column, in iron-gall ink that has browned. A log entry "will start with the day of the week and date"
//! (New Bedford Whaling Museum, SOURCES.md); this log keeps the month and the day in two narrow columns, the
//! month written only when it changes, as a ledger leaves a ditto blank.
//!
//! A broad nib, held at a slant: a stroke is thick where it runs across the nib's edge and thin along it.
//! The pen is put down with a little more ink (a blot's start), runs drier along a stroke, and skips a
//! little on the paper's grain. Everything is drawn into the page's own ink sheet, so the shader shows the
//! pen and the stamps alike.

use crate::designs::path;
use crate::noise::{value, Rng};
use crate::press::Sheet;

/// How browned the pen's ink is (iron gall goes from blue-black to brown).
const AGE: f32 = 0.92;
/// The nib's angle (radians from the page's x axis).
const NIB: f32 = 0.70;

/// A piece of the pen's work, done a few a frame.
#[derive(Clone, Copy, Debug)]
pub enum Work {
    Rule {
        a: [f32; 2],
        b: [f32; 2],
        ink: f32,
        seed: u64,
    },
    Write {
        n: u32,
        at: [f32; 2],
        size: f32,
        seed: u64,
    },
    /// a ruled break where days were passed over: a wavering stroke from `a` to `b`
    Wave { a: [f32; 2], b: [f32; 2], seed: u64 },
}

impl Work {
    pub fn on(&self, sheet: &mut Sheet) {
        match *self {
            Work::Rule { a, b, ink, seed } => rule(sheet, a, b, ink, seed),
            Work::Write { n, at, size, seed } => write(sheet, n, at, size, seed),
            Work::Wave { a, b, seed } => wave(sheet, a, b, seed),
        }
    }
}

/// One stroke of the pen, in points on the page.
fn stroke(sheet: &mut Sheet, pts: &[[f32; 2]], broad: f32, thin: f32, ink: f32, seed: u64) {
    if pts.len() < 2 {
        return;
    }
    let mut r = Rng::new(seed);
    let px = 1.0 / sheet.pt;
    let nib = [NIB.cos(), NIB.sin()];
    let mut len = 0.0;
    for w in pts.windows(2) {
        len += ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt();
    }
    let len = len.max(1e-3);
    let mut run = 0.0;
    let wet = ink * r.range(0.9, 1.05);
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if l < 1e-4 {
            continue;
        }
        let dir = [d[0] / l, d[1] / l];
        let across = (dir[0] * nib[1] - dir[1] * nib[0]).abs();
        let steps = (l * px * 1.2).ceil().max(1.0) as usize;
        for s in 0..steps {
            let k = s as f32 / steps as f32;
            let at = [a[0] + d[0] * k, a[1] + d[1] * k];
            let u = (run + l * k) / len;
            // put down wetter, lifted thinner, drier along the way
            let taper = (u / 0.08)
                .min(1.0)
                .min(((1.0 - u) / 0.12).min(1.0))
                .max(0.35);
            let blot = 1.0 + 0.5 * (1.0 - u / 0.05).max(0.0);
            let width = (thin + broad * across) * taper * blot;
            let dens = wet * (1.0 - 0.25 * u);
            dot(sheet, at, width * 0.5, dens);
        }
        run += l;
    }
}

/// A round mark of the pen's ink at `c` (points), radius `r` (points).
fn dot(sheet: &mut Sheet, c: [f32; 2], r: f32, dens: f32) {
    let px = 1.0 / sheet.pt;
    let cx = (c[0] - sheet.origin[0]) * px;
    let cy = (c[1] - sheet.origin[1]) * px;
    let rp = (r * px).max(0.45);
    let x0 = (cx - rp - 1.0).floor().max(0.0) as usize;
    let y0 = (cy - rp - 1.0).floor().max(0.0) as usize;
    let x1 = ((cx + rp + 1.0).ceil().max(0.0) as usize).min(sheet.w);
    let y1 = ((cy + rp + 1.0).ceil().max(0.0) as usize).min(sheet.h);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    for y in y0..y1 {
        for x in x0..x1 {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let cover = (rp - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0);
            if cover <= 0.0 {
                continue;
            }
            let pt = [
                sheet.origin[0] + x as f32 * sheet.pt,
                sheet.origin[1] + y as f32 * sheet.pt,
            ];
            // the nib skips a little over the paper's grain
            let skip = 1.0 - 0.35 * value(pt[0] * 1.1, pt[1] * 2.3, 0x7E7).powi(3);
            let a = (dens * cover * skip).clamp(0.0, 1.0);
            let i = y * sheet.w + x;
            let d0 = sheet.dens[i] as f32 / 255.0;
            if a > d0 {
                sheet.dens[i] = (a * 255.0).round() as u8;
                sheet.age[i] = (AGE * 255.0) as u8;
            }
        }
    }
    sheet.mark([x0, y0, x1, y1]);
}

/// A line ruled against the rule from `a` to `b` (points): nearly straight, the pen's pressure wandering,
/// sometimes running a little past its end.
pub fn rule(sheet: &mut Sheet, a: [f32; 2], b: [f32; 2], ink: f32, seed: u64) {
    let mut r = Rng::new(seed);
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
    let n = [-d[1] / l, d[0] / l];
    let over = if r.unit() < 0.3 {
        r.range(1.0, 4.0)
    } else {
        0.0
    };
    let start = -r.range(0.0, 1.5);
    let end = l + over;
    let bow = r.signed() * 0.35;
    let steps = ((end - start) / 6.0).ceil().max(2.0) as usize;
    let pts: Vec<[f32; 2]> = (0..=steps)
        .map(|i| {
            let s = start + (end - start) * i as f32 / steps as f32;
            let k = s / l;
            let off = bow * 4.0 * k * (1.0 - k) + 0.12 * r.signed();
            [
                a[0] + d[0] / l * s + n[0] * off,
                a[1] + d[1] / l * s + n[1] * off,
            ]
        })
        .collect();
    stroke(sheet, &pts, 0.3, 0.55, ink, seed ^ 0x2B1E);
}

/// The keeper's mark for days passed over with nothing to log: a long free wavering stroke between the
/// break's two rules, as a ledger strikes out the space it skips.
pub fn wave(sheet: &mut Sheet, a: [f32; 2], b: [f32; 2], seed: u64) {
    let mut r = Rng::new(seed);
    let l = (b[0] - a[0]).abs().max(1.0);
    let n = (l / 2.0).ceil() as usize;
    let waves = (l / r.range(15.0, 19.0)).round().max(2.0);
    let amp = r.range(1.3, 1.7);
    let ph = r.range(0.0, std::f32::consts::TAU);
    let pts: Vec<[f32; 2]> = (0..=n)
        .map(|i| {
            let k = i as f32 / n as f32;
            let w = (k * waves * std::f32::consts::TAU + ph).sin();
            [
                a[0] + (b[0] - a[0]) * k,
                a[1] + (b[1] - a[1]) * k + amp * w + 0.15 * r.signed(),
            ]
        })
        .collect();
    stroke(sheet, &pts, 0.55, 0.45, 0.8, seed ^ 0x3A7E);
}

/// The figures' strokes, in a box 0.62 wide and 1 high (y down), each a list of points for a smooth path.
fn figure(d: u8) -> &'static [&'static [[f32; 2]]] {
    match d {
        0 => &[&[
            [0.36, 0.0],
            [0.08, 0.25],
            [0.05, 0.72],
            [0.28, 1.0],
            [0.55, 0.75],
            [0.58, 0.25],
            [0.36, 0.0],
            [0.2, 0.12],
        ]],
        1 => &[&[[0.12, 0.22], [0.38, 0.0], [0.33, 0.55], [0.3, 1.0]]],
        2 => &[&[
            [0.06, 0.24],
            [0.28, 0.0],
            [0.56, 0.12],
            [0.52, 0.42],
            [0.05, 0.98],
            [0.35, 0.92],
            [0.62, 0.97],
        ]],
        3 => &[&[
            [0.06, 0.14],
            [0.32, 0.0],
            [0.58, 0.18],
            [0.3, 0.46],
            [0.6, 0.7],
            [0.38, 1.0],
            [0.04, 0.88],
        ]],
        4 => &[
            &[[0.44, 0.0], [0.04, 0.68], [0.36, 0.66], [0.64, 0.64]],
            &[[0.5, 0.3], [0.44, 0.7], [0.4, 1.0]],
        ],
        5 => &[
            &[
                [0.18, 0.04],
                [0.1, 0.46],
                [0.42, 0.38],
                [0.6, 0.66],
                [0.36, 1.0],
                [0.04, 0.86],
            ],
            &[[0.18, 0.04], [0.42, 0.02], [0.64, 0.0]],
        ],
        6 => &[&[
            [0.56, 0.04],
            [0.2, 0.34],
            [0.06, 0.76],
            [0.32, 1.0],
            [0.58, 0.78],
            [0.42, 0.5],
            [0.1, 0.66],
        ]],
        7 => &[&[
            [0.04, 0.06],
            [0.36, 0.03],
            [0.64, 0.0],
            [0.34, 0.5],
            [0.18, 1.0],
        ]],
        8 => &[&[
            [0.34, 0.47],
            [0.58, 0.24],
            [0.36, 0.0],
            [0.1, 0.22],
            [0.34, 0.47],
            [0.6, 0.74],
            [0.32, 1.0],
            [0.04, 0.76],
            [0.34, 0.47],
        ]],
        _ => &[&[
            [0.58, 0.3],
            [0.32, 0.5],
            [0.08, 0.28],
            [0.34, 0.0],
            [0.6, 0.24],
            [0.48, 0.66],
            [0.16, 1.0],
        ]],
    }
}

/// Writes `n` in figures with its middle at `at` (points), figures `size` high, leaning as a hand leans.
pub fn write(sheet: &mut Sheet, n: u32, at: [f32; 2], size: f32, seed: u64) {
    let digits: Vec<u8> = n.to_string().bytes().map(|b| b - b'0').collect();
    let mut r = Rng::new(seed);
    let adv = size * 0.62;
    let total = adv * digits.len() as f32 + size * 0.08 * (digits.len() as f32 - 1.0);
    let mut x = at[0] - total * 0.5;
    let lean = 0.2 + 0.05 * r.signed();
    let base = at[1] + size * 0.5;
    for (k, &d) in digits.iter().enumerate() {
        let jit = [0.4 * r.signed(), 0.6 * r.signed()];
        let s = size * (1.0 + 0.05 * r.signed());
        for (j, part) in figure(d).iter().enumerate() {
            let pts: Vec<[f32; 2]> = part
                .iter()
                .map(|&[u, v]| {
                    let y = base - (1.0 - v) * s + jit[1];
                    [x + u * s + (1.0 - v) * s * lean + jit[0], y]
                })
                .collect();
            let smooth = path(&pts, 6);
            stroke(
                sheet,
                &smooth,
                size * 0.13,
                size * 0.035,
                0.88,
                seed ^ ((k as u64) << 8) ^ j as u64,
            );
        }
        x += adv + size * 0.08 + 0.4 * r.signed();
    }
}

/// The civil date (year, month, day) of a day number counted from 1970-01-01.
pub fn civil(day: i64) -> (i64, u32, u32) {
    // Howard Hinnant's days-to-civil
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_the_calendars() {
        assert_eq!(civil(0), (1970, 1, 1));
        // 2026-12-28
        assert_eq!(civil(20_815), (2026, 12, 28));
        assert_eq!(civil(20_820), (2027, 1, 2));
    }

    #[test]
    fn the_pen_writes_inside_its_sheet() {
        let mut s = Sheet::new(120, 60, 0.5, [0.0, 0.0]);
        write(&mut s, 28, [15.0, 15.0], 9.0, 3);
        rule(&mut s, [-10.0, 20.0], [80.0, 20.0], 0.5, 4);
        assert!(s.dens.iter().any(|&d| d > 100));
        write(&mut s, 7, [-50.0, -50.0], 9.0, 3);
    }
}
