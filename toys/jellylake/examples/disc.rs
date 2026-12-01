//! The glass disc as painted, to a PNG: `cargo run --release -p jellylake --example disc -- <out.png>`.
fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "disc.png".into());
    let mut p = jellylake::disc::Painting::default();
    let t = std::time::Instant::now();
    while !p.step() {}
    eprintln!("painted in {:?}", t.elapsed());
    let n = jellylake::disc::SIZE as u32;
    image::save_buffer(
        &out,
        &jellylake::disc::rgba(&p.glass),
        n,
        n,
        image::ColorType::Rgba8,
    )
    .unwrap();
}
