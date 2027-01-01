//! A night played headless, the ships' fates and the count printed, to tune the sea: `cargo run --release
//! -p lighthouses --example night -- [seed] [kept 0|1] [verbose 0|1] [nights] [both]` (kept: both horns sounded whenever
//! full and both clocks wound when low, as an attentive keeper would; else nothing touched).
use lighthouses::sea::{World, LIGHTS, NIGHT};
use lighthouses::ships::Fate;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seed: u32 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    let kept = a.get(2).is_some_and(|s| s == "1");
    let verbose = a.get(3).is_some_and(|s| s == "1");
    let mut w = World::new(seed);
    // the player keeps La Vieille; Ar-Men keeps itself unless `both`
    w.keep(lighthouses::sea::VIEILLE, lighthouses::sea::Keep::Me);
    if a.get(5).is_some_and(|s| s == "both") {
        w.keep(lighthouses::sea::AR_MEN, lighthouses::sea::Keep::Me);
    }
    let (mut through, mut lost) = (0, 0);
    let nights: usize = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(1);
    for sec in 0..(NIGHT as usize * nights) {
        for _ in 0..30 {
            w.step(1.0 / 30.0);
            for e in w.events.drain(..) {
                match e {
                    lighthouses::sea::Event::Through { .. } => through += 1,
                    lighthouses::sea::Event::Wreck { .. } => lost += 1,
                    _ => {}
                }
                if verbose {
                    println!("{:6.1} {:?}", w.t, e);
                }
            }
        }
        if kept {
            for i in 0..LIGHTS {
                w.wind(i, w.lights[i].wound < 0.5);
                if w.lights[i].air > 0.8 {
                    w.sound(i, true);
                }
            }
        }
        if verbose && sec % 5 == 0 {
            for s in &w.ships {
                if s.fate == Fate::Sailing {
                    println!(
                        "  ship {} r{} x {:.2} d {:.2} h {:.2} fix {:.2} fog {:.2}",
                        s.id,
                        s.route,
                        s.x,
                        s.d,
                        s.h,
                        s.fix,
                        w.fog(s.x, s.d)
                    );
                }
            }
        }
    }
    println!(
        "seed {seed} kept {kept}: through {through} lost {lost} banks {}",
        w.banks.len()
    );
}
