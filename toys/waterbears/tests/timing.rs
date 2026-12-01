//! What the simulation costs a frame on the CPU, part by part, over a run with a finger drying the middle:
//! `cargo test --release -p waterbears --test timing -- --ignored --nocapture` (prints the worst frame of
//! each part, in milliseconds, and the 99th percentile, steadier on a busy machine than the worst, which a
//! preempted thread inflates). The drawing's cost shows in the check's frame times instead.

use waterbears::{life::Life, moss::Moss, water::Water};

#[test]
#[ignore]
fn timing() {
    let size = [1200.0, 1200.0 * 2556.0 / 1179.0];
    let mut moss = Moss::new(size[0], size[1], 0x7A4D_1C0B);
    let mut water = Water::new(size[0], size[1]);
    let mut life = Life::new(size, &mut moss, &water, 3);
    let mut ev = Vec::new();
    let mut worst = [0f64; 3];
    let mut total = [0f64; 3];
    let mut all: [Vec<f64>; 3] = Default::default();
    for i in 0..1200 {
        let suns = if (100..300).contains(&i) {
            vec![[300.0 + (i as f32 * 0.05).sin() * 300.0, 1300.0]]
        } else {
            vec![]
        };
        let t0 = std::time::Instant::now();
        water.step(1.0 / 60.0, &suns);
        let t1 = std::time::Instant::now();
        moss.step(&water, 1.0 / 60.0);
        let t2 = std::time::Instant::now();
        life.step(1.0 / 60.0, &water, &mut moss, &mut ev, size);
        let t3 = std::time::Instant::now();
        let d = [
            (t1 - t0).as_secs_f64(),
            (t2 - t1).as_secs_f64(),
            (t3 - t2).as_secs_f64(),
        ];
        for k in 0..3 {
            worst[k] = worst[k].max(d[k] * 1000.0);
            total[k] += d[k] * 1000.0 / 1200.0;
            all[k].push(d[k] * 1000.0);
        }
        ev.clear();
    }
    let p99 = all.map(|mut v| {
        v.sort_by(f64::total_cmp);
        v[v.len() * 99 / 100]
    });
    println!(
        "p99 ms: water {:.2} moss {:.2} life {:.2}",
        p99[0], p99[1], p99[2]
    );
    println!(
        "worst ms: water {:.2} moss {:.2} life {:.2}; mean ms: water {:.3} moss {:.3} life {:.3}",
        worst[0], worst[1], worst[2], total[0], total[1], total[2]
    );
}
