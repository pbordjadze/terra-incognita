//! The castell's rounds without pictures, to tune the pinya: for each number of fingers held still and
//! spread evenly across the pinya, how often a round comes down whole, loaded, or falls, and how long it
//! takes. `cd toys && cargo run --release -p castells --example rounds [-- <rounds a count>]`
use castells::game::Outcome;
use castells::tower::Castell;

fn main() {
    let n: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(200);
    println!("hands levels  down  loaded  fell  secs");
    for hands in 0..=10usize {
        let (mut d, mut c, mut f, mut secs, mut lv) = (0, 0, 0, 0.0, 0.0);
        for seed in 0..n {
            let mut t = Castell::new(seed * 7 + 1);
            for i in 0..hands {
                let x = -3.5 + 7.0 * (i as f64 + 0.5) / hands as f64;
                t.down(i as u64, x, 0);
            }
            t.form();
            let mut s = 0.0;
            while s < 200.0 {
                t.run(1.0 / 60.0);
                s += 1.0 / 60.0;
                if let Some(o) = t.over() {
                    match o {
                        Outcome::Descarregat(_) => d += 1,
                        Outcome::Carregat(_) => c += 1,
                        Outcome::Intent(_) => f += 1,
                    }
                    lv += o.levels() as f64;
                    break;
                }
            }
            secs += s;
        }
        let k = n as f64;
        println!(
            "{hands:5} {:6.1} {:5.0}% {:6.0}% {:4.0}% {:5.1}",
            lv / k,
            100.0 * d as f64 / k,
            100.0 * c as f64 / k,
            100.0 * f as f64 / k,
            secs / k
        );
    }
}
