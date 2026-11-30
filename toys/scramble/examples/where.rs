//! Where everyone is, seen from straight above: the crowd run from the toy's opening for some seconds with
//! every switch on, written as an SVG map of the kerbs, the crosswalks, the sidewalks people come by and
//! each walker as a dot coloured by what it is doing (green coming, orange waiting, red crossing, blue
//! leaving). For checking that people keep to the pavement and wait behind the kerbs.
//!
//!     cd toys && cargo run --release -p scramble --example where -- <seconds> <out.svg>

use scramble::crowd::{Crowd, Stage};
use scramble::signal::{Signal, CARS_S, CLEAR_S};
use scramble::site::Site;
use std::fmt::Write;

/// The map's half width (m) and its scale (pixels a metre).
const HALF: f32 = 70.0;
const PX: f32 = 8.0;

fn main() {
    let mut args = std::env::args().skip(1);
    let until: f32 = args.next().and_then(|a| a.parse().ok()).expect("seconds");
    let out = args.next().expect("out.svg");
    let site = Site::load(&std::fs::read("scramble/data/shibuya.json").expect("the site"))
        .expect("parsed");
    let mut crowd = Crowd::new(7);
    for i in 0..420 {
        crowd.arrive(&site, i % 4, true);
    }
    let mut signal = Signal::new(2.0 - CARS_S - CLEAR_S);
    let dt = 1.0 / 30.0;
    let mut t = 0.0f32;
    while t < until {
        t += dt;
        signal.step(t);
        crowd.step(&site, &signal, dt);
    }
    let at = |p: [f32; 2]| ((p[0] + HALF) * PX, (HALF - p[1]) * PX);
    let size = 2.0 * HALF * PX;
    let mut svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='{size}' height='{size}'><rect width='100%' height='100%' fill='white'/>"
    );
    let mut line = |pts: &[[f32; 2]], style: &str| {
        let d: Vec<String> = pts
            .iter()
            .map(|p| {
                let (x, y) = at(*p);
                format!("{x:.1},{y:.1}")
            })
            .collect();
        let _ = write!(
            svg,
            "<polyline points='{}' fill='none' {style}/>",
            d.join(" ")
        );
    };
    for k in &site.kerbs {
        line(k, "stroke='black'");
    }
    for c in &site.crosswalks {
        let dash = if c.marked {
            ""
        } else {
            " stroke-dasharray='6'"
        };
        line(
            &[c.a, c.b],
            &format!("stroke='purple' stroke-width='3'{dash}"),
        );
    }
    for c in &site.corners {
        for a in &c.arms {
            line(a, "stroke='green' stroke-width='10' stroke-opacity='0.2'");
        }
    }
    for w in &crowd.walkers {
        let colour = match w.stage {
            Stage::In => "green",
            Stage::Wait => "orange",
            Stage::Cross => "red",
            Stage::Out => "blue",
            Stage::Yours => "black",
        };
        let (x, y) = at(w.p);
        let _ = write!(
            svg,
            "<circle cx='{x:.1}' cy='{y:.1}' r='2.5' fill='{colour}'/>"
        );
    }
    svg.push_str("</svg>\n");
    std::fs::write(&out, svg).expect("written");
    println!("{out}: {} walkers at {until} s", crowd.walkers.len());
}
