//! The carousel run headless, alone (you circling, the pod with you), to tune the herding: each second the
//! ball's tightness, the fish left, the leak through the widest gap and the catch.
//!
//! `cd toys && cargo run --release -p carousel --example sim -- [seconds] [switches off, e.g. 0,3 or -] [flash every s] [slap every s]`
use carousel::sea::{Sea, Steer};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let secs: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(90.0);
    let mut s = Sea::new(0.0);
    if let Some(off) = args.get(2) {
        for i in off.split(',').filter_map(|x| x.parse::<usize>().ok()) {
            if i < 4 {
                s.on[i] = false;
            }
        }
    }
    let flash: f64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(0.0);
    let slap: f64 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(0.0);
    s.seat(&[0], 0.0);
    let dt = 1.0 / 30.0;
    let mut t = 0.0;
    let mut next = 0.0;
    while t < secs {
        s.swim(0, Steer::default(), dt, t);
        if flash > 0.0 && (t % flash) < dt {
            s.orcas[0].flash = t;
        }
        if slap > 0.0 && (t % slap) < dt && s.dense > 0.6 {
            let a = s.orcas[0].a;
            s.strike(0, a, t);
        }
        s.run(t, dt);
        if t >= next {
            next += 1.0;
            println!(
                "{t:5.1} dense {:.2} school {:5.0} leak {:.2} r {:.1} depth {:5.1} eaten {:3} gulls {:2} boil {:.2} {:?}",
                s.dense, s.school, s.leak, s.radius(), s.depth(t), s.eaten, s.gulls(), s.boiling(t), s.phase
            );
        }
        t += dt;
    }
}
