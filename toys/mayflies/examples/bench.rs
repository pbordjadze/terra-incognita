//! What a frame of the toy costs on the CPU, without the GPU: the swarm's poses, a drawing traced, the fish.
//! `cd toys && cargo run --release -p mayflies --example bench` (prints the worst and the mean, ms).
use mayflies::evening::{sigma_of, OPENING_HOUR};
use mayflies::events::{Events, Shade};
use mayflies::sheet::{self, Bank, Scene};
use mayflies::swarm::Swarm;
use mayflies::trace::Tracer;
use mayflies::view::View;

fn main() {
    let t0 = toy_kit::wall_clock();
    let mut swarm = Swarm::new(1, [true; 4]);
    println!(
        "a new evening: {:.2} ms",
        (toy_kit::wall_clock() - t0) * 1e3
    );
    let bank = Bank::new(1);
    let mut events = Events::new();
    let mut tracer = Tracer::new();
    let view = View::new([393.0, 852.0]);
    let (mut worst_draw, mut worst_ev, mut sum) = (0.0f64, 0.0f64, 0.0);
    let mut low = 0;
    let n = 8 * 60;
    for k in 0..n {
        let t = k as f64 / 8.0;
        let s = sigma_of(OPENING_HOUR) + t;
        let a = toy_kit::wall_clock();
        events.update(&mut swarm, s, t, low, &view);
        let b = toy_kit::wall_clock();
        let scene = Scene {
            swarm: &swarm,
            events: &events,
            shade: Shade::default(),
            bank: &bank,
            view,
            sigma: s,
            t,
            n: k,
        };
        let tally = sheet::draw(&mut tracer, &scene);
        low = tally.low;
        let c = toy_kit::wall_clock();
        worst_ev = worst_ev.max(b - a);
        worst_draw = worst_draw.max(c - b);
        sum += c - b;
        if k % 80 == 0 {
            println!(
                "t {t:5.1}: {:5.2} ms drawing, {} segments, {} flying",
                (c - b) * 1e3,
                tracer.segments(),
                tally.flying
            );
        }
    }
    println!(
        "drawing: worst {:.2} ms, mean {:.2} ms; fish: worst {:.2} ms",
        worst_draw * 1e3,
        sum / n as f64 * 1e3,
        worst_ev * 1e3
    );
}
