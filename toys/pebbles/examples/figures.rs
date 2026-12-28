//! The penguin's poses drawn flat as a greyscale picture (PGM), to look at the figure's stones without the
//! camera: `cd toys && cargo run --release -p pebbles --example figures -- <out.pgm>`
use pebbles::figure::{bits, frames, place, Pose};

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "figures.svg".into());
    let poses: Vec<(&str, Pose)> = vec![
        ("stand", Pose::default()),
        (
            "walk",
            Pose {
                lean: 0.16,
                walking: 1.0,
                stride: 0.25,
                flipper: 0.5,
                ..Pose::default()
            },
        ),
        (
            "doze",
            Pose {
                low: 1.0,
                turn: 1.0,
                ..Pose::default()
            },
        ),
        (
            "watch",
            Pose {
                low: 0.55,
                raise: 0.45,
                gape: 0.3,
                flipper: 0.55,
                ..Pose::default()
            },
        ),
        (
            "strike",
            Pose {
                lean: 0.45,
                low: 0.35,
                raise: -0.15,
                gape: 0.5,
                flipper: 1.2,
                ..Pose::default()
            },
        ),
        (
            "take",
            Pose {
                lean: 0.8,
                raise: -0.5,
                gape: 0.3,
                flipper: 0.6,
                ..Pose::default()
            },
        ),
        (
            "display",
            Pose {
                lean: -0.2,
                raise: 1.45,
                gape: 0.4,
                flipper: 1.4,
                ..Pose::default()
            },
        ),
    ];
    let b = bits(17, pebbles::game::Mark::Triangle);
    let (w, h) = (1400usize, 260usize);
    let mut px = vec![136u8; w * h];
    for (k, (_, p)) in poses.iter().enumerate() {
        let f = frames(p);
        let ox = 100.0 + k as f64 * 190.0;
        for bit in &b {
            let q = place(bit, &f, p);
            let (cx, cy, r) = (ox + q[0] * 20.0, 220.0 - q[1] * 20.0, bit.r * 20.0);
            let g = (bit.grey.clamp(0.0, 1.0) * 255.0) as u8;
            for y in (cy - r) as usize..=(cy + r) as usize {
                for x in (cx - r) as usize..=(cx + r) as usize {
                    let d = ((x as f64 - cx).powi(2) + (y as f64 - cy).powi(2)).sqrt();
                    if x < w && y < h && d <= r {
                        px[y * w + x] = if d > r - 1.0 { 60 } else { g };
                    }
                }
            }
        }
    }
    let mut out_bytes = format!("P5 {w} {h} 255\n").into_bytes();
    out_bytes.extend_from_slice(&px);
    std::fs::write(out, out_bytes).unwrap();
}
