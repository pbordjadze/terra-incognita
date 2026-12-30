//! Writes the toy's played plans: a navigator turning the phone (its compass) to sight the sun through the
//! stone and looking back to the course between, worked out against the voyage itself so each sighting
//! lands (the voyage is seeded, so the plan plays the same in the check).
//!
//! `cd toys && cargo run --release -p sunstone --example plans -- sunstone/plans`
//!
//! Writes `start.json` (one careful crossing, filmed with sound, then the landfall), `pass.json` (three
//! crossings: a careful navigator, a careless one, then the phone left alone; stills of each landfall) and
//! `drag.json` (the touch way: the first sightings by a finger). `PLANS_DEBUG=1` prints each sighting,
//! `PLANS_TRACE=1` the navigator's hand a few times a second.

use std::fmt::Write as _;
use sunstone::geo::wrap;
use sunstone::helm::Helm;
use sunstone::voyage::{Event, Hands, Phase, Voyage};

/// The phone's heading when the plan starts (any: the toy reads only its turns).
const H0: f64 = 200.0;
const DT: f64 = 1.0 / 60.0;

/// How a navigator plays: how often they sight (s), how close they settle (degrees), how fast they turn.
#[derive(Clone, Copy)]
struct Style {
    every: f64,
    slop: f64,
    speed: f64,
    idle: bool,
    /// Out by `slop` one way, then the other: a careless hand, not a stone that reads wrong.
    flip: bool,
}

enum Doing {
    /// Looking ahead until it is time to sight again.
    Watch(f64),
    /// Turning past the sun's line (overshoot), then back onto it, then holding.
    Sweep {
        target: f64,
        over: f64,
        past: bool,
    },
    Hold(f64),
}

struct Bot {
    style: Style,
    facing: f64,
    doing: Doing,
    /// How far out this sighting is settled.
    slop: f64,
}

impl Bot {
    fn want(&mut self, v: &Voyage) -> f64 {
        let s = self.style;
        let (az, _) = v.sun();
        match self.doing {
            Doing::Watch(until) => {
                if v.t > until {
                    if s.flip {
                        self.slop = -self.slop;
                    }
                    let near = if wrap(self.facing - az).abs() <= 90.0 {
                        az
                    } else {
                        az + 180.0
                    };
                    let target = near + self.slop;
                    let side = wrap(target - self.facing).signum();
                    self.doing = Doing::Sweep {
                        target,
                        over: target + side * 15.0,
                        past: false,
                    };
                }
                v.course()
            }
            Doing::Sweep { target, over, past } => {
                // the sun's line moves on while the hand works: follow it
                let near = |f: f64| {
                    if wrap(f - az).abs() <= 90.0 {
                        az
                    } else {
                        az + 180.0
                    }
                };
                let drift = wrap(near(target) + self.slop - target);
                let (target, over) = (target + drift, over + drift);
                // overshoot a little, then come back slowly, as a hand does watching the dots
                if !past {
                    let past = wrap(over - self.facing).abs() < 1.0;
                    self.doing = Doing::Sweep { target, over, past };
                    over
                } else {
                    if wrap(target - self.facing).abs() < 1.0 {
                        self.doing = Doing::Hold(v.t);
                    } else {
                        self.doing = Doing::Sweep {
                            target,
                            over,
                            past: true,
                        };
                    }
                    target
                }
            }
            Doing::Hold(since) => {
                let near = if wrap(self.facing - az).abs() <= 90.0 {
                    az
                } else {
                    az + 180.0
                };
                let target = near + self.slop;
                if (v.sighted.is_some_and(|(t, _, _)| t >= since) && v.t - since > 0.9)
                    || v.t - since > 4.0
                {
                    self.doing = Doing::Watch(v.t + s.every);
                }
                target
            }
        }
    }

    fn step(&mut self, v: &Voyage, dt: f64) -> f64 {
        if self.style.idle || v.phase != Phase::Sail {
            return 0.0;
        }
        let want = self.want(v);
        let slow = matches!(self.doing, Doing::Sweep { past: true, .. });
        let speed = if slow {
            self.style.speed * 0.3
        } else {
            self.style.speed
        };
        let d = wrap(want - self.facing);
        let step = d.clamp(-speed * dt, speed * dt);
        self.facing = (self.facing + step).rem_euclid(360.0);
        step
    }
}

