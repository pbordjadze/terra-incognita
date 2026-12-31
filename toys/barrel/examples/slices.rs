//! How long each step of carving each block takes (each is one warming slice):
//! `cd toys && cargo run --release -p barrel --example slices`
fn main() {
    for (i, &k) in barrel::designs::KINDS.iter().enumerate() {
        let mut c = barrel::carve::Carver::new(k, 101 + i as u64 * 7);
        let mut worst = 0.0f64;
        let mut n = 0;
        loop {
            let t = std::time::Instant::now();
            let done = c.step().is_some();
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            if k == barrel::designs::Kind::Island {
                print!("{ms:.1} ");
            }
            worst = worst.max(ms);
            n += 1;
            if done {
                break;
            }
        }
        println!("{k:?}: {n} steps, longest {worst:.1} ms");
    }
}
