//! Plays goes headless and prints how each ended, to tune how hard they get:
//! `cd toys && cargo run --release -p qeswachaka --example goes -- [idle|wait|haul] [goes]`.
//! idle: no finger at all; wait: holds him whenever the wind at the bridge passes 7 m/s or he falters;
//! hold: a finger on him the whole time;
//! haul: holds only when he falters, and hauls floor and handrails as tight as the month's grass will bear.
use qeswachaka::game::Game;
use qeswachaka::walker::State;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let policy = args
        .get(1)
        .map(String::as_str)
        .unwrap_or("idle")
        .to_string();
    let goes: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(14);
    let mut g = Game::new();
    let (mut most, mut t, mut peak_wind) = (0.0f64, 0.0, 0.0f64);
    let mut done = 0;
    while done < goes {
        let wind = g.go.wind(g.go.t, 0.0).abs();
        let crossing = g.walker.state == State::Crossing;
        if policy != "idle" {
            let fear = match policy.as_str() {
                "wait" => wind > 7.0,
                "hold" => true,
                _ => false,
            };
            g.walker.held = crossing && (fear || g.walker.trouble > 0.7);
        }
        if policy == "haul" {
            // tighten while the grass bears it, ease off when a cable nears its strength
            for grp in 0..2 {
                let (_, k) = g.bridge.strain(grp);
                let s = g.bridge.slack[grp] + if k > 0.5 { 0.004 } else { -0.002 };
                g.haul(grp, s.max(-1.8));
            }
        }
        let h = g.step(1.0 / 60.0);
        t += 1.0 / 60.0;
        if crossing {
            most = most.max(g.walker.trouble);
            peak_wind = peak_wind.max(wind);
        }
        if h.made || h.lost {
            let (pull, k) = g.bridge.strain(0);
            println!(
                "go {:2} month {:2} load {:4.1} kg wind<= {:4.1} {:9} at {:5.1}s  worst trouble {:.2} floor {:.0} N ({:.2}) broken {}",
                g.go.n, g.go.month, g.go.load_kg, peak_wind,
                if h.made { "made" } else { "lost" }, t, most, pull, k, g.bridge.broken()
            );
            most = 0.0;
            peak_wind = 0.0;
            t = 0.0;
            done += 1;
        }
    }
}
