//! The toy's placeholder icon (the name and the final icon are the owner's): the ivory queen, hand to her
//! cheek, cut out on card and standing on a square of the board, in the film's greys. Writes a 1024 px PGM;
//! `tools/toys/chess/icon.sh` runs it and saves `toys/chess/icon.png`.
//! Run: `cd toys && cargo run --release -p chess --example icon -- <out.pgm>`.

use chess::cards;
use chess::game::board::*;

const N: usize = 1024;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "icon.pgm".into());
    let card = 860;
    let (tone, alpha) = cards::draw(QUEEN | WHITE, card);
    let off = ((N - card) / 2) as i64;
    let mut img = vec![0u8; N * N];
    for y in 0..N {
        for x in 0..N {
            // a light square under a hatched dark one's edge, as on the board
            let hatch = ((x + y) / 22) % 2 == 0;
            let ground = if y > N * 7 / 10 {
                if hatch {
                    0.42
                } else {
                    0.55
                }
            } else {
                0.62
            };
            // the card's shadow, soft, down and to the right
            let (sx, sy) = (x as i64 - off - 18, y as i64 - off - 24);
            let mut shade = 0.0f32;
            if sx >= 0 && sy >= 0 && (sx as usize) < card && (sy as usize) < card {
                shade = alpha[sy as usize * card + sx as usize] * 0.45;
            }
            let mut v = ground * (1.0 - shade);
            let (cx, cy) = (x as i64 - off, y as i64 - off);
            if cx >= 0 && cy >= 0 && (cx as usize) < card && (cy as usize) < card {
                let i = cy as usize * card + cx as usize;
                v = v * (1.0 - alpha[i]) + tone[i] * alpha[i];
            }
            img[y * N + x] = (v.clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    let mut f = format!("P5 {N} {N} 255\n").into_bytes();
    f.extend_from_slice(&img);
    std::fs::write(out, f).expect("write the icon");
}
