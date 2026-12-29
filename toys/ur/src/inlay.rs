//! The board, made as the boards in the royal cemetery were (British Museum 1928,1009.378, about 2600–2400
//! BC): a wooden box whose wood has gone, faced with twenty square plaques of shell, each incised with its
//! design and the lines filled with black (bitumen) and red paste, some with discs and petals of lapis
//! lazuli and red limestone set into them; strips of lapis between the plaques, and a bitumen frame set
//! with a row of little shell and lapis lozenges. The designs and where each lies are the British
//! Museum's board's (the five rosettes, the "eyes", the circled dots and the dotted squares), drawn here
//! from its photograph; the incisions are cut with the same tools as the seals (`carve.rs`).
//!
//! The picture is one texture: colour, and in alpha the height of the surface (0 where there is no board,
//! the bridge's empty corners).

use crate::carve::Stone;
use crate::game::is_square;
use std::f32::consts::TAU;

/// Pixels a square.
pub const CELL: usize = 96;
/// The frame round the squares (pixels).
pub const FRAME: usize = 16;
/// The texture's size.
pub const W: usize = 8 * CELL + 2 * FRAME;
pub const H: usize = 3 * CELL + 2 * FRAME;

/// A plaque's design.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Design {
    Rosette,
    Eyes,
    Circles,
    Dots,
}

/// The design of the square at a cell (column 0 to 7, row 0 to 2), after the British Museum's board.
pub fn design(col: u8, row: u8) -> Design {
    use Design::*;
    let side = [
        Rosette, Eyes, Circles, Eyes, Circles, Circles, Rosette, Dots,
    ];
    let mid = [Dots, Circles, Dots, Rosette, Circles, Dots, Eyes, Circles];
    if row == 1 {
        mid[col as usize % 8]
    } else {
        side[col as usize % 8]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stuff {
    Shell,
    Lapis,
    Red,
    Bitumen,
    None,
}

fn colour(s: Stuff, grain: f32, tint: f32) -> [f32; 3] {
    match s {
        // shell, aged to ivory, its growth lines faint
        Stuff::Shell => {
            let g = 0.96 + 0.04 * grain;
            [0.86 * g + tint * 0.03, 0.80 * g, 0.66 * g - tint * 0.02]
        }
        // lapis, with its gold flecks of pyrite and white of calcite
        Stuff::Lapis => {
            if grain > 0.985 {
                [0.78, 0.64, 0.30]
            } else if grain < 0.02 {
                [0.55, 0.60, 0.70]
            } else {
                let g = 0.85 + 0.3 * grain;
                [0.10 * g, 0.19 * g, 0.52 * g]
            }
        }
        Stuff::Red => {
            let g = 0.9 + 0.15 * grain;
            [0.60 * g, 0.23 * g, 0.14 * g]
        }
        Stuff::Bitumen => [0.055, 0.045, 0.04],
        Stuff::None => [0.0, 0.0, 0.0],
    }
}

/// A small hash to 0..1.
fn hash(x: u32, y: u32, k: u32) -> f32 {
    let mut h =
        x.wrapping_mul(0x8DA6_B343) ^ y.wrapping_mul(0xD816_3841) ^ k.wrapping_mul(0xCB1A_B31F);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xFFFF) as f32 / 65535.0
}

/// One plaque: its incisions (depth) and what is set into it.
struct Plaque {
    cut: Stone,
    set: Vec<Stuff>,
}

impl Plaque {
    fn new() -> Plaque {
        Plaque {
            cut: Stone::new(CELL, CELL, false),
            set: vec![Stuff::Shell; CELL * CELL],
        }
    }

    /// Sets a disc of `s` into the shell.
    fn disc(&mut self, c: [f32; 2], r: f32, s: Stuff) {
        for y in 0..CELL {
            for x in 0..CELL {
                if (x as f32 - c[0]).hypot(y as f32 - c[1]) < r {
                    self.set[y * CELL + x] = s;
                }
            }
        }
    }

    /// Sets an almond (two arcs meeting at `a` and `b`, `fat` its half-width at the middle).
    fn almond(&mut self, a: [f32; 2], b: [f32; 2], fat: f32, s: Stuff) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy).max(1e-3);
        for y in 0..CELL {
            for x in 0..CELL {
                let (px, py) = (x as f32 - a[0], y as f32 - a[1]);
                let t = (px * dx + py * dy) / (l * l);
                if !(0.0..=1.0).contains(&t) {
                    continue;
                }
                let off = (px * dy - py * dx).abs() / l;
                if off < fat * (t * (1.0 - t) * 4.0).sqrt() {
                    self.set[y * CELL + x] = s;
                }
            }
        }
    }

    /// An almond's outline cut with the graver.
    fn almond_line(&mut self, a: [f32; 2], b: [f32; 2], fat: f32) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy).max(1e-3);
        let n = [-dy / l, dx / l];
        for side in [-1.0f32, 1.0] {
            let m = [
                (a[0] + b[0]) * 0.5 + n[0] * fat * 2.0 * side,
                (a[1] + b[1]) * 0.5 + n[1] * fat * 2.0 * side,
            ];
            self.cut.curve(a, m, b, 4.6, 1.0, 12);
        }
    }

    fn ring(&mut self, c: [f32; 2], r: f32) {
        self.cut.ring(c, r, 4.2, 1.0);
    }
}

