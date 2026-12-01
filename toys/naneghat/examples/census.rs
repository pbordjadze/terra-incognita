//! Where the water goes: runs the air and water alone (no GPU) and prints, each second, how many parcels
//! are above and below the lip, their sizes, and what went up, fell away and landed.
//!     cd toys && cargo run --release -p naneghat --example census -- [gust=1.0] [updraft=1] [breakup=1] [seconds=20]
use naneghat::water::Water;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g: f32 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let up = a.get(2).map(|s| s != "0").unwrap_or(true);
    let br = a.get(3).map(|s| s != "0").unwrap_or(true);
    let secs: f32 = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(20.0);
    let mut w = Water::new(3);
    w.breakup = br;
    let dt = 1.0 / 60.0;
    let mut t = 0.0f32;
    let mut next = 1.0;
    while t < secs {
        w.step(dt, g, t, up);
        t += dt;
        if t >= next {
            next += 1.0;
            let hi = w.drops.iter().filter(|q| q.p[1] > 0.5).count();
            let lo = w.drops.len() - hi;
            let mut ds: Vec<f32> = w.drops.iter().map(|q| q.d * 1000.0).collect();
            ds.sort_by(|a, b| a.total_cmp(b));
            let med = ds.get(ds.len() / 2).copied().unwrap_or(0.0);
            let maxy = w.drops.iter().map(|q| q.p[1]).fold(-99.0f32, f32::max);
            let miny = w.drops.iter().map(|q| q.p[1]).fold(99.0f32, f32::min);
            let up: Vec<&naneghat::water::Drop> = w.drops.iter().filter(|q| q.p[1] > 0.5).collect();
            let mx = up.iter().map(|q| q.p[0]).sum::<f32>() / up.len().max(1) as f32;
            let my = up.iter().map(|q| q.p[1]).sum::<f32>() / up.len().max(1) as f32;
            print!("aloft mean ({mx:5.1},{my:5.1}) ");
            println!("t={t:4.1} n={:4} above={hi:4} below={lo:4} d_med={med:5.2}mm y=[{miny:6.1},{maxy:6.1}] up={:8.0} down={:8.0} landed={} splits={} rain={}",
                w.drops.len(), w.up, w.down, w.landed, w.splits, w.rain.len());
        }
    }
}
