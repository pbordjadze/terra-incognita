//! How long the pen takes to rule a phone's page and write its dates (a frame's worth of work, measured).
//! `cd toys && cargo run --release -p barrel --example penbench`
use barrel::pen::{rule, write};
use barrel::press::Sheet;

fn main() {
    let mut s = Sheet::new(1179, 2556, 1.0 / 3.0, [0.0, 0.0]);
    let t = std::time::Instant::now();
    s.clear();
    let c = t.elapsed();
    for i in 0..16 {
        let y = 150.0 + i as f32 * 40.0;
        rule(&mut s, [6.0, y], [385.0, y], 0.62, i);
    }
    let h = t.elapsed();
    for i in 0..5 {
        let x = 6.0 + i as f32 * 25.0;
        rule(&mut s, [x, 146.0], [x, 760.0], 0.7, 100 + i);
    }
    let v = t.elapsed();
    for i in 0..9 {
        write(
            &mut s,
            20 + i,
            [40.0, 170.0 + i as f32 * 54.0],
            15.0,
            200 + i as u64,
        );
    }
    let d = t.elapsed();
    println!(
        "clear {c:?} horizontal {:?} vertical {:?} dates {:?}",
        h - c,
        v - h,
        d - v
    );
}
