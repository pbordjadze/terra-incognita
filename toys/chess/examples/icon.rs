//! The toy's placeholder icon (the name and the final icon are the owner's): the ivory queen, hand to her
//! cheek, cut out on card and standing on the board's slate and paper, under a sky of the bay. Writes a
//! 1024 px PPM; `tools/toys/chess/icon.sh` runs it and saves `toys/chess/icon.png`.
//! Run: `cd toys && cargo run --release -p chess --example icon -- <out.ppm>`.

use chess::cards;
use chess::game::board::*;

const N: usize = 1024;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "icon.ppm".into());
    let card = 860;
    let (tone, alpha) = cards::draw(QUEEN | WHITE, card);
    let off = ((N - card) / 2) as i64;
    let mut img = vec![0u8; N * N * 3];
    let sky = [0.70, 0.82, 0.90];
    let slate = [0.47, 0.54, 0.60];
    let paper = [0.95, 0.91, 0.81];
    for y in 0..N {
        for x in 0..N {
            // the board's squares under her, the sky beyond
            let ground = if y > N * 7 / 10 {
                if x < N / 2 {
                    slate
                } else {
                    paper
                }
            } else {
                sky
            };
            // the card's shadow, soft, down and to the right
            let (sx, sy) = (x as i64 - off - 18, y as i64 - off - 24);
            let mut shade = 0.0f32;
            if sx >= 0 && sy >= 0 && (sx as usize) < card && (sy as usize) < card {
                shade = alpha[sy as usize * card + sx as usize] * 0.45;
            }
            let mut v = ground.map(|g| g * (1.0 - shade));
            let (cx, cy) = (x as i64 - off, y as i64 - off);
            if cx >= 0 && cy >= 0 && (cx as usize) < card && (cy as usize) < card {
                let i = cy as usize * card + cx as usize;
                for k in 0..3 {
                    v[k] = v[k] * (1.0 - alpha[i]) + tone[i][k] * alpha[i];
                }
            }
            for k in 0..3 {
                img[(y * N + x) * 3 + k] = (v[k].clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
    }
    let mut f = format!("P6 {N} {N} 255\n").into_bytes();
    f.extend_from_slice(&img);
    std::fs::write(out, f).expect("write the icon");
}
