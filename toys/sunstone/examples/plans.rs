//! Writes the toy's played plans: a navigator turning the phone (its compass) to sight the sun through the
//! stone and looking back to the course between, worked out against the voyage itself so each sighting
//! lands (the voyage is seeded, so the plan plays the same in the check).
//!
//! `cd toys && cargo run --release -p sunstone --example plans -- sunstone/plans`
//!
//! Writes `start.json` (one careful crossing, filmed with sound, then the chart), `pass.json` (three
//! crossings: a careful navigator, a careless one, then the phone left alone; stills of each chart) and
//! `turn.json` (a short one: one sighting, close).

use std::fmt::Write as _;
use sunstone::geo::wrap;
use sunstone::voyage::{Hands, Phase, Voyage};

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
}

enum Doing {
    /// Looking at the course post until it is time to sight again.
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
}

impl Bot {
    fn want(&mut self, v: &Voyage) -> f64 {
        let s = self.style;
        let (az, _) = v.sun();
        match self.doing {
            Doing::Watch(until) => {
                if v.t > until {
                    let near = if wrap(self.facing - az).abs() <= 90.0 {
                        az
                    } else {
                        az + 180.0
                    };
                    let target = near + s.slop;
                    let side = wrap(target - self.facing).signum();
                    self.doing = Doing::Sweep {
                        target,
                        over: target + side * 12.0,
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
                let drift = wrap(near(target) + s.slop - target);
                let (target, over) = (target + drift, over + drift);
                // overshoot a little, then come back slowly, as a hand does watching the dots
                if !past {
                    let past = wrap(over - self.facing).abs() < 1.0;
                    self.doing = Doing::Sweep { target, over, past };
                    over
                } else {
                    if wrap(target - self.facing).abs() < 0.3 {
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
                let target = near + s.slop;
                if (v.sighted.is_some_and(|(t, _, _)| t >= since) && v.t - since > 0.9)
                    || v.t - since > 4.0
                {
                    self.doing = Doing::Watch(v.t + s.every);
                }
                target
            }
        }
    }

    fn step(&mut self, v: &Voyage) -> f64 {
        if self.style.idle {
            return self.facing;
        }
        let want = self.want(v);
        let slow = matches!(self.doing, Doing::Sweep { past: true, .. });
        let speed = if slow {
            self.style.speed * 0.3
        } else {
            self.style.speed
        };
        let d = wrap(want - self.facing);
        let step = d.clamp(-speed * DT, speed * DT);
        self.facing = (self.facing + step).rem_euclid(360.0);
        step
    }
}

/// Plays crossings with these navigators from `start` (s); the phone's heading events, and when each
/// crossing came ashore.
fn play(v: &mut Voyage, styles: &[Style], events: &mut String, ashore: &mut Vec<f64>) -> f64 {
    let mut t = 0.0;
    let mut phone = H0;
    let mut last_emit = -1.0;
    for (i, &style) in styles.iter().enumerate() {
        let mut bot = Bot {
            style,
            facing: v.heading,
            doing: Doing::Watch(2.0),
        };
        let mut turned = 0.0;
        loop {
            let step = bot.step(v);
            phone += step;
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
            t += DT;
            let (course, heading) = (v.course(), v.heading);
            for e in v.events.drain(..) {
                if let sunstone::voyage::Event::Sighted(err, behind) = e {
                    if std::env::var("PLANS_DEBUG").is_ok() {
                        eprintln!("{t:.1}: sighted {err:.2} behind {behind} course {course:.1} heading {heading:.1}");
                    }
                }
            }
            if t - last_emit >= 0.2 && !style.idle {
                let _ = write!(
                    events,
                    ", {{\"t\": {:.2}, \"heading\": {:.2}, \"for\": 0.2}}",
                    t + 0.2,
                    phone.rem_euclid(360.0)
                );
                last_emit = t;
            }
            if let Phase::Ashore(since) = v.phase {
                if ashore.len() == i {
                    ashore.push(t);
                }
                // the next player takes the phone with a touch once the chart is laid
                if since > 5.5 {
                    if i + 1 < styles.len() {
                        let _ = write!(events, ", {{\"t\": {:.2}, \"tap\": [200, 300]}}", t);
                        // the touch's effect: a new crossing
                        v.step(
                            DT,
                            &Hands {
                                facing: Some(bot.facing),
                                turning: 0.0,
                                played: false,
                                next: true,
                            },
                        );
                        t += DT;
                    }
                    break;
                }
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
        slop: 0.4,
        speed: 70.0,
        idle: false,
    };
    let careless = Style {
        every: 16.0,
        slop: -4.0,
        speed: 90.0,
        idle: false,
    };
    let alone = Style {
        every: 0.0,
        slop: 0.0,
        speed: 0.0,
        idle: true,
    };

    let mut v = Voyage::new(sunstone::SEED);
    let mut ev = String::new();
    let mut ashore = Vec::new();
    let end = play(&mut v, &[careful], &mut ev, &mut ashore);
    let a = ashore[0];
    let start = format!(
        "{{\"_\": \"Played by the compass: a navigator turns the phone past the sun's line and back until the stone's two dots match, holds still for the sighting, then looks back to the course post; again every few seconds of the day. The ship comes ashore and the chart is laid: the track, its sightings and the mark by the star at 61 N. Written by examples/plans.rs.\", \"size\": [1179, 2556], \"ppp\": 3, \"seconds\": {:.1}, \"fps\": 18, \"events\": [{{\"t\": 0.1, \"heading\": {H0}}}{ev}], \"film\": {{\"from\": 0, \"to\": {:.1}, \"every\": 0.0556}}, \"shots\": [{{\"t\": 1.0, \"name\": \"dawn\"}}, {{\"t\": 6.0, \"name\": \"sighting\"}}, {{\"t\": 18.0, \"name\": \"noon\"}}, {{\"t\": {:.1}, \"name\": \"ashore\"}}, {{\"t\": {:.1}, \"name\": \"chart\"}}], \"audio\": true}}\n",
        end + 0.5,
        end + 0.5,
        a + 0.5,
        a + 5.0
    );
    std::fs::write(format!("{dir}/start.json"), start).expect("write start.json");

    let mut v = Voyage::new(sunstone::SEED);
    let mut ev = String::new();
    let mut ashore = Vec::new();
    let end = play(&mut v, &[careful, careless, alone], &mut ev, &mut ashore);
    let mut shots = String::new();
    for (i, t) in ashore.iter().enumerate() {
        let _ = write!(
            shots,
            "{}{{\"t\": {:.1}, \"name\": \"chart-{}\"}}",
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
        "{{\"_\": \"Pass the phone: a careful navigator (a sighting every few seconds, held close), then a careless one (seldom, a few degrees out), then no one at all; each crossing's chart keeps the earlier marks, and the ship no one navigated lands far off. Written by examples/plans.rs.\", \"size\": [1179, 2556], \"ppp\": 3, \"seconds\": {:.1}, \"fps\": 12, \"events\": [{{\"t\": 0.1, \"heading\": {H0}}}{ev}], \"shots\": [{{\"t\": 20.0, \"name\": \"careful\"}}, {shots}]}}\n",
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
    };
    let mut ev = String::new();
    let mut t = 0.0;
    let mut x = W * 0.5;
    let mut id = 1;
    let mut down = false;
    let mut last = -1.0;
    let mut turned = 0.0;
    while t < 16.0 {
        let step = bot.step(&v);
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
        "{{\"_\": \"The touch way: a finger drags the scene (drag left and the eye turns right) past the sun's line and back until the stone's two dots match, and holds; then back to the course post. Written by examples/plans.rs.\", \"size\": [1179, 2556], \"ppp\": 3, \"seconds\": 16, \"fps\": 18, \"events\": [{ev}], \"shots\": [{{\"t\": 1.5, \"name\": \"before\"}}, {{\"t\": 3.6, \"name\": \"sighted\"}}, {{\"t\": 9.0, \"name\": \"again\"}}, {{\"t\": 15.5, \"name\": \"after\"}}], \"audio\": true}}\n"
    );
    std::fs::write(format!("{dir}/drag.json"), plan).expect("write drag.json");
}
