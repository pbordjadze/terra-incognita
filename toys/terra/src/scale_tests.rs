//! Terra with many more toys than it holds: the Earth's frames, a touch on it, and what the frames ask of it
//! each frame (its anchors and buttons), with 150 and 300 lights, against the lights it has. Each toy's own
//! check holds the toy; nothing else holds what every new toy adds to the Earth itself (a light to place,
//! gather, paint and offer as a button, every frame). The added lights are the real ones again, each moved a
//! few degrees, so they crowd where the toys already are, as new toys do. Needs a GPU (Mesa's lavapipe will
//! do) and Terra's data (`python3 tools/toys/assets.py terra --link`); run with `--nocapture` to see the
//! figures:
//!
//!     cargo test --release -p terra --lib scale -- --nocapture
use super::*;
use std::time::Instant;
use toy_kit::{DirAssets, Host, Offscreen};

/// What 300 lights may add to the CPU's share of the Earth's frame over the lights Terra holds now, at most (ms,
/// the median frame: the update, the draw encoded, the anchors and buttons asked); a phone's frame is 16.7 ms.
const MORE_MS_AT_300: f64 = 1.5;
/// A touch's search for its light among 300, at most (ms; about 0.1 on a 4-core cloud machine, Dec 28, 2026).
const TOUCH_MS_AT_300: f64 = 2.0;

/// The lights Terra holds, then copies of them, each the `k`-th copy moved round its original by a few degrees,
/// until there are `n`.
fn crowd(n: usize) -> Life {
    let mut life = Life::new();
    let real = life.doors.len();
    let mut k = 0;
    while life.doors.len() < n {
        let d = &life.doors[k % real];
        let copy = k / real + 1;
        let a = k as f64 * 2.399_963; // the golden angle: copies never stack
        let r = 2.0 + 3.0 * copy as f64;
        let door = doors::Door {
            id: Box::leak(format!("{}-{copy}", d.id).into_boxed_str()),
            at: [
                d.at[0] + r * a.cos(),
                (d.at[1] + r * a.sin()).clamp(-80.0, 80.0),
            ],
            ..*d
        };
        life.doors.push(door);
        k += 1;
    }
    life.fit();
    life
}

struct Timed {
    frame: f64,
    worst: f64,
    touch: f64,
}

fn timed(lights: usize, zoom: f64) -> Timed {
    let gpu = toy_kit::check::gpu().expect("a GPU");
    let ctx = Ctx::new(
        gpu.clone(),
        Box::new(DirAssets(toy_kit::check::assets_dir("terra"))),
        390,
        844,
        1.0,
    );
    let mut host = Host::<Terra>::new(ctx).expect("Terra");
    while !host.toy.warm(&mut host.ctx) {}
    host.toy.life = crowd(lights);
    host.toy.introduced = true;
    host.toy.globe.camera.zoom = zoom;
    let target = Offscreen::new(&gpu, 390, 844);
    let mut frames = Vec::new();
    for i in 0..240 {
        let t = 1.0 + i as f64 / 60.0;
        let c = Instant::now();
        host.update(t);
        host.draw(&target.view);
        let _ = host.toy.anchors();
        let _ = host.toy.buttons(&host.ctx);
        frames.push(c.elapsed().as_secs_f64() * 1000.0);
        // (the GPU's own work waited for outside the timing: lavapipe's rasterising is the CPU's, a phone's isn't)
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
    }
    let c = Instant::now();
    let mut hits = 0;
    for y in (40..800).step_by(40) {
        for x in (20..380).step_by(40) {
            hits += host
                .toy
                .life
                .hit(&host.toy.globe, [x as f64, y as f64])
                .is_some() as usize;
        }
    }
    let touch = c.elapsed().as_secs_f64() * 1000.0 / (19.0 * 9.0);
    assert!(hits > 0, "no light under any touch");
    let worst = frames[20..].iter().copied().fold(0.0, f64::max);
    frames.sort_by(f64::total_cmp);
    Timed {
        frame: frames[frames.len() / 2],
        worst,
        touch,
    }
}

#[test]
fn the_earth_stays_quick_with_300_lights() {
    let held = Life::new().doors.len();
    let mut more = 0.0f64;
    let mut touch = 0.0f64;
    for zoom in [1.0, 3.0] {
        // each count three times, interleaved, and its quickest median kept: other tests share the machine (CI runs
        // them side by side), and a busy moment would land on one count only
        let mut best = [f64::INFINITY; 3];
        for _ in 0..3 {
            for (k, n) in [held, 150, 300].into_iter().enumerate() {
                let t = timed(n, zoom);
                println!(
                    "{n:4} lights, zoom {zoom}: the Earth's frame {:.2} ms (worst {:.2}), a touch found in {:.3} ms",
                    t.frame, t.worst, t.touch
                );
                best[k] = best[k].min(t.frame);
                if n == 300 {
                    touch = touch.max(t.touch);
                }
            }
        }
        more = more.max(best[2] - best[0]);
    }
    assert!(
        more < MORE_MS_AT_300,
        "300 lights add {more:.2} ms to the Earth's frame (at most {MORE_MS_AT_300})"
    );
    assert!(
        touch < TOUCH_MS_AT_300,
        "a touch takes {touch:.3} ms to find its light among 300 (at most {TOUCH_MS_AT_300})"
    );
}
