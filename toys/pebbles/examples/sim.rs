//! The colony run headless with every seat the computer's, printing each second where the stones are
//! (in each nest, loose, in bills) and what each bird is doing; to tune the game without pictures:
//! `cd toys && cargo run --release -p pebbles --example sim -- [seconds] [width height] [seed]`
use pebbles::colony::{Colony, Where};
use pebbles::game::Seats;

fn main() {
    let a: Vec<f64> = std::env::args()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    let secs = a.first().copied().unwrap_or(80.0);
    let size = [
        a.get(1).copied().unwrap_or(393.0),
        a.get(2).copied().unwrap_or(852.0),
    ];
    let seats = Seats::facing(4, size);
    let mut c = Colony::new(&seats, size, a.get(3).copied().unwrap_or(7.0) as u64);
    let steps = (secs * 30.0) as usize;
    for k in 0..steps {
        c.step(1.0 / 30.0, true);
        if k % 30 == 0 {
            let loose = c
                .stones
                .iter()
                .filter(|s| matches!(s.at, Where::Loose(p) if p[0] > -1e3))
                .count();
            let bills = c
                .stones
                .iter()
                .filter(|s| matches!(s.at, Where::Bill(_)))
                .count();
            let nests: Vec<usize> = c.nests.iter().map(|n| n.len()).collect();
            let doing: Vec<String> = c.birds.iter().map(|b| format!("{:?}", b.doing)).collect();
            println!(
                "{:5.1}s nests {:?} loose {} bills {} water {:.1} {:?}",
                c.clock, nests, loose, bills, c.water, doing
            );
        }
        c.events.clear();
        if c.over() {
            println!("winner {:?}", c.finish());
            break;
        }
    }
}
