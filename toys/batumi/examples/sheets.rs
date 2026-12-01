//! The model sheet's drawings and the airbrushed cels as PNGs, to look at them on their own:
//! `cargo run --release -p batumi --example sheets -- <out-dir>` writes `drawings.png` (every drawing, grey
//! on white) and `cels.png` (the clouds and the shimmer).
use batumi::{airbrush, drawings, raster::Sheet};

fn save(s: &Sheet, path: &std::path::Path) {
    let mut img = image::GrayImage::new(s.w as u32, s.h as u32);
    for (i, p) in s.px.iter().enumerate() {
        let v = p[0] * p[1] + 1.0 * (1.0 - p[1]);
        img.put_pixel(
            (i % s.w) as u32,
            (i / s.w) as u32,
            image::Luma([(v * 255.0) as u8]),
        );
    }
    img.save(path).expect("write png");
}

fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    let [w, h] = drawings::atlas_size();
    let mut s = Sheet::new(w, h);
    for e in 0..drawings::ELEVS.len() {
        for k in 0..drawings::KINDS {
            for p in 0..drawings::POSES {
                for j in 0..drawings::HEADINGS {
                    drawings::draw(&mut s, e, k, p, j);
                }
            }
        }
    }
    save(&s, &out.join("drawings.png"));
    save(&airbrush::cels(), &out.join("cels.png"));
}
