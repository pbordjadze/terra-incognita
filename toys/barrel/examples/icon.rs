//! The toy's placeholder icon (the name and the final icon are the owner's), made as the toy makes its
//! pictures: the sperm whale's block carved, dipped and pressed on laid paper, with the flukes beside it.
//! `cd toys && cargo run --release -p barrel --example icon -- barrel/icon.png`
use barrel::carve::carve;
use barrel::designs::Kind;
use barrel::noise::{fbm, tooth};
use barrel::press::{ink, press, Press, Sheet};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "icon.png".into());
    // pressed at a texel a pixel, then enlarged to 1024
    let n = 300usize;
    let mut sheet = Sheet::new(n, n, 1.0 / 3.0, [40.0, 90.0]);
    let mut whale = carve(Kind::Whale, 101);
    let mut flukes = carve(Kind::Flukes, 108);
    ink(&mut whale, 0.95, 3);
    press(
        &mut sheet,
        &mut whale,
        &Press {
            at: [150.0, 128.0],
            turn: -0.03,
            scale: 1.0,
            weight: 0.7,
            tilt: [0.3, -0.2],
            slip: [0.0, 0.0],
            age: 0.0,
        },
    );
    ink(&mut flukes, 0.9, 5);
    press(
        &mut sheet,
        &mut flukes,
        &Press {
            at: [196.0, 205.0],
            turn: 0.04,
            scale: 1.0,
            weight: 0.45,
            tilt: [-0.4, 0.2],
            slip: [0.0, 0.0],
            age: 0.0,
        },
    );
    let mut img = image::RgbImage::new(n as u32, n as u32);
    for (i, p) in img.pixels_mut().enumerate() {
        let (x, y) = ((i % n) as f32 / 3.0 + 40.0, (i / n) as f32 / 3.0 + 90.0);
        let t = tooth(x, y);
        let shade = 1.0 + 0.05 * t - 0.09 * (tooth(x + 0.6, y + 0.6) - t)
            + 0.03 * fbm(x * 0.035, y * 0.035, 3, 4);
        let paper = [0.935 * shade, 0.895 * shade, 0.80 * shade];
        let d = sheet.dens[i] as f32 / 255.0;
        let inkc = [0.075, 0.066, 0.062];
        let c: Vec<u8> = (0..3)
            .map(|k| ((paper[k] * (1.0 - d) + inkc[k] * d).clamp(0.0, 1.0) * 255.0) as u8)
            .collect();
        *p = image::Rgb([c[0], c[1], c[2]]);
    }
    image::imageops::resize(&img, 1024, 1024, image::imageops::FilterType::Lanczos3)
        .save(&out)
        .unwrap();
}
