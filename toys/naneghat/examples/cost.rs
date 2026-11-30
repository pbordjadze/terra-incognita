//! What a frame costs on the CPU: the air and water's step and a drawing's lay-out, timed over a run.
//!     cd toys && cargo run --release -p naneghat --example cost -- [seconds=12]
use naneghat::air::Gusts;
use naneghat::cuts::Cuts;
use naneghat::stand::{self, View};
use naneghat::water::Water;
use naneghat::weather::Sky;
use std::time::Instant;
fn main() {
    let secs: f32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(12.0);
    let (mut g, mut w, mut sky) = (Gusts::new(1), Water::new(2), Sky::new(3));
    let mut cuts = Cuts::default();
    let v = View::new(1179.0, 2556.0, 3.0, 0.0);
    let dt = 1.0 / 60.0;
    let (mut t, mut step_max, mut step_sum, mut lay_max, mut lay_sum, mut n, mut laid) =
        (0.0f32, 0.0f64, 0.0, 0.0f64, 0.0, 0, 0);
    let mut verts = 0;
    while t < secs {
        let a = Instant::now();
        g.step(dt);
        w.step(dt, g.now, t, true);
        sky.step(dt, g.now, t);
        let s = a.elapsed().as_secs_f64() * 1e3;
        step_max = step_max.max(s);
        step_sum += s;
        n += 1;
        if n % 5 == 0 {
            let a = Instant::now();
            stand::lay(&mut cuts, &v, &w, &sky, g.now, n as u32, t);
            let l = a.elapsed().as_secs_f64() * 1e3;
            lay_max = lay_max.max(l);
            lay_sum += l;
            laid += 1;
            verts = verts.max(cuts.v.len());
        }
        t += dt;
    }
    println!("step: mean {:.2} ms, worst {:.2} ms; lay: mean {:.2} ms, worst {:.2} ms, most vertices {verts} ({} parcels at the end)",
        step_sum / n as f64, step_max, lay_sum / laid as f64, lay_max, w.drops.len());
}
