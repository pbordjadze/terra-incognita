//! The fingers drawn over a plan's film (`"fingers": true`): where each is down, and a ring for each.

use super::{Phase, PointerEvent};
use std::collections::BTreeMap;

/// Where each finger is down at `t` (points), from a plan's point events: a finger is down from its
/// `down` (or a tap, hold or drag's start) to its `up`.
pub fn fingers_at(pointers: &[(f64, Option<PointerEvent>)], t: f64) -> Vec<[f64; 2]> {
    let mut down: BTreeMap<u64, [f64; 2]> = BTreeMap::new();
    for (at, e) in pointers {
        if *at > t + 1e-9 {
            break;
        }
        let Some(e) = e else { continue };
        match e.phase {
            Phase::Down | Phase::Move => {
                down.insert(e.id, [e.x, e.y]);
            }
            Phase::Up | Phase::Cancel => {
                down.remove(&e.id);
            }
        }
    }
    down.into_values().collect()
}

/// A soft white ring a fingertip wide (44 pt) at each place, drawn over an RGBA frame.
pub fn draw_fingers(px: &mut [u8], w: u32, h: u32, ppp: f64, at: &[[f64; 2]]) {
    let r = 22.0 * ppp;
    let lw = 2.5 * ppp;
    for p in at {
        let (cx, cy) = (p[0] * ppp, p[1] * ppp);
        let (x0, x1) = (
            ((cx - r - lw).floor().max(0.0)) as u32,
            ((cx + r + lw).ceil().min(w as f64 - 1.0)) as u32,
        );
        let (y0, y1) = (
            ((cy - r - lw).floor().max(0.0)) as u32,
            ((cy + r + lw).ceil().min(h as f64 - 1.0)) as u32,
        );
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = ((x as f64 + 0.5 - cx).powi(2) + (y as f64 + 0.5 - cy).powi(2)).sqrt();
                // the ring, and a faint fill inside it
                let ring = (1.0 - ((d - r).abs() / lw)).clamp(0.0, 1.0) * 0.85;
                let fill = if d < r { 0.12 } else { 0.0 };
                let a = ring.max(fill);
                if a <= 0.0 {
                    continue;
                }
                let i = ((y * w + x) * 4) as usize;
                for c in 0..3 {
                    px[i + c] = (px[i + c] as f64 * (1.0 - a) + 255.0 * a).round() as u8;
                }
            }
        }
    }
}
