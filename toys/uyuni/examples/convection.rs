//! A study of the crust's convection: runs the season from the opening and writes the ridge field and the
//! sinking sheets as PGM pictures at a few moments, so the polygons' size and shape can be judged by eye.
//!
//!     cd toys && cargo run --release -p uyuni --example convection -- <out-dir>
use uyuni::salt::Salt;

fn pgm(path: &std::path::Path, v: &[u8]) {
    let n = (v.len() as f64).sqrt() as usize;
    let mut b = format!("P5 {n} {n} 255\n").into_bytes();
    b.extend_from_slice(v);
    std::fs::write(path, b).expect("write");
}

fn main() {
    let out = std::path::PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "convection".into()),
    );
    std::fs::create_dir_all(&out).expect("dir");
    let mut s = Salt::new(7);
    let mut tex = Vec::new();
    let dt = 1.0 / 30.0;
    let t0 = std::time::Instant::now();
    let mut worst = (0.0f64, 0.0f32);
    // the frames while the convection runs (season 9 to 36 s), timed apart from the rest
    let mut running = Vec::new();
    for f in 0..(80 * 30) {
        let t1 = std::time::Instant::now();
        s.step(dt);
        if f % 4 == 0 {
            s.texels(&mut tex);
        }
        let ms = t1.elapsed().as_secs_f64() * 1000.0;
        if ms > worst.0 {
            worst = (ms, s.season);
        }
        if (9.0..36.0).contains(&s.season) {
            running.push(ms);
        }
        if f % 150 == 0 {
            s.texels(&mut tex);
            let r: Vec<u8> = tex[0].chunks(4).map(|p| p[0]).collect();
            let g: Vec<u8> = tex[0].chunks(4).map(|p| p[1]).collect();
            pgm(&out.join(format!("ridge-{:03}.pgm", f / 30)), &r);
            pgm(&out.join(format!("sink-{:03}.pgm", f / 30)), &g);
            let (lo, hi) = s
                .field()
                .iter()
                .fold((9.0f32, -9.0f32), |a, v| (a.0.min(*v), a.1.max(*v)));
            let u: Vec<u8> = s
                .field()
                .iter()
                .map(|v| ((v - lo) / (hi - lo + 1e-6) * 255.0) as u8)
                .collect();
            pgm(&out.join(format!("u-{:03}.pgm", f / 30)), &u);
            println!("lo={lo:.3} hi={hi:.3}");
            println!(
                "t={:.1} season={:.1} level={:.4} growing={:.4}",
                f as f32 * dt,
                s.season,
                s.level(),
                s.growing
            );
        }
    }
    println!("worst {:.1} ms at season {:.1}", worst.0, worst.1);
    running.sort_by(f64::total_cmp);
    if !running.is_empty() {
        let at = |q: f64| running[((running.len() - 1) as f64 * q) as usize];
        println!(
            "while convecting ({} frames): median {:.2} ms, 90% {:.2} ms, 99% {:.2} ms",
            running.len(),
            at(0.5),
            at(0.9),
            at(0.99)
        );
    }
    println!(
        "{:.1} ms a frame",
        t0.elapsed().as_secs_f64() * 1000.0 / 2400.0
    );
}
