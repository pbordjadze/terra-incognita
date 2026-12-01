//! The race's numbers after a minute of flood: the jet's profile across at a few distances down the
//! stream, and the whirlpools' sizes, spins and dips (`cargo run --release -p maelstrom --example profile`).
use maelstrom::flow::Flow;

fn main() {
    let mut f = Flow::new();
    let mut done = 0.0;
    let t0 = std::time::Instant::now();
    while !f.warm(95.0, 1000, &mut done) {}
    println!(
        "warm 70 s: {:?}, {} vortices",
        t0.elapsed(),
        f.vortices.len()
    );
    for y in [5.0, 30.0, 80.0, 200.0, 400.0] {
        let row: Vec<String> = (-7..=7)
            .map(|i| format!("{:5.1}", f.velocity(i as f64 * 20.0, y)[1]))
            .collect();
        println!("y {y:4}: {}", row.join(" "));
    }
    let mut v = f.vortices.clone();
    v.sort_by(|a, b| b.g.abs().partial_cmp(&a.g.abs()).unwrap());
    for w in v.iter().take(12) {
        println!(
            "x {:6.1} y {:6.1} g {:6.1} r {:4.1} swirl {:4.1} dip {:4.1} age {:4.0}",
            w.x,
            w.y,
            w.g,
            w.r,
            w.swirl(),
            w.dip(),
            w.age
        );
    }
    let mut worst = std::time::Duration::ZERO;
    for i in 0..1800 {
        let t0 = std::time::Instant::now();
        f.run(1.0 / 30.0, 0.0);
        worst = worst.max(t0.elapsed());
        if i % 300 == 0 {
            println!(
                "{} s on: {} vortices, worst step so far {:?}",
                i / 30,
                f.vortices.len(),
                worst
            );
        }
    }
}
