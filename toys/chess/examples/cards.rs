//! The chessmen's cards laid out on a sheet to look at: both sides' six pieces, each on a light and a dark
//! square, then the candles, flames, smoke and lamp, as a PPM (`python3 -c "from PIL import Image;
//! Image.open('x.ppm').save('x.png')"` to view).
//! Run: `cd toys && cargo run --release -p chess --example cards -- <out.ppm> [cell px]`.

use chess::cards;
use chess::game::board::*;

fn put(
    img: &mut [u8],
    w: usize,
    at: (usize, usize),
    n: usize,
    cell: (Vec<[f32; 3]>, Vec<f32>),
    ground: [f32; 3],
) {
    let (tone, alpha) = cell;
    for y in 0..n {
        for x in 0..n {
            let a = alpha[y * n + x];
            for k in 0..3 {
                let v = ground[k] + (tone[y * n + x][k] - ground[k]) * a;
                img[((at.1 + y) * w + at.0 + x) * 3 + k] = (v.clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
    }
}

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "cards.ppm".into());
    let n: usize = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(192);
    let kinds = [KING, QUEEN, BISHOP, KNIGHT, ROOK, PAWN];
    let (w, h) = (n * 10, n * 4);
    let mut img = vec![0u8; w * h * 3];
    let light = [0.95, 0.91, 0.81];
    let dark = [0.47, 0.54, 0.60];
    for (row, (col, ground)) in [(WHITE, light), (WHITE, dark), (BLACK, light), (BLACK, dark)]
        .into_iter()
        .enumerate()
    {
        for (i, &k) in kinds.iter().enumerate() {
            put(
                &mut img,
                w,
                (i * n, row * n),
                n,
                cards::draw(k | col, n),
                ground,
            );
        }
    }
    for i in 0..14 {
        let at = if i >= 8 {
            (8 * n + (i - 8) / 3 * n, (i - 8) % 3 * n)
        } else {
            (6 * n + (i / 4) * n, (i % 4) * n)
        };
        put(
            &mut img,
            w,
            at,
            n,
            chess::lights::draw_other(i, n),
            [0.68, 0.81, 0.90],
        );
    }
    let mut f = format!("P6\n{w} {h}\n255\n").into_bytes();
    f.extend_from_slice(&img);
    std::fs::write(&out, f).expect("write");
}
