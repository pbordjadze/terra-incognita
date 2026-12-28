//! Counts the burning and burnt cells by distance ahead of the kite over a minute (a tuning aid):
//! `cargo run --release -p firehawks --example count`.
use firehawks::fire::{State, CELL, COLS, ROWS};
use firehawks::world::World;

fn main() {
    let mut w = World::new(2, 6.0);
    for i in 0..(60 * 60) {
        w.step(1.0 / 60.0);
        if i % 300 == 0 {
            let mut bands = [(0, 0); 6];
            for r in w.fire.row0..w.fire.row0 + ROWS as i64 {
                let z = (r as f64 + 0.5) * CELL - w.z;
                let b = ((z + 20.0) / 30.0).floor().clamp(0.0, 5.0) as usize;
                for c in 0..COLS {
                    match w.fire.cell(r, c).state {
                        State::Burning { .. } => bands[b].0 += 1,
                        State::Black { .. } => bands[b].1 += 1,
                        _ => {}
                    }
                }
            }
            println!("t {:>4.0} z {:>5.0} next {:?}", i as f64 / 60.0, w.z, bands);
        }
    }
}
