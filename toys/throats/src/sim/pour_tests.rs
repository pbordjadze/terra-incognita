//! A finger's pour drops the waiting flips of the rocks it lays, as it always did, at the cost of one pass over
//! them rather than one a rock.
use super::*;

/// The pour as it was: a pass over the waiting flips for each rock laid.
fn pour_a_pass_a_rock(hill: &mut Hill, cx: f32, cy: f32, r: f32, k: u8, dir: [f32; 2]) -> usize {
    let mut laid = 0;
    let ri = r.ceil() as i32 + 1;
    for dy in -ri..=ri {
        for dx in -ri..=ri {
            let x = (cx.floor() as i32 + dx).rem_euclid(hill.w as i32) as usize;
            let y = (cy.floor() as i32 + dy).rem_euclid(hill.h as i32) as usize;
            let fx = cx.floor() + dx as f32 + 0.5 - cx;
            let fy = cy.floor() + dy as f32 + 0.5 - cy;
            if fx * fx + fy * fy > r * r {
                continue;
            }
            let i = y * hill.w + x;
            if hill.kind[i] == BOULDER || hill.kind[i] == k {
                continue;
            }
            hill.pending.retain(|f| f.i as usize != i);
            hill.kind[i] = k;
            let jx = (hill.rng.unit() - 0.5) * 1.2;
            let jy = (hill.rng.unit() - 0.5) * 1.2;
            let from = [
                (-fx * 0.6 - dir[0] * 1.2 + jx).round() as i8,
                (-fy * 0.6 - dir[1] * 1.2 + jy).round() as i8,
            ];
            hill.show(Flip {
                i: i as u32,
                to: k,
                from,
                at: 0.0,
            });
            laid += 1;
        }
    }
    laid
}

/// A hill a step into its turn, its flips waiting to be shown.
fn stepped(seed: u64) -> Hill {
    let mut hill = Hill::seeded(512, 512, seed);
    hill.warm(60);
    hill.step();
    assert!(!hill.pending.is_empty());
    hill
}

fn same(a: &Hill, b: &Hill) -> bool {
    let flips = |h: &Hill| -> Vec<(u32, u8, [i8; 2], u32)> {
        h.pending
            .iter()
            .map(|f| (f.i, f.to, f.from, f.at.to_bits()))
            .collect()
    };
    a.kind == b.kind
        && a.shown == b.shown
        && a.was == b.was
        && a.look == b.look
        && a.heading == b.heading
        && a.from == b.from
        && a.since == b.since
        && a.rng.0 == b.rng.0
        && flips(a) == flips(b)
}

#[test]
fn a_pour_leaves_no_flip_waiting_where_it_laid_and_does_as_it_did() {
    for seed in [1, 7, 0x7A11_5EED] {
        let mut new = stepped(seed);
        let mut old = new.clone();
        for (n, (cx, cy, r, k)) in [
            (200.3, 140.7, 22.0, ORANGE),
            (205.0, 150.0, 9.5, BLUE),
            (3.2, 509.9, 22.0, YELLOW),
        ]
        .into_iter()
        .enumerate()
        {
            let dir = [0.6, -0.8];
            let before = new.kind.clone();
            let waiting = new.pending.len();
            let laid = new.pour(cx, cy, r, k, dir);
            assert!(laid > 0);
            assert_eq!(laid, pour_a_pass_a_rock(&mut old, cx, cy, r, k, dir));
            assert!(same(&new, &old), "seed {seed}, pour {n}");
            // flips waited at the rocks laid, and none waits there now to undo one
            let at_laid = |f: &Flip| before[f.i as usize] != new.kind[f.i as usize];
            assert!(new.pending.len() < waiting, "seed {seed}, pour {n}");
            assert!(!new.pending.iter().any(at_laid), "seed {seed}, pour {n}");
        }
    }
}

/// A finger's pour zoomed out (22 rocks in radius, ~900 laid) with a step's flips waiting (~23,000): a pass a
/// rock took 3.5 to 5 ms of a 60 Hz frame's 16 on a fast machine; one pass takes about 0.3. The fastest of a
/// few, so a busy machine's pauses don't count.
#[test]
#[cfg_attr(debug_assertions, ignore = "timed in a release build only")]
fn a_pour_zoomed_out_takes_a_small_part_of_a_frame() {
    let hill = stepped(3);
    let fastest = (0..6)
        .map(|n| {
            let mut h = hill.clone();
            let t = std::time::Instant::now();
            h.pour(
                200.0 + n as f32 * 40.0,
                200.0,
                22.0,
                [ORANGE, BLUE, YELLOW][n % 3],
                [0.0, 0.0],
            );
            t.elapsed()
        })
        .min()
        .unwrap_or_default();
    assert!(fastest.as_secs_f64() < 0.002, "{fastest:?}");
}
