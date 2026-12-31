//! The sea without pictures: a finger held on the water, printing each flight's strongest wind every
//! tenth of a second: `cd toys && cargo run --release -p seaorgan --example seatest`.
use seaorgan::organ::{PER, SECTIONS};
use seaorgan::sea::Sea;
fn main() {
    let mut s = Sea::new();
    for f in 0..600 {
        let t = f as f64 / 60.0;
        if f == 120 {
            s.press(1, 3.5, 0.2);
        }
        if f == 300 {
            s.lift(1);
        }
        s.run(1.0 / 60.0);
        if f % 6 == 0 {
            let w: Vec<String> = (0..SECTIONS)
                .map(|k| {
                    format!(
                        "{:5.2}",
                        (0..PER)
                            .map(|j| s.wind[k * PER + j])
                            .fold(f64::MIN, f64::max)
                    )
                })
                .collect();
            println!("{t:5.2} {} swells {}", w.join(" "), s.swells.len());
        }
    }
}
