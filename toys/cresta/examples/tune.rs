//! A ride printed second by second, to tune the run: where the rider is, how fast, how far across, and
//! how it ended. `cd toys && cargo run --release -p cresta --example tune -- [pilot|hands|cock|plan <plan.json>]`:
//! the run's own pilot, no hands at all, the pilot's line into Shuttlecock at speeds from 18 to 32 m/s
//! (which it holds, which fly out: `run::SHUTTLECOCK_HOLDS`), or a plan's tilts (its `gravity` events,
//! eased as the check eases them) played through the rounds as the toy plays them.
use cresta::game::{Game, Input, Stage};
use cresta::run::{pilot, Course, Hands, Ride, CORNERS};

/// A plan's tilts, as the phone feels them at `t` (each eased linearly over its `for`).
fn gravity(events: &[serde_json::Value], t: f64) -> Option<[f64; 3]> {
    let mut g: Option<[f64; 3]> = None;
    for e in events {
        let (Some(at), Some(to)) = (e["t"].as_f64(), e["gravity"].as_array()) else {
            continue;
        };
        if at > t {
            break;
        }
        let to = [to[0].as_f64()?, to[1].as_f64()?, to[2].as_f64()?];
        let k = e["for"].as_f64().map_or(1.0, |f| ((t - at) / f).min(1.0));
        let from = g.unwrap_or(to);
        g = Some(std::array::from_fn(|i| from[i] + (to[i] - from[i]) * k));
    }
    g
}

fn plan(path: &str) {
    let p: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("plan")).expect("json");
    let events = p["events"].as_array().cloned().unwrap_or_default();
    let secs = p["seconds"].as_f64().unwrap_or(60.0);
    let c = Course::new();
    let mut g = Game::new();
    let dt = 1.0 / 60.0;
    let mut t = 0.0;
    let mut next = 0.0;
    let mut stage = Stage::Ride;
    while t < secs {
        let i = Input {
            gravity: gravity(&events, t),
            finger: None,
            touched: None,
        };
        g.update(&c, &i, dt);
        if std::mem::discriminant(&g.stage) != std::mem::discriminant(&stage) {
            println!(
                "t {t:5.1}: {:?} (player {:?}, ride time {:?}, out {:?})",
                g.stage,
                g.player,
                g.ride.time,
                g.ride.out.map(|o| o.1)
            );
            stage = g.stage;
        }
        if t >= next {
            let r = &g.ride;
            println!(
                "t {t:5.1} s {:6.1} v {:5.1} u {:+.2} lean {:+.2} rake {:.2} player {:?}",
                r.s, r.v, r.u, g.hands.lean, g.hands.rake, g.player
            );
            next += 1.0;
        }
        t += dt;
    }
}

fn main() {
    let how = std::env::args().nth(1).unwrap_or_else(|| "pilot".into());
    if how == "cock" {
        return cock();
    }
    if how == "pilotplan" {
        return pilot_plan(
            std::env::args()
                .nth(2)
                .map_or(0.0, |o| o.parse().unwrap_or(0.0)),
        );
    }
    if how == "plan" {
        return plan(&std::env::args().nth(2).expect("a plan"));
    }
    let c = Course::new();
    let mut r = Ride::new();
    let dt = 1.0 / 120.0;
    let mut next = 0.0;
    let mut most_up = 0.0f64;
    while r.going() && r.age < 200.0 {
        let h = match how.as_str() {
            "hands" => Hands::default(),
            _ => pilot(&c, &r),
        };
        let e = r.step(&c, dt, h);
        most_up = most_up.max(r.u.abs());
        if e.bang > 0.0 {
            println!("  bang {:.2} at {:.0} m", e.bang, r.s);
        }
        if e.landed {
            println!("  landed at {:.0} m", r.s);
        }
        if r.age >= next {
            let bend = Course::bend(r.s).map(|i| CORNERS[i].0).unwrap_or("");
            println!(
                "t {:5.1} clock {:5.1} s {:6.1} v {:5.1} ({:4.0} mph) u {:+.2} rake {:.2} lean {:+.2} {bend}",
                r.age, r.clock, r.s, r.v, r.v * 2.237, r.u, r.hands.rake, r.hands.lean
            );
            next += 1.0;
        }
    }
    println!("time {:?} out {:?} widest {most_up:.2}", r.time, r.out);
}

/// The pilot's hands as a plan's tilts (`pilotplan [offset s]`): a rest held tipped back, rolled to lean
/// and its top pulled back to rake, every quarter second, for a film of a whole round ridden by the phone.
fn pilot_plan(offset: f64) {
    let c = Course::new();
    let mut r = Ride::new();
    let dt = 1.0 / 240.0;
    let mut next = 0.0;
    let rest = 0.57f64.atan2(0.82);
    let mut out = Vec::new();
    while r.going() && r.age < 120.0 {
        let h = pilot(&c, &r);
        r.step(&c, dt, h);
        if r.age >= next && r.age > 1.0 {
            let x = (h.lean * 0.2 * 0.95).clamp(-0.3, 0.3);
            let p = rest
                + if h.rake > 0.05 {
                    0.06 + h.rake * 0.2
                } else {
                    0.0
                };
            out.push(format!(
                "{{\"t\": {:.2}, \"gravity\": [{x:.3}, {:.3}, {:.3}], \"for\": 0.2}}",
                r.age + offset,
                -p.sin(),
                -p.cos()
            ));
            next = r.age + 0.25;
        }
    }
    println!("[{}]", out.join(", "));
}

/// The pilot's line, raking to `v` m/s before Shuttlecock and then hands off the rakes: in or out.
fn cock() {
    let c = Course::new();
    let at = CORNERS[cresta::run::SHUTTLECOCK].1;
    for k in 0..15 {
        let want = 16.0 + k as f64;
        let mut r = Ride::new();
        let mut set = false;
        while r.going() && r.s < at + 120.0 && r.age < 200.0 {
            if !set && r.s > at - 40.0 {
                // the rider's speed 40 m before the bend, as if they came in at it
                r.v = want;
                set = true;
            }
            let mut h = pilot(&c, &r);
            h.rake = 0.0;
            r.step(&c, 1.0 / 240.0, h);
        }
        println!(
            "in at {want:4.1}: out {:?} (v at end {:.1})",
            r.out.map(|o| o.2),
            r.v
        );
    }
}
