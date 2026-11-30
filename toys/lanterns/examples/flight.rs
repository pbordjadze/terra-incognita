//! One lantern's flight, printed: how long it takes to pull, and how high and far it goes for a range of holds.
//! `cargo run --release -p lanterns --example flight` (real seconds; the toy runs them `PACE` times faster).
use lanterns::rng::Rng;
use lanterns::sky::{Lantern, Stage, PACE};

fn main() {
    let on = [true; 3];
    for hold in [
        5.0f32, 10.0, 15.0, 20.0, 30.0, 45.0, 60.0, 90.0, 120.0, 160.0,
    ] {
        let mut rng = Rng::new(11);
        let mut l = Lantern::lit([0.0, 8.0, 0.0], true, &mut rng);
        l.catches = f32::INFINITY;
        let mut t = 0.0;
        let mut pulls_at = None;
        while t < hold {
            l.step(0.05, &on, 1.0, &mut rng);
            t += 0.05;
            if pulls_at.is_none() && l.pull(true) > 0.0 {
                pulls_at = Some(t);
            }
        }
        let held_in = l.inside - 273.15;
        l.let_go();
        let (mut top, mut tt, mut flame_out) = (0.0f32, 0.0f32, None);
        while l.stage != Stage::Gone && tt < 1200.0 {
            l.step(0.05, &on, 1.0, &mut rng);
            tt += 0.05;
            top = top.max(l.pos[2]);
            if flame_out.is_none() && l.fuel <= 0.0 {
                flame_out = Some(tt);
            }
            if l.sagged {
                break;
            }
        }
        println!(
            "hold {hold:5.0} s ({:4.1} toy s): inside {held_in:5.1} C, pulls after {:?} s; {} top {top:5.0} m, flight {tt:5.0} s, out at {:?}, drift {:5.0} m",
            hold / PACE,
            pulls_at.map(|p| p.round()),
            if l.sagged { "SAGGED" } else { "" },
            flame_out.map(|f| f.round()),
            (l.pos[0].powi(2) + (l.pos[1] - 8.0).powi(2)).sqrt()
        );
    }
}
