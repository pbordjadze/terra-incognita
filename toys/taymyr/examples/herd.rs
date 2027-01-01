//! The herd run headless, printing each group's members by state and where they are, every few
//! seconds: to tune the crossing without pictures.
//!
//!     cd toys && cargo run --release -p taymyr --example herd -- [seconds]
//!
//! `-- <seconds> crowd` instead measures the heaping on the near bank and on the far slope: of every two
//! standing figures there whose boxes on the glass overlap, how much (the share of the smaller's box),
//! summed over the run, and the worst.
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
    if std::env::args().nth(2).as_deref() == Some("crowd") {
        crowd(&mut h, &v, secs);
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

/// The heaping, near bank (standing within the shallows or ashore) and far slope, summed each simulated
/// half second over `secs`.
fn crowd(h: &mut Herd, v: &View, secs: f32) {
    use taymyr::view::{elevation, FAR_EDGE, NEAR_EDGE};
    let mut sum = [0.0f32; 2];
    let mut worst = [0.0f32; 2];
    let mut t = 0.0;
    while t < secs {
        for _ in 0..4 {
            h.step(0.125);
        }
        t += 0.5;
        #[allow(clippy::type_complexity)] // a measuring tool's scratch list
        let boxes: Vec<(usize, [f32; 4], (State, f32, f32, f32))> = h
            .deer
            .iter()
            .filter(|d| d.state != State::Gone)
            .filter_map(|d| {
                let side = if d.z < NEAR_EDGE + taymyr::herd::SHALLOWS && d.state != State::Bank {
                    0
                } else if d.state == State::Bank
                    && d.z > FAR_EDGE
                    && d.z < taymyr::view::RIDGE + 1.0
                {
                    1
                } else {
                    return None;
                };
                let p = v.px(d.x, d.z, elevation(d.z));
                let s = v.figure(d.z) * 1.15;
                Some((
                    side,
                    [p[0] - 1.0 * s, p[1] - 2.0 * s, p[0] + 1.0 * s, p[1]],
                    (d.state, d.z, d.x, d.shake),
                ))
            })
            .collect();
        if std::env::var("CROWD_EACH").is_ok() {
            let n = boxes.iter().filter(|b| b.0 == 1).count();
            let waiting = h.groups.iter().filter(|g| g.live && g.wait > 0.0).count();
            eprint!("t {t:.1} slope {n} waiting {waiting} ");
        }
        let before = sum[1];
        for (i, (si, a, da)) in boxes.iter().enumerate() {
            for (sj, b, db) in &boxes[i + 1..] {
                if si != sj {
                    continue;
                }
                let w = (a[2].min(b[2]) - a[0].max(b[0])).max(0.0);
                let hh = (a[3].min(b[3]) - a[1].max(b[1])).max(0.0);
                let area = (a[2] - a[0]) * (a[3] - a[1]);
                let share = w * hh / area.max(1.0);
                if share > 0.35 && *si == 0 && std::env::var("CROWD_NEAR").is_ok() {
                    eprintln!("t {t:.1} {:?} {:?} share {share:.2}", da, db);
                }
                if share > 0.35 {
                    sum[*si] += share;
                    worst[*si] = worst[*si].max(share);
                }
            }
        }
        if std::env::var("CROWD_EACH").is_ok() {
            eprintln!("heaped {:.1}", sum[1] - before);
        }
    }
    println!(
        "near bank: heaped {:.1} (worst {:.2}); far slope: heaped {:.1} (worst {:.2})",
        sum[0], worst[0], sum[1], worst[1]
    );
}
