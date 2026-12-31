//! Where the ringers and the dead rocks are on a phone's screen, for writing plans with fingers drawn
//! (a plan's named places aren't drawn as fingers): casts the field at the screen's cast size and prints,
//! for a grid of points, which rock is there and whether it rings.
//! `cd toys && cargo run --release -p ringingrocks --example points -- [width height ppp]`
use ringingrocks::{field::Field, photo::Photo};

fn main() {
    let a: Vec<f64> = std::env::args()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    let (w, h, ppp) = if a.len() == 3 {
        (a[0], a[1], a[2])
    } else {
        (1179.0, 2556.0, 3.0)
    };
    let field = Field::new();
    let cs = ringingrocks::cast_size([w as u32, h as u32]);
    let mut p = Photo::new(&field, cs);
    while !p.done() {
        p.slice(&field);
    }
    let (pw, ph) = (w / ppp, h / ppp);
    let mut y = 0.3 * ph;
    while y < 0.95 * ph {
        let mut row = String::new();
        let mut x = 0.06 * pw;
        while x < 0.95 * pw {
            let cx = (x / pw * cs[0] as f64) as usize;
            let cy = (y / ph * cs[1] as f64) as usize;
            let i = (cy * cs[0] as usize + cx) * 4;
            let id = p.px[i + 1] as usize + 256 * p.px[i + 2] as usize;
            let c = if id == 0 {
                '.'
            } else if field.rocks[id - 1].ringer {
                'R'
            } else {
                'd'
            };
            row.push(c);
            x += 0.04 * pw;
        }
        println!("y {:5.0}  {row}", y);
        y += 0.025 * ph;
    }
    println!(
        "columns from x = {:.0} every {:.1} points",
        0.06 * pw,
        0.04 * pw
    );
}
