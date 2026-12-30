//! How long one painting takes to lay on the CPU (every instrument, the wheel, the night), and how many
//! corners it holds, at an iPhone's 393 x 852 points, 3 px a point.
//!
//! `cd toys && cargo run --release -p gamelan --example paint_cost`

use gamelan::instruments;
use gamelan::pane::Brush;
use gamelan::scene::{self, Piece, Wheel};

fn main() {
    let (w, h, k) = (393.0f32, 852.0f32, 3.0f64);
    let mut b = Brush::new();
    let lit = Piece {
        lit: 0.8,
        since: 0.1,
        dead: false,
    };
    let keys = [lit; 7];
    let bloom = [0.5f32; 16];
    let n = 200;
    let t = std::time::Instant::now(); // wasm-ok: a native measuring tool
    for _ in 0..n {
        b.clear();
        b.frame([0.0, 0.0], [k, 0.0], [0.0, k]);
        scene::wheel(
            &mut b,
            &Wheel {
                c: [w * 0.5, h * 0.5],
                r: 82.0,
                at: 0.3,
                bloom: &bloom,
                held: 2,
                density: 2,
                lotus_open: 0.5,
                toy: [true, false, true, false],
                misses: &[(0.4, 0.2, 0); 4],
            },
        );
        b.frame([0.0, h as f64 * k], [k, 0.0], [0.0, -k]);
        let look = |i: usize| scene::Look {
            col: scene::SEAT[i],
            coat: scene::COAT[i],
            toy: true,
            nod: 0.5,
            glance: 0.3,
        };
        instruments::saron(&mut b, [w, 213.0], &keys, (3, 0.5), &look(0));
        instruments::gongs(&mut b, [w, 213.0], &lit, &[lit; 2], true, &look(2));
        instruments::kenongs(&mut b, [426.0, 196.0], &[lit; 5], &lit, true, &look(3));
        instruments::kendhang(&mut b, [426.0, 196.0], &[lit; 2], &look(1));
        b.frame([0.0, 0.0], [k, 0.0], [0.0, k]);
        scene::night(&mut b, [w, h], [w * 0.5, h * 0.5], 7.0);
    }
    let ms = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
    println!(
        "a painting: {ms:.3} ms on the CPU, {} corners",
        b.verts.len()
    );
}
