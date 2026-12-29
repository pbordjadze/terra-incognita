//! The field's photograph alone, as a greyscale PGM, to look at the stones without the film:
//! `cd toys && cargo run --release -p ringingrocks --example photo -- out.pgm [width height]`
//! (prints how long the cast took and how many rocks ring).
use ringingrocks::{field::Field, photo::Photo};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = args.get(1).cloned().unwrap_or_else(|| "photo.pgm".into());
    let w: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(495);
    let h: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1073);
    let field = Field::new();
    let t = std::time::Instant::now();
    let mut p = Photo::new(&field, [w, h]);
    let mut slices = 0;
    let mut longest = 0.0f64;
    while !p.done() {
        let s = std::time::Instant::now();
        p.slice(&field);
        longest = longest.max(s.elapsed().as_secs_f64() * 1e3);
        slices += 1;
    }
    println!("longest slice {longest:.1} ms");
    let ringers = field.rocks.iter().filter(|r| r.ringer).count();
    println!(
        "{} rocks, {ringers} ring; cast in {:.0} ms over {slices} slices",
        field.rocks.len(),
        t.elapsed().as_secs_f64() * 1e3
    );
    let mut bytes = format!("P5 {w} {h} 255\n").into_bytes();
    bytes.extend(p.px.chunks(4).map(|c| c[0]));
    std::fs::write(out, bytes).unwrap();
}
