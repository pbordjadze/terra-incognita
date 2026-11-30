//! Times the simulation without the GPU: the colony, the flies and the leaves stepped for a while
//! (with leaves dropped and the trail wiped now and then), printing the slowest steps and what the
//! colony looks like; with `PIECES=1`, the cost of cutting the sapling's leaves and of a spot and a
//! bite. `cd toys && cargo run --release -p leafcutters --example steps -- [seconds]`
use leafcutters::colony::{Colony, Job};
use leafcutters::cut::Atlas;
use leafcutters::flies::Flies;
use leafcutters::leaf::Leaves;
use leafcutters::world::World;
use std::time::Instant;

fn main() {
    if std::env::var("PIECES").is_ok() {
        pieces();
        return;
    }
    let secs: f32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(120.0);
    let world = World::new(393.0, 852.0);
    let mut atlas = Atlas::new();
    let mut leaves = Leaves::new(&mut atlas, 1);
    leaves.plant(&mut atlas, world.stem);
    let mut colony = Colony::new(&world, 1);
    colony.seed(&world, &mut leaves, &mut atlas);
    let mut flies = Flies::new(&world, 1);
    let dt = 1.0 / 60.0;
    let mut worst: Vec<(f64, f32)> = Vec::new();
    let mut t = 0.0;
    let mut k = 0;
    while t < secs {
        if k % 1200 == 600 {
            let s = world.landing([180.0, 300.0]);
            let st = world.at(s);
            leaves.drop_leaf(
                &mut atlas,
                [st.p[0], 300.0],
                s,
                st.p,
                if st.t[0] < 0.0 {
                    [-st.t[0], -st.t[1]]
                } else {
                    st.t
                },
            );
        }
        if k % 1800 == 900 {
            colony.wipe(world.mouth_s() + 120.0, 16.0);
        }
        let t0 = Instant::now();
        colony.step(&world, &mut leaves, &mut atlas, dt);
        flies.step(&mut colony, &world, dt);
        leaves.tick(&mut atlas, dt);
        colony.events.clear();
        flies.buzz.clear();
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        worst.push((ms, t));
        t += dt;
        k += 1;
        if k % 600 == 0 {
            let laden = colony.ants.iter().filter(|a| a.load.is_some()).count();
            let cut = colony
                .ants
                .iter()
                .filter(|a| matches!(a.job, Job::Cut { .. }))
                .count();
            let lost = colony
                .ants
                .iter()
                .filter(|a| matches!(a.job, Job::Mill { .. }))
                .count();
            let still = colony
                .ants
                .iter()
                .filter(|a| a.v.abs() < 1.0 && matches!(a.job, Job::Walk))
                .count();
            if std::env::var("STUCK").is_ok() {
                for a in colony
                    .ants
                    .iter()
                    .filter(|a| a.v.abs() < 1.0 && matches!(a.job, Job::Walk))
                {
                    println!("   stopped id {} s {:.0} dir {} room {:.1} pause {:.2} flail {:.2} load {:?}", a.id, a.s, a.dir, a.room, a.pause, a.flail, a.load);
                }
            }
            println!("t {t:5.0}  ants {:3}  laden {laden:3}  cutting {cut:2}  lost {lost:2}  stopped {still:3}  frags free {:3}  garden {}", colony.ants.len(), leaves.free_count(), colony.garden.len());
        }
    }
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (ms, t) in worst.iter().take(5) {
        println!("slow step {ms:.2} ms at {t:.2} s");
    }
}

/// The cost of cutting the sapling's leaves, and of a spot and a bite.
fn pieces() {
    let world = World::new(393.0, 852.0);
    let mut atlas = Atlas::new();
    let mut leaves = Leaves::new(&mut atlas, 1);
    let t0 = Instant::now();
    leaves.plant(&mut atlas, world.stem);
    println!(
        "plant 7 leaves {:.2} ms",
        t0.elapsed().as_secs_f64() * 1000.0
    );
    let top = world.at(world.len()).p;
    for i in 0..6 {
        let t0 = Instant::now();
        let sp = leaves.spot(&atlas, i, top);
        let t1 = Instant::now();
        if let Some(sp) = sp {
            let g = [sp.at[0] + sp.along[0] * 14.0, sp.at[1] + sp.along[1] * 14.0];
            leaves.bite(&mut atlas, i, sp.at, g);
        }
        println!(
            "spot {:.2} ms, bite {:.2} ms",
            (t1 - t0).as_secs_f64() * 1000.0,
            t1.elapsed().as_secs_f64() * 1000.0
        );
    }
}
