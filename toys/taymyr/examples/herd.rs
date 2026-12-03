//! The herd run headless, printing each group's members by state and where they are, every few
//! seconds: to tune the crossing without pictures.
//!
//!     cd toys && cargo run --release -p taymyr --example herd -- [seconds]
use taymyr::herd::{Herd, State};
use taymyr::view::View;

fn main() {
    let secs: f32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(30.0);
    let v = View::new(1179.0, 2556.0, 3.0);
    let mut h = Herd::new(v, 0x7A1_4D33);
    h.opening(6.0);
    if std::env::args().nth(2).as_deref() == Some("lead") {
        // a finger leads group 0's front upstream for 3 s, then each of the group is printed
        for _ in 0..60 {
            h.lead_to(0, Some((-9.0, 45.0)));
            h.step(0.15);
        }
        h.lead_to(0, None);
        for (i, d) in h
            .deer
            .iter()
            .enumerate()
            .filter(|(_, d)| d.state != State::Gone && d.group == 0)
        {
            println!(
                "{i:3} lead {:?} leader {} {:?} x {:.1} z {:.1}",
                d.lead, d.leader, d.state, d.x, d.z
            );
        }
        return;
    }
    if std::env::args().nth(2).as_deref() == Some("far") {
        // a group brought over the ridge at x = -25 m, then its leader and last printed each second
        let g = h.spawn(-25.0, 30, 0.0).expect("room for a group");
        for s in 0..12 {
            let l = h.deer[h.groups[g].leader as usize];
            let n = h
                .deer
                .iter()
                .filter(|d| d.state != State::Gone && d.group as usize == g)
                .count();
            println!(
                "{s:2}s leader {:?} ({:.1},{:.1}) v ({:.2},{:.2}) n {n}",
                l.state, l.x, l.z, l.vx, l.vz
            );
            for _ in 0..25 {
                h.step(0.12);
            }
        }
        return;
    }
    let mut t = 0.0;
    while t < secs {
        for g in 0..h.groups.len() {
            if !h.groups[g].live {
                continue;
            }
            let mut c = [0; 4];
            let (mut zmin, mut zmax, mut xmin, mut xmax) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
            for d in h
                .deer
                .iter()
                .filter(|d| d.state != State::Gone && d.group as usize == g)
            {
                c[d.state as usize] += 1;
                zmin = zmin.min(d.z);
                zmax = zmax.max(d.z);
                xmin = xmin.min(d.x);
                xmax = xmax.max(d.x);
            }
            let l = h.deer[h.groups[g].leader as usize];
            println!(
                "t {t:5.1} g{g} bank {} swim {} ashore {} | z {zmin:.0}..{zmax:.0} x {xmin:.0}..{xmax:.0} | leader {:?} ({:.0},{:.0}) wait {:.1}",
                c[1], c[2], c[3], l.state, l.x, l.z, h.groups[g].wait
            );
        }
        for _ in 0..25 {
            h.step(0.12);
        }
        t += 3.0 / herd_speed();
    }
}

fn herd_speed() -> f32 {
    taymyr::herd::SPEED
}
