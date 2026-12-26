//! The crowd without pictures: every few seconds, how many walkers are on the centre span and how many
//! walk, how in step they are, and the deck's sway; for tuning the model against the opening day's
//! reports (the sway about 75 mm at 1 Hz; people stopping to hold the handrails).
//!
//!     cd toys && cargo run --release -p bridge --example measure [-- <seconds> <dampers 0|1> <extra walkers>]

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let secs: f64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(240.0);
    let damped = a.get(2).is_some_and(|s| s == "1");
    let extra: f64 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(0.0);
    let mut c = bridge::crowd::Crowd::new(1);
    c.on[2] = !damped;
    c.add(extra);
    let dt = 1.0 / 60.0;
    let mut t = 0.0;
    let mut next = 0.0;
    while t < secs {
        c.run(dt, &mut |_, _| {});
        c.steps.clear();
        t += dt;
        if t >= next {
            let (all, walking) = c.on_span();
            println!(
                "{t:6.1} s  on span {all:4}  walking {walking:4}  order {:.2}  sway {:5.1} mm  force {:6.0} N",
                c.order(),
                c.amplitude() * 1000.0,
                c.force
            );
            next += 5.0;
        }
    }
}
