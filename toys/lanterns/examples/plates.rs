//! Paints the show's glass plates (slides.rs, valley.rs) and keeps them as the toy's data, as a troupe kept its
//! slides in a box: `cargo run --release -p lanterns --example plates [-- <out-dir>]` (default
//! toys/lanterns/data). Each plate is its transmission, sRGB-encoded: `lanterns.jpg` (five slides of five
//! panes, a row a slide), `scenery.jpg` (the valley, the moon beside it at its top right), `washi.png`
//! (the screen's paper, a tile). Never hand-edit them; paint again.
use lanterns::glass::Glass;
use lanterns::{slides, valley};
use std::path::Path;

fn jpeg(rgba: &[u8], w: usize, h: usize, path: &Path) {
    let rgb: Vec<u8> = rgba.chunks(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    let f = std::fs::File::create(path).unwrap();
    let mut enc =
        image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(f), 93);
    enc.encode(&rgb, w as u32, h as u32, image::ExtendedColorType::Rgb8)
        .unwrap();
}

/// Lays `g` into a plate `pw` wide at (x, y).
fn lay(plate: &mut [u8], pw: usize, g: &Glass, x: usize, y: usize) {
    let src = g.rgba();
    for row in 0..g.h {
        let a = ((y + row) * pw + x) * 4;
        plate[a..a + g.w * 4].copy_from_slice(&src[row * g.w * 4..(row + 1) * g.w * 4]);
    }
}

/// The toy's placeholder icon (the name and the icon are the owner's): one lantern of the first slide, let go
/// and full, thrown by the oil lamp onto the dark screen with the washi's glow round it.
fn icon(row: &Glass, path: &Path) {
    const N: u32 = 1024;
    let (cw, ch) = (slides::CELL[0], slides::CELL[1]);
    let lamp = [1.0f32, 0.64, 0.33];
    let mut pane = image::RgbImage::new(cw as u32, ch as u32);
    for y in 0..ch {
        for x in 0..cw {
            let t = row.t[y * row.w + 2 * cw + x];
            let px = [0, 1, 2]
                .map(|k| (lanterns::glass::srgb((t[k] * lamp[k] * 1.2).min(1.0)) * 255.0) as u8);
            pane.put_pixel(x as u32, y as u32, image::Rgb(px));
        }
    }
    let scale = 0.86 * N as f32 / ch as f32;
    let (pw, ph) = ((cw as f32 * scale) as u32, (ch as f32 * scale) as u32);
    let big = image::imageops::resize(&pane, pw, ph, image::imageops::FilterType::CatmullRom);
    let mut canvas = image::RgbImage::from_pixel(N, N, image::Rgb([10, 8, 7]));
    image::imageops::overlay(
        &mut canvas,
        &big,
        ((N - pw) / 2) as i64,
        ((N - ph) / 2 + 30) as i64,
    );
    let glow = image::imageops::blur(&canvas, 40.0);
    for (o, g) in canvas.pixels_mut().zip(glow.pixels()) {
        for k in 0..3 {
            o[k] = (o[k] as u32 + g[k] as u32 * 7 / 10).min(255) as u8;
        }
    }
    canvas.save(path).unwrap();
}

fn main() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let out = std::env::args()
        .nth(1)
        .map(std::path::PathBuf::from)
        .unwrap_or(here);
    std::fs::create_dir_all(&out).unwrap();
    let (cw, ch) = (slides::CELL[0] * slides::PANES, slides::CELL[1]);
    let mut plate = vec![0u8; cw * ch * slides::SLIDES * 4];
    for row in 0..slides::SLIDES {
        lay(&mut plate, cw, &slides::lantern_row(row), 0, row * ch);
    }
    jpeg(&plate, cw, ch * slides::SLIDES, &out.join("lanterns.jpg"));
    let (vw, vh) = (slides::VALLEY[0] + slides::MOON_PX, slides::VALLEY[1]);
    let mut scenery = vec![0u8; vw * vh * 4];
    // the rest of the plate blacked, as the ground is
    for px in scenery.chunks_mut(4) {
        px.copy_from_slice(&[14, 12, 10, 255]);
    }
    lay(&mut scenery, vw, &valley::valley(), 0, 0);
    lay(&mut scenery, vw, &slides::moon(), slides::VALLEY[0], 0);
    lay(
        &mut scenery,
        vw,
        &slides::far(),
        slides::VALLEY[0],
        slides::MOON_PX,
    );
    jpeg(&scenery, vw, vh, &out.join("scenery.jpg"));
    let n = slides::WASHI;
    image::save_buffer(
        out.join("washi.png"),
        &slides::washi(n),
        n as u32,
        n as u32,
        image::ColorType::L8,
    )
    .unwrap();
    icon(
        &slides::lantern_row(0),
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("icon.png"),
    );
    println!("plates in {}", out.display());
}
