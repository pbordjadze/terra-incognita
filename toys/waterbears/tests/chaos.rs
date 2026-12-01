//! The simulation under abuse: odd screen shapes (a sliver, a dot, a wide strip), many fingers drying
//! and watering at once, off the edges and far outside, and nudges everywhere, a thousand steps; nothing
//! may panic or turn to NaN. `cargo test --release -p waterbears --test chaos`.

use waterbears::{life::Life, moss::Moss, water::Water};

fn finite(p: [f32; 2]) -> bool {
    p[0].is_finite() && p[1].is_finite()
}

#[test]
fn abuse() {
    for size in [
        [0.0, 0.0],
        [1.0, 1.0],
        [1200.0, 40.0],
        [6000.0, 900.0],
        [1200.0, 2600.0],
    ] {
        let mut moss = Moss::new(size[0], size[1], 9);
        let mut water = Water::new(size[0], size[1]);
        let mut life = Life::new(size, &mut moss, &water, 5);
        let mut ev = Vec::new();
        let mut k = 1u32;
        for i in 0..1000 {
            k ^= k << 13;
            k ^= k >> 17;
            k ^= k << 5;
            let r = |s: u32| ((k.rotate_left(s) >> 8) as f32 / 16_777_216.0) * 1.6 - 0.3;
            let p = [r(0) * size[0], r(7) * size[1]];
            let suns: Vec<[f32; 2]> = (0..10)
                .map(|j| [r(j * 3) * size[0], r(j * 5 + 1) * size[1]])
                .collect();
            if i % 3 == 0 {
                water.drop(p, 120.0);
                water.drop([-5000.0, 1e7], 300.0);
            }
            life.nudge(p, 60.0, &water, &mut moss, &mut ev, size);
            let dt = if i % 97 == 0 { 0.25 } else { 1.0 / 30.0 };
            water.step(dt, if i % 200 < 120 { &suns } else { &[] });
            moss.step(&water, dt);
            life.step(dt, &water, &mut moss, &mut ev, size);
            if i % 250 == 0 {
                life.tuns = !life.tuns;
                water.holds = !water.holds;
                life.eat = !life.eat;
            }
            ev.clear();
        }
        assert!(water.mean().is_finite());
        for b in &life.bears {
            assert!(finite(b.p) && b.head.is_finite(), "a bear at {:?}", b.p);
        }
        for r in &life.rotifers {
            assert!(finite(r.foot));
        }
        for w in &life.worms {
            assert!(w.pts.iter().all(|p| finite(*p)));
        }
    }
}
