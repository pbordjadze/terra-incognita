//! The hunt played without pictures, to see its rules at work: a hunter alone following the reserve's
//! bird (tapping a few metres past it whenever it waits), smoking the nest and cutting it open, printing the
//! hunt every half second. With `idle` he never moves or calls, so the bird gives up; with `nocall` the call
//! switch is off.
//!
//!     cd toys && cargo run --release -p honeyguide --example trace -- [seconds] [idle|nocall]

use honeyguide::hunt::{Phase, CHOPS};
use honeyguide::play::Play;
use toy_kit::together::Line;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let secs: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(60.0);
    let mode = args.get(2).map(String::as_str).unwrap_or("");
    let mut p = Play::new(0x00A5_5A11);
    let mut line = Line::default();
    if mode == "nocall" {
        p.switch(&mut line, 0, false);
    }
    let dt = 1.0 / 60.0;
    let mut t = 0.0;
    let mut next = 0.0;
    let mut held = false;
    let mut cuts = 0;
    while t < secs {
        p.update(&mut line, t, dt);
        if mode != "idle" && t >= next {
            next = t + 0.5;
            act(&mut p, t, &mut held, &mut cuts);
        }
        if (t * 2.0).fract() < dt * 2.0 {
            let w = &p.world;
            let (b, _) = p.bird();
            let (at, u) = b.pos(w.clock);
            println!(
                "t {t:5.1} {:?} me {:6.2} bird {:5.1},{:4.1} {} tree {} nest {} ({:5.1}) smoke {:.2} cuts {}/{} combs {} patience {:.2}",
                w.phase, p.me.x, at[0], at[1], if u < 1.0 { "fly" } else { "sit" }, b.tree, w.nest, w.nest_x(), w.smoke, w.chops, CHOPS, w.combs, w.patience
            );
        }
        for e in &p.evs {
            println!("        {e:?}");
        }
        t += dt;
    }
}

fn act(p: &mut Play, t: f64, held: &mut bool, cuts: &mut u32) {
    let w = p.world;
    match w.phase {
        Phase::Found if (p.me.x - w.nest_x()).abs() < 2.0 => {
            if w.smoke < 0.8 && !*held {
                p.down(w.nest_x(), t);
                *held = true;
            } else if w.smoke >= 0.8 && *held {
                p.up(w.nest_x());
                *held = false;
            } else if !*held {
                p.down(w.nest_x(), t);
                p.up(w.nest_x());
                *cuts += 1;
            }
        }
        Phase::Found => {
            p.down(w.nest_x(), t);
            p.up(w.nest_x());
        }
        Phase::Guide => {
            let (b, _) = p.bird();
            let x = b.pos(w.clock).0[0];
            p.down(x + 1.0, t);
            p.up(x + 1.0);
        }
        Phase::Search | Phase::Feast => {
            if !*held && w.phase == Phase::Search {
                p.down(p.me.x, t);
                *held = true;
            } else if *held {
                p.up(p.me.x);
                *held = false;
            }
        }
    }
}
