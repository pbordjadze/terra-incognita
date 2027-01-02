//! A match near its end, as a save: a touch starts it, the toy plays both seats until one of them needs
//! one more round, and the near seat is given back to a person. Its line is the `restore` of the
//! `ending` plan (`tools/toys/beigoma/plans.py`).
//! `cd toys && cargo run --release -p beigoma --example ending -- [players]`; given a plan instead
//! (`-- plan.json`), plays its restore and its fingers as the check would and says who won.
use beigoma::table::{Cue, Table};
use toy_kit::{Phase, PointerEvent};

fn replay(path: &str) {
    let plan: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("the plan")).expect("json");
    let size = [
        plan["size"][0].as_f64().unwrap_or(1179.0),
        plan["size"][1].as_f64().unwrap_or(2556.0),
    ];
    let ppp = plan["ppp"].as_f64().unwrap_or(3.0);
    let fps = plan["fps"].as_f64().unwrap_or(30.0);
    let mut t = Table::new([size[0] / ppp, size[1] / ppp], beigoma::SEED);
    for _ in 0..70 {
        t.update(1.0 / 60.0);
    }
    beigoma::save::restore(&mut t, plan["restore"].as_str().unwrap_or(""));
    eprintln!("restored: scores {:?}", t.scores());
    let events = plan["events"].as_array().cloned().unwrap_or_default();
    let mut k = 0;
    let mut now = 0.0;
    let end = plan["seconds"].as_f64().unwrap_or(10.0);
    while now < end {
        now += 1.0 / fps;
        while k < events.len() && events[k]["t"].as_f64().unwrap_or(0.0) <= now {
            let e = &events[k];
            for (name, phase) in [
                ("down", Phase::Down),
                ("move", Phase::Move),
                ("up", Phase::Up),
            ] {
                if let Some(p) = e.get(name) {
                    t.pointer(PointerEvent {
                        id: e["id"].as_u64().unwrap_or(0),
                        phase,
                        x: p[0].as_f64().unwrap_or(0.0),
                        y: p[1].as_f64().unwrap_or(0.0),
                        t: e["t"].as_f64().unwrap_or(0.0),
                    });
                }
            }
            k += 1;
        }
        t.update(1.0 / fps);
        for c in std::mem::take(&mut t.cues) {
            if let Cue::Point(_) | Cue::Won(_) = c {
                eprintln!("{now:.2} {c:?} scores {:?}", t.scores());
            }
        }
    }
}

fn main() {
    let first = std::env::args().nth(1).unwrap_or_default();
    if first.ends_with(".json") {
        replay(&first);
        return;
    }
    let players: usize = first.parse().unwrap_or(2);
    let size = if players > 2 {
        [1024.0, 1366.0]
    } else {
        [393.0, 852.0]
    };
    let mut t = Table::new(size, beigoma::SEED);
    let at = [size[0] * 0.5, size[1] - 60.0];
    for phase in [Phase::Down, Phase::Up] {
        t.pointer(PointerEvent {
            id: 1,
            phase,
            x: at[0],
            y: at[1],
            t: 0.0,
        });
    }
    t.hands[0].human = false;
    while t.clock < 600.0 {
        t.update(1.0 / 60.0);
        let pointed = t.cues.iter().any(|c| matches!(c, Cue::Point(_)));
        t.cues.clear();
        if pointed && t.scores().iter().max() == Some(&2) {
            t.hands[0].human = true;
            println!("{}", beigoma::save::save(&t).unwrap_or_default());
            eprintln!("scores {:?} at {:.1}", t.scores(), t.clock);
            return;
        }
    }
    eprintln!("no match came near its end");
}
