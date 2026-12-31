//! The dam without pictures: prints the arm's head, the front, the tunnel and the flow every half second,
//! and each event, to tune the sequence's timing. Switches off by index after `--`:
//! `cd toys && cargo run --release -p peritomoreno --example trace -- [seconds] [off-index...]`
use peritomoreno::dam::Dam;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let secs: f64 = args.first().and_then(|a| a.parse().ok()).unwrap_or(120.0);
    let mut d = Dam::new();
    for a in args.iter().skip(1) {
        if let Ok(i) = a.parse::<usize>() {
            if i < 3 {
                d.on[i] = false;
            }
        }
    }
    let dt = 1.0 / 60.0;
    let mut t = 0.0;
    let mut next = 0.0;
    while t < secs {
        d.run(dt);
        for e in d.events.drain(..) {
            if !matches!(
                e,
                peritomoreno::dam::Event::Splash { .. } | peritomoreno::dam::Event::Block { .. }
            ) {
                println!("{t:6.2}  {e:?}");
            }
        }
        if t >= next {
            println!(
                "{t:6.2}  head {:5.1}  front {:6.1}  arch {:5.1}  half {:5.1}  roof {:5.1}  flow {:7.0}  blocks {}",
                d.head, d.front, d.arch, d.half, d.roof(), d.flow, d.blocks.len()
            );
            next += 0.5;
        }
        t += dt;
    }
}
