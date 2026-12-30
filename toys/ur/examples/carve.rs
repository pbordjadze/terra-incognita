//! The carving to look at: each seal's map and its rolled impression, lit as the clay is, and the board's
//! inlay, as PGM and PPM pictures.
//!
//!     cd toys && cargo run --release -p ur --example carve -- <out-dir>
use ur::seal::{cut, Motif};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    for (m, name) in [(Motif::Servant, "servant"), (Motif::Lion, "lion")] {
        let s = cut(m);
        let mut depth = Vec::with_capacity(s.w * s.h);
        let mut lit = Vec::with_capacity(s.w * s.h);
        for y in 0..s.h {
            for x in 0..s.w {
                depth.push((s.at(x, y) * 255.0).clamp(0.0, 255.0) as u8);
                // the impression: raised where the seal was cut; lit from the left
                let dx = s.at(x + 1, y) - s.at((x + s.w - 1) % s.w, y);
                let dy = s.at(x, (y + 1).min(s.h - 1)) - s.at(x, y.saturating_sub(1));
                let v = 0.62 - 3.0 * dx - 1.0 * dy;
                lit.push((v.clamp(0.0, 1.0) * 255.0) as u8);
            }
        }
        for (pix, kind) in [(depth, "cut"), (lit, "rolled")] {
            let mut f = format!("P5\n{} {}\n255\n", s.w, s.h).into_bytes();
            f.extend(pix);
            std::fs::write(format!("{out}/{name}-{kind}.pgm"), f).unwrap();
        }
    }
    let b = ur::inlay::board();
    let mut f = format!("P6\n{} {}\n255\n", ur::inlay::W, ur::inlay::H).into_bytes();
    for px in b.chunks(4) {
        f.extend_from_slice(&px[..3]);
    }
    std::fs::write(format!("{out}/board.ppm"), f).unwrap();
}
