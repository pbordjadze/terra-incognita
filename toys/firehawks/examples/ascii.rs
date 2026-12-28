//! Prints the fire around the kite as text, at each death and every 10 s (a tuning aid):
//! `cargo run --release -p firehawks --example ascii [seed]`.
use firehawks::fire::{State, CELL};
use firehawks::world::World;

fn show(w: &World) {
    let hw = w.run.feel.half_width;
    for k in (0..34).rev() {
        let z = w.z + k as f64 * CELL - 3.0;
        let mut line = String::new();
        let mut x = -hw - 3.0;
        while x <= hw + 3.0 {
            let me = (x - w.run.x).abs() < 0.75 && (z - w.z).abs() < 0.75;
            let ch = if me {
                'K'
            } else if w
                .life
                .hoppers
                .iter()
                .any(|h| (h.x - x).abs() < 0.75 && (h.z - z).abs() < 0.75)
            {
                'g'
            } else {
                match w.fire.cell_at(x, z).map(|c| (c.state, c.fuel, c.flame())) {
                    Some((State::Burning { .. }, _, f)) if f > 1.6 => '#',
                    Some((State::Burning { .. }, _, _)) => '+',
                    Some((State::Black { .. }, _, _)) => ' ',
                    Some((State::Grass, f, _)) if f < 0.08 => '_',
                    Some((State::Grass, f, _)) if f < 0.45 => ',',
                    Some((State::Grass, _, _)) => ';',
                    None => '?',
                }
            };
            line.push(ch);
            x += CELL / 2.0;
        }
        println!("|{line}|");
    }
}

fn main() {
    let seed = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let mut w = World::new(seed, 6.0);
    w.run.thumb(0.0, true);
    let mut shown = 0.0;
    let (mut hot, mut frames) = (0, 0);
    for i in 0..(60 * 90) {
        let x = w.pilot();
        w.run.thumb(x, false);
        w.step(1.0 / 60.0);
        let t = i as f64 / 60.0;
        frames += 1;
        let (_, near) = w.fire.under(w.run.x, w.z + 15.0, 14.0);
        if near < 1.0 {
            hot += 1;
        }
        if !w.run.going() {
            println!(
                "DIED at t {t:.1} dist {:.0} hoppers {}",
                w.run.dist,
                w.life.hoppers.len()
            );
            show(&w);
            for _ in 0..40 {
                w.step(1.0 / 60.0);
            }
            w.run.thumb(0.0, true);
        } else if t - shown > 15.0 {
            shown = t;
            println!(
                "t {t:.1} dist {:.0} speed {:.1} hoppers {} took {}",
                w.run.dist,
                w.run.speed,
                w.life.hoppers.len(),
                w.took
            );
            show(&w);
        }
    }
    println!(
        "near flames {:.0}% of the time",
        100.0 * hot as f64 / frames as f64
    );
}