fn plaque(d: Design) -> Plaque {
    let mut p = Plaque::new();
    let m = CELL as f32 * 0.5;
    match d {
        Design::Rosette => {
            // eight petals, red and lapis by turns, outlined black, round a red heart
            for k in 0..8 {
                let a = k as f32 / 8.0 * TAU + TAU / 16.0;
                let tip = [m + 40.0 * a.cos(), m + 40.0 * a.sin()];
                let root = [m + 7.0 * a.cos(), m + 7.0 * a.sin()];
                let s = if k % 2 == 0 { Stuff::Red } else { Stuff::Lapis };
                p.almond(root, tip, 6.5, s);
                p.almond_line(root, tip, 6.5);
            }
            p.disc([m, m], 7.0, Stuff::Red);
            p.ring([m, m], 7.5);
            // the corners' triangles of the cell's own drawing
            for (cx, cy) in [(6.0, 6.0), (90.0, 6.0), (6.0, 90.0), (90.0, 90.0)] {
                p.cut.drill([cx, cy], 3.0, 0.9);
            }
        }
        Design::Eyes => {
            // four eyes: an almond outline, its pupil a lapis disc with a black point
            for (cx, cy) in [(28.0, 28.0), (68.0, 28.0), (28.0, 68.0), (68.0, 68.0)] {
                p.almond_line([cx - 17.0, cy], [cx + 17.0, cy], 6.0);
                p.disc([cx, cy], 7.0, Stuff::Lapis);
                p.cut.drill([cx, cy], 2.5, 1.0);
            }
            p.cut.graver([m, 6.0], [m, 90.0], 3.0, 0.9);
            p.cut.graver([6.0, m], [90.0, m], 3.0, 0.9);
        }
        Design::Circles => {
            // five circled dots, as the five on a die's face
            for (cx, cy) in [
                (24.0, 24.0),
                (72.0, 24.0),
                (m, m),
                (24.0, 72.0),
                (72.0, 72.0),
            ] {
                p.ring([cx, cy], 13.0);
                p.ring([cx, cy], 8.0);
                p.disc([cx, cy], 5.0, Stuff::Lapis);
                p.cut.drill([cx, cy], 2.0, 1.0);
            }
        }
        Design::Dots => {
            // a lattice of little squares, a drilled dot in each
            for k in 0..=4 {
                let v = 8.0 + k as f32 * 20.0;
                p.cut.graver([8.0, v], [88.0, v], 4.0, 1.0);
                p.cut.graver([v, 8.0], [v, 88.0], 4.0, 1.0);
            }
            for i in 0..4 {
                for j in 0..4 {
                    let c = [18.0 + i as f32 * 20.0, 18.0 + j as f32 * 20.0];
                    if (i + j) % 2 == 0 {
                        p.disc(c, 4.5, Stuff::Lapis);
                    }
                    p.cut.drill(c, 2.6, 1.0);
                }
            }
        }
    }
    p
}

/// The whole board as RGBA8: colour, and the surface's height in alpha (0: no board).
pub fn board() -> Vec<u8> {
    let plaques = [
        (Design::Rosette, plaque(Design::Rosette)),
        (Design::Eyes, plaque(Design::Eyes)),
        (Design::Circles, plaque(Design::Circles)),
        (Design::Dots, plaque(Design::Dots)),
    ];
    let mut out = vec![0u8; W * H * 4];
    for y in 0..H {
        for x in 0..W {
            let (stuff, height, grain, tint) = texel(&plaques, x, y);
            let c = colour(stuff, grain, tint);
            let i = (y * W + x) * 4;
            out[i] = (c[0].clamp(0.0, 1.0) * 255.0) as u8;
            out[i + 1] = (c[1].clamp(0.0, 1.0) * 255.0) as u8;
            out[i + 2] = (c[2].clamp(0.0, 1.0) * 255.0) as u8;
            out[i + 3] = if stuff == Stuff::None {
                0
            } else {
                (height.clamp(0.0, 1.0) * 254.0) as u8 + 1
            };
        }
    }
    out
}