/// Plays crossings with these navigators as the check plays the plan: a frame at a time at `fps`, the
/// phone's heading given each frame it turns, through the toy's own hands (`Helm`); the phone's heading
/// events, and when each crossing came ashore.
fn play(
    v: &mut Voyage,
    styles: &[Style],
    fps: f64,
    events: &mut String,
    ashore: &mut Vec<f64>,
    sights: &mut Vec<f64>,
) -> f64 {
    let dt = 1.0 / fps;
    let mut helm = Helm::new(v.heading);
    let mut phone = H0;
    let mut frame = 0u32;
    let mut t = 0.0;
    let _ = write!(events, "{{\"t\": 0, \"heading\": {H0}}}");
    // the first frame: the compass's first reading, no time yet
    let h = helm.hands(Some(phone), v.phase, 0.0);
    v.step(0.0, &h);
    v.events.clear();
    // the touch that passes the phone on: when it went down (it lifts 0.08 s later, in the next round)
    let mut tap: Option<f64> = None;
    for (i, &style) in styles.iter().enumerate() {
        let mut bot = Bot {
            style,
            facing: helm.facing,
            doing: Doing::Watch(2.0),
            slop: style.slop,
        };
        let mut tapped = false;
        loop {
            frame += 1;
            t = f64::from(frame) / fps;
            // what the check hands the toy before the frame's update: the finger, then the compass
            if tap.is_some_and(|at| t >= at + 0.08 - 1e-9) {
                helm.lift();
                tap = None;
            }
            let step = bot.step(v, dt);
            if std::env::var("PLANS_TRACE").is_ok() && frame.is_multiple_of(6) {
                let d = match bot.doing {
                    Doing::Watch(u) => format!("watch {u:.1}"),
                    Doing::Sweep { target, over, past } => {
                        format!("sweep {target:.1} {over:.1} {past}")
                    }
                    Doing::Hold(s) => format!("hold {s:.1}"),
                };
                eprintln!(
                    "{t:.1} vt {:.1} bot {:.1} helm {:.1} sun {:.1} images {:.2} {d}",
                    v.t,
                    bot.facing,
                    helm.facing,
                    v.sun().0,
                    v.images[0] - v.images[1]
                );
            }
            if step != 0.0 {
                phone = (phone + step).rem_euclid(360.0);
                let _ = write!(events, ", {{\"t\": {t:.4}, \"heading\": {phone:.3}}}");
            }
            if let Phase::Ashore(since) = v.phase {
                if ashore.len() == i {
                    ashore.push(t);
                }
                if since > 5.5 && !tapped {
                    if i + 1 == styles.len() {
                        break;
                    }
                    // the next player takes the phone with a touch once the coast is laid
                    let _ = write!(events, ", {{\"t\": {t:.4}, \"tap\": [200, 300]}}");
                    helm.finger = true;
                    helm.next = true;
                    tap = Some(t);
                    tapped = true;
                }
            }
            let h = helm.hands(Some(phone), v.phase, dt);
            v.step(dt, &h);
            let (course, heading) = (v.course(), v.heading);
            let mut began = false;
            for e in v.events.drain(..) {
                match e {
                    Event::Sighted(err, behind) => {
                        sights.push(t);
                        if std::env::var("PLANS_DEBUG").is_ok() {
                            eprintln!("{t:.1}: sighted {err:.2} behind {behind} course {course:.1} heading {heading:.1}");
                        }
                    }
                    Event::Began => began = true,
                    _ => {}
                }
            }
            if began {
                helm.began(v.heading);
                break;
            }
        }
    }
    t
}

