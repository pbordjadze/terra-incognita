//! The match without pictures: a whole duel played headless, one side held by a scripted thumb (held for
//! `hold` seconds, then let go, again and again) and the other by the ram's own mind, printing each clash,
//! fall and point; to tune the ledge's numbers.
//!
//!     cd toys && cargo run --release -p rams --example match -- [hold seconds] [match seconds]
use rams::duel::Duel;
use rams::ledge::Ev;
use toy_kit::rounds::Event;
use toy_kit::{Phase, PointerEvent};

fn main() {
    let args: Vec<f64> = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse().ok())
        .collect();
    let hold = args.first().copied().unwrap_or(0.8);
    let secs = args.get(1).copied().unwrap_or(90.0);
    let mut d = Duel::new([393.0, 852.0]);
    let near = [196.0, 700.0];
    let ev = |phase, t| PointerEvent {
        id: 1,
        phase,
        x: near[0],
        y: near[1],
        t,
    };
    let dt = 1.0 / 120.0;
    let mut t = 0.0;
    d.pointer(&ev(Phase::Down, 0.5));
    d.pointer(&ev(Phase::Up, 0.55));
    let mut down = false;
    let mut next = 4.0;
    while t < secs {
        t += dt;
        if t >= next {
            down = !down;
            d.pointer(&ev(if down { Phase::Down } else { Phase::Up }, t));
            next = t + if down { hold } else { 1.2 };
        }
        let told = d.step(t, dt);
        if std::env::var("TRACE").is_ok() && (t * 4.0).fract() < dt * 4.0 {
            let r = &d.ledge.rams;
            println!(
                "{t:6.2} {:?} d {:.2} {:?} | d {:.2} {:?}",
                d.m.stage(),
                r[0].d,
                r[0].act,
                r[1].d,
                r[1].act
            );
        }
        for e in &told.ledge {
            match e {
                Ev::Clash { closing, slide, .. } => {
                    println!("{t:6.2} clash closing {closing:.1} m/s, slide {slide:+.2}")
                }
                Ev::Fell { ram } => println!("{t:6.2} ram {ram} fell"),
                _ => {}
            }
        }
        for e in &told.rounds {
            if matches!(e, Event::Point(_) | Event::Won(_) | Event::Go) {
                println!("{t:6.2} {e:?} {}", d.m.say());
            }
        }
    }
}
