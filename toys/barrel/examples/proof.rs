//! A proof of the stamps, pressed on a sheet without the GPU: every block inked and pressed at a light,
//! middling and heavy hand, and the blocks' faces as height, written as a PNG to look at.
//! `cd toys && cargo run --release -p barrel --example proof -- <out.png>`
use barrel::carve::{carve, TEX};
use barrel::designs::KINDS;
use barrel::press::{hand, ink, press, Press, Sheet};

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "proof.png".into());
    let ppp = 3.0_f32;
    let (w, h) = (1179usize, 1500usize);
    let mut sheet = Sheet::new(w, h, 1.0 / ppp, [0.0, 0.0]);
    let t0 = std::time::Instant::now();
    let mut blocks: Vec<_> = KINDS
        .iter()
        .enumerate()
        .map(|(i, &k)| carve(k, 3 + i as u64))
        .collect();
    eprintln!("carved in {:?}", t0.elapsed());
    let mut y = 40.0_f32;
    for (bi, b) in blocks.iter_mut().enumerate() {
        let bw = b.w as f32 * ppp / TEX;
        let bh = b.h as f32 * ppp / TEX;
        let mut x = 30.0 + bw * 0.5;
        for (j, weight) in [0.15_f32, 0.35, 0.6, 0.95].iter().enumerate() {
            ink(b, 0.95, (bi * 10 + j) as u64);
            let (tilt, turn, slip) = hand((bi * 10 + j) as u64, *weight, false);
            let t = std::time::Instant::now();
            press(
                &mut sheet,
                b,
                &Press {
                    at: [x, y + bh * 0.5],
                    turn,
                    scale: ppp / TEX,
                    weight: *weight,
                    tilt,
                    slip,
                    age: 0.0,
                },
            );
            eprintln!("{:?} w {weight}: {:?}", b.kind, t.elapsed());
            x += bw + 20.0;
            if x + bw * 0.5 > w as f32 {
                break;
            }
        }
        y += bh + 20.0;
        if y > h as f32 - 100.0 {
            break;
        }
    }
    let mut img = image::RgbImage::new(w as u32, h as u32);
    for (i, p) in img.pixels_mut().enumerate() {
        let d = sheet.dens[i] as f32 / 255.0;
        let paper = [236.0, 226.0, 200.0];
        let inkc = [26.0, 22.0, 20.0];
        let c: Vec<u8> = (0..3)
            .map(|k| (paper[k] * (1.0 - d) + inkc[k] * d) as u8)
            .collect();
        *p = image::Rgb([c[0], c[1], c[2]]);
    }
    img.save(&out).unwrap();
    // the blocks' faces
    let b = &blocks[0];
    let mut hi = image::GrayImage::new(b.w as u32, b.h as u32);
    for (i, p) in hi.pixels_mut().enumerate() {
        *p = image::Luma([(b.height[i].clamp(0.0, 1.05) / 1.05 * 255.0) as u8]);
    }
    hi.save(out.replace(".png", "-height.png")).unwrap();
}