fn main() {
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "sunstone/plans".into());
    let careful = Style {
        every: 4.0,
        slop: -0.5,
        speed: 70.0,
        idle: false,
        flip: false,
    };
    let careless = Style {
        every: 18.0,
        slop: 3.0,
        speed: 90.0,
        idle: false,
        flip: true,
    };
    let alone = Style {
        every: 0.0,
        slop: 0.0,
        speed: 0.0,
        idle: true,
        flip: false,
    };

    let mut v = Voyage::new(sunstone::SEED);
    let mut ev = String::new();
    let mut ashore = Vec::new();
    let mut sights = Vec::new();
    let end = play(&mut v, &[careful], 18.0, &mut ev, &mut ashore, &mut sights);
    let a = ashore[0];
    let start = format!(
        "{{\"_\": \"Played by the compass: a navigator turns the phone past the sun's line and back until the stone's two dots match, holds still for the sighting (the dots ringed in foil, a burst of rays, the sun shown a moment), then looks ahead; again every few seconds of the day. The ship comes ashore and the coast is laid: Greenland from the sea, the cairn at Hvarf, and the ship come in big and sailed down to its place near the cairn. Written by examples/plans.rs.\", \"size\": [1179, 2556], \"ppp\": 3, \"seconds\": {:.1}, \"fps\": 18, \"events\": [{ev}], \"film\": {{\"from\": 0, \"to\": {:.1}, \"every\": 0.0556}}, \"shots\": [{{\"t\": 1.0, \"name\": \"dawn\"}}, {{\"t\": {:.1}, \"name\": \"sighting\"}}, {{\"t\": 18.0, \"name\": \"noon\"}}, {{\"t\": {:.1}, \"name\": \"ashore\"}}, {{\"t\": {:.1}, \"name\": \"landfall\"}}], \"audio\": true}}\n",
        end + 0.5,
        end + 0.5,
        // just after the first sighting: the sun's disc cut and growing, the stone's frame lit
        sights.first().map_or(6.0, |t| t + 0.6),
        a + 0.5,
        a + 5.0
    );
    std::fs::write(format!("{dir}/start.json"), start).expect("write start.json");

    let mut v = Voyage::new(sunstone::SEED);
    let mut ev = String::new();
    let mut ashore = Vec::new();
    let end = play(
        &mut v,
        &[careful, careless, alone],
        12.0,
        &mut ev,
        &mut ashore,
        &mut Vec::new(),
    );
    let mut shots = String::new();
    for (i, t) in ashore.iter().enumerate() {
        let _ = write!(
            shots,
            "{}{{\"t\": {:.1}, \"name\": \"landfall-{}\"}}",
            if i > 0 { ", " } else { "" },
            t + 5.0,
            i + 1
        );
    }
    let offs: Vec<String> = v
        .marks
        .iter()
        .flatten()
        .map(|m| format!("{} {:.0} km", m.who, m.off()))
        .collect();
    eprintln!("pass: {}", offs.join(", "));
    let pass = format!(
        "{{\"_\": \"Pass the phone: a careful navigator (a sighting every few seconds, held close), then a careless one (seldom, a few degrees out), then no one at all; each navigated landfall keeps the earlier ships off the coast where they landed, each with its sign on its sail; the round no one navigated ends with its grey ship alone, far from the cairn, sailing on with its wake behind it. Written by examples/plans.rs.\", \"size\": [1179, 2556], \"ppp\": 3, \"seconds\": {:.1}, \"fps\": 12, \"events\": [{ev}], \"shots\": [{{\"t\": 20.0, \"name\": \"careful\"}}, {shots}]}}\n",
        end + 0.5
    );
    std::fs::write(format!("{dir}/pass.json"), pass).expect("write pass.json");
    drag(&dir, careful);
}

/// The touch way: the same navigator's first sightings played by a finger dragging the scene (drag left
/// and the eye turns right), lifted and put down again when it nears the glass's edge.
fn drag(dir: &str, style: Style) {
    const W: f64 = 390.0;
    const Y: f64 = 470.0;
    let mut v = Voyage::new(sunstone::SEED);
    let mut bot = Bot {
        style,
        facing: v.heading,
        doing: Doing::Watch(2.0),
        slop: style.slop,
    };
    let mut ev = String::new();
    let mut t = 0.0;
    let mut x = W * 0.5;
    let mut id = 1;
    let mut down = false;
    let mut last = -1.0;
    let mut turned = 0.0;
    while t < 16.0 {
        let step = bot.step(&v, DT);
        turned += step.abs();
        v.step(
            DT,
            &Hands {
                facing: Some(bot.facing),
                turning: step.abs() / DT,
                played: turned > 10.0,
                next: false,
            },
        );
        v.events.clear();
        t += DT;
        let moving = step.abs() > 1e-6;
        if moving && !down {
            x = W * 0.5;
            let _ = write!(
                ev,
                "{}{{\"t\": {:.3}, \"down\": [{:.1}, {Y}], \"id\": {id}}}",
                if ev.is_empty() { "" } else { ", " },
                t,
                x
            );
            down = true;
            last = t;
        }
        if down {
            x -= step * W / 64.0;
            if t - last >= 1.0 / 30.0 {
                let _ = write!(
                    ev,
                    ", {{\"t\": {:.3}, \"move\": [{:.1}, {Y}], \"id\": {id}}}",
                    t, x
                );
                last = t;
            }
            if !moving || !(30.0..=W - 30.0).contains(&x) {
                let _ = write!(
                    ev,
                    ", {{\"t\": {:.3}, \"up\": [{:.1}, {Y}], \"id\": {id}}}",
                    t, x
                );
                down = false;
                id += 1;
            }
        }
    }
    let plan = format!(
        "{{\"_\": \"The touch way: a finger drags the scene (drag left and the eye turns right) past the sun's line and back until the stone's two dots match, and holds: the dots ringed in foil, a burst of rays. Written by examples/plans.rs.\", \"size\": [1179, 2556], \"ppp\": 3, \"seconds\": 16, \"fps\": 18, \"events\": [{ev}], \"shots\": [{{\"t\": 1.5, \"name\": \"before\"}}, {{\"t\": 3.6, \"name\": \"sighted\"}}, {{\"t\": 9.0, \"name\": \"again\"}}, {{\"t\": 15.5, \"name\": \"after\"}}], \"audio\": true}}\n"
    );
    std::fs::write(format!("{dir}/drag.json"), plan).expect("write drag.json");
}
