//! The chessmen's cards laid out on a sheet to look at: both sides' six pieces, each on a light and a dark
//! square, as a PGM (`python3 -c "from PIL import Image; Image.open('x.pgm').save('x.png')"` to view).
//! Run: `cd toys && cargo run --release -p chess --example cards -- <out.pgm> [cell px]`.

use chess::cards;
use chess::game::board::*;

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "cards.pgm".into());
    let n: usize = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(192);
    let kinds = [KING, QUEEN, BISHOP, KNIGHT, ROOK, PAWN];
    let (w, h) = (n * 7, n * 4);
    let mut img = vec![0u8; w * h];
    for (row, (col, ground)) in [
        (WHITE, 0.80f32),
        (WHITE, 0.55),
        (BLACK, 0.80),
        (BLACK, 0.55),
    ]
    .into_iter()
    .enumerate()
    {
        for (i, &k) in kinds.iter().enumerate() {
            let (tone, alpha) = cards::draw(k | col, n);
            for y in 0..n {
                for x in 0..n {
                    let a = alpha[y * n + x];
                    let v = ground + (tone[y * n + x] - ground) * a;
                    img[(row * n + y) * w + i * n + x] = (v.clamp(0.0, 1.0) * 255.0) as u8;
                }
            }
        }
    }
    for i in 0..7 {
        let (tone, alpha) = chess::lights::draw_other(i, n);
        let (row, col) = (i % 4, 6);
        let off = if i >= 4 { n / 2 } else { 0 };
        for y in 0..n / 2 {
            for x in 0..n {
                let (sx, sy) = (x, y * 2);
                let a = alpha[sy * n + sx];
                let v = 0.7 + (tone[sy * n + sx] - 0.7) * a;
                let _ = off;
                img[(row * n + y + (i / 4) * (n / 2)) * w + col * n + x] =
                    (v.clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
    }
    let mut f = format!("P5\n{w} {h}\n255\n").into_bytes();
    f.extend_from_slice(&img);
    std::fs::write(&out, f).expect("write");
}