/// What is at a texel of the board, its height, grain and the plaque's own tint.
fn texel(plaques: &[(Design, Plaque); 4], x: usize, y: usize) -> (Stuff, f32, f32, f32) {
    let (fx, fy) = (x as i64 - FRAME as i64, y as i64 - FRAME as i64);
    let col = fx.div_euclid(CELL as i64);
    let row = fy.div_euclid(CELL as i64);
    let near_square =
        |c: i64, r: i64| (0..8).contains(&c) && (0..3).contains(&r) && is_square(c as u8, r as u8);
    let grain = 0.6 * hash(x as u32 / 5, y as u32 / 5, 7) + 0.4 * hash(x as u32, y as u32, 9);
    if !near_square(col, row) {
        // the frame: bitumen, round the squares only, a lozenge row along it
        let m = FRAME as i64;
        let framed = (-1..=1).any(|dc| {
            (-1..=1).any(|dr| {
                let (c, r) = (col + dc, row + dr);
                if !near_square(c, r) {
                    return false;
                }
                let x0 = c * CELL as i64 - m;
                let y0 = r * CELL as i64 - m;
                fx >= x0
                    && fx < x0 + CELL as i64 + 2 * m
                    && fy >= y0
                    && fy < y0 + CELL as i64 + 2 * m
            })
        });
        if !framed {
            return (Stuff::None, 0.0, 0.0, 0.0);
        }
        // little lozenges, shell and lapis by turns, every ten pixels along the frame
        let along = (fx + fy).rem_euclid(10) as f32 - 5.0;
        let across = (fx - fy).rem_euclid(10) as f32 - 5.0;
        let lozenge = along.abs() + across.abs() < 3.5;
        let pick = ((fx + fy).div_euclid(10) + (fx - fy).div_euclid(10)).rem_euclid(3);
        let s = if lozenge && pick == 0 {
            Stuff::Shell
        } else {
            Stuff::Bitumen
        };
        return (s, 0.55, grain, 0.0);
    }
    let (lx, ly) = (fx - col * CELL as i64, fy - row * CELL as i64);
    let strip = 4;
    if lx < strip || ly < strip || lx >= CELL as i64 - strip || ly >= CELL as i64 - strip {
        return (Stuff::Lapis, 0.5, grain, 0.0);
    }
    // the plaque: its design, shrunk into the space inside the lapis strips
    let k = (CELL as f32) / (CELL as f32 - 2.0 * strip as f32);
    let px = ((lx - strip) as f32 * k).clamp(0.0, CELL as f32 - 1.0) as usize;
    let py = ((ly - strip) as f32 * k).clamp(0.0, CELL as f32 - 1.0) as usize;
    let d = design(col as u8, row as u8);
    let p = &plaques
        .iter()
        .find(|(dd, _)| *dd == d)
        .unwrap_or(&plaques[0])
        .1;
    let tint = hash(col as u32, row as u32, 3) - 0.5;
    // the shell's growth lines, curved bands across each plaque
    let bands = (((px as f32 * 0.7 + py as f32 * 0.3) * 0.21 + tint * 9.0).sin() * 0.5 + 0.5) * 0.6;
    let cut = p.cut.at(px, py);
    // a plaque is a little domed, worn at its edges
    let e = (px.min(CELL - 1 - px).min(py).min(CELL - 1 - py)) as f32 / 10.0;
    let dome = 0.62 + 0.06 * e.min(1.0);
    if cut > 0.25 {
        return (Stuff::Bitumen, dome - 0.08 * cut, grain, tint);
    }
    let s = p.set[py * CELL + px];
    let g = if s == Stuff::Shell {
        bands + 0.4 * grain
    } else {
        grain
    };
    (s, dome - 0.02 * cut, g, tint)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_board_has_its_twenty_squares_and_empty_corners() {
        let b = board();
        assert_eq!(b.len(), W * H * 4);
        let alpha = |x: usize, y: usize| b[(y * W + x) * 4 + 3];
        // a square's middle has board; the bridge's empty corners don't
        let mid = |c: usize, r: usize| (FRAME + c * CELL + CELL / 2, FRAME + r * CELL + CELL / 2);
        for (c, r) in [(0, 0), (3, 1), (4, 1), (6, 2), (7, 0)] {
            let (x, y) = mid(c, r);
            assert!(alpha(x, y) > 0, "{c},{r}");
        }
        for (c, r) in [(4, 0), (5, 2)] {
            let (x, y) = mid(c, r);
            assert_eq!(alpha(x, y), 0, "{c},{r}");
        }
    }

    #[test]
    fn the_five_rosettes_are_where_the_routes_have_them() {
        for c in 0..8u8 {
            for r in 0..3u8 {
                if is_square(c, r) {
                    assert_eq!(
                        design(c, r) == Design::Rosette,
                        crate::game::is_rosette(c, r),
                        "{c},{r}"
                    );
                }
            }
        }
    }
}
