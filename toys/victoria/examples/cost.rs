//! What a drawing costs on the CPU: the lilies run through a whole day at a phone's size, and every twelfth
//! of a second the cels are drawn afresh (drawing.rs), timed, with the triangles each makes. The GPU's side is
//! two full-screen passes and the cels' one draw.
//!
//!     cd toys && cargo run --release -p victoria --example cost
use victoria::cel::Sheet;
use victoria::drawing::Scene;
use victoria::life::{Life, DAY};
use victoria::scene::Cam;

fn main() {
    let cam = Cam::new(1179.0, 2556.0);
    let mut life = Life::new(victoria::SEED);
    let mut sheet = Sheet::default();
    let pads = victoria::scene::pads(1);
    let (mut worst, mut total, mut most, mut n) = (0.0f64, 0.0f64, 0usize, 0usize);
    let steps = (DAY * 12.0) as usize;
    for k in 0..steps {
        life.step(1.0 / 12.0);
        life.events.clear();
        let t0 = std::time::Instant::now();
        Scene {
            cam,
            life: &life,
            light: victoria::light(life.clock),
            n: k as i64,
            ppp: 3.0,
            ripples: &[],
            sparkles: &[],
            pads: &pads,
        }
        .draw(&mut sheet);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        worst = worst.max(ms);
        total += ms;
        most = most.max(sheet.v.len());
        n += 1;
    }
    println!(
        "drawings {n}: mean {:.3} ms, worst {:.3} ms, most vertices {most} ({:.1} MB uploaded at most)",
        total / n as f64,
        worst,
        most as f64 * std::mem::size_of::<victoria::cel::V>() as f64 / 1e6
    );
}
