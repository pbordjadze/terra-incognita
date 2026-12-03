//! Who lives on the page, drawn as a page artist drew a figure in mosaics: each creature a small design of
//! blocks, sized so that one under the snow fills its run's row (a storey is a row of the page), in one
//! colour so that the row's colour codes can afford it. A lemming: a round body, its ear, eye and short
//! tail, its legs in two running frames. A stoat: long and low, bounding, its black tail tip lost in the
//! dark of the run. The snowy owl: round and white, its eyes the sky showing through, its wings up and down.

use crate::encode::W;
use crate::life::{Flight, Life, Owl, STOREY};
use crate::scene::{Canvas, Layout, Moment};
use crate::teletext::{BLACK, GREEN, RED, WHITE, YELLOW};

// Facing right, top row first: '#' the creature's colour, 'o' black, '.' left as it is.
const LEMMING: [[&str; 3]; 2] = [
    [".###.#.", "#####o#", ".#..#.."],
    [".###.#.", "#####o#", "..##..."],
];
const PUP: [&str; 2] = [".##.", "##o#"];
const STOAT: [[&str; 3]; 2] = [
    ["........##.", "o########o#", "..#.....#.."],
    ["..#####.##.", "o#.....##o#", ".#.......#."],
];
const OWL_PERCHED: [&str; 5] = [".#####.", "##.#.##", "#######", ".#####.", "..#.#.."];
const OWL_UP: [&str; 4] = ["##.......##", ".###...###.", "..#######..", "...##.##..."];
const OWL_DOWN: [&str; 4] = ["...#####...", "..##.#.##..", ".#########.", "##.......##"];
const OWL_STOOP: [&str; 5] = [
    "#.........#",
    ".##.....##.",
    "..#######..",
    "...##.##...",
    "....#.#....",
];
const OWL_IN_SNOW: [&str; 3] = ["...###...", ".##.#.##.", "#########"];
const SKUA_UP: [&str; 3] = ["...##..##..", "....####...", "##########."];
const SKUA_DOWN: [&str; 3] = ["....####...", "##########.", "...##..##.."];
const NEST: [&str; 2] = [".###.", "#####"];

/// Draws `rows` with its top left at (`x`, `y`), mirrored when `left`.
fn sprite(c: &mut Canvas, x: i32, y: i32, rows: &[&str], colour: u8, left: bool, weight: u8) {
    for (dy, row) in rows.iter().enumerate() {
        let n = row.len() as i32;
        for (dx, ch) in row.bytes().enumerate() {
            let dx = if left { n - 1 - dx as i32 } else { dx as i32 };
            let want = match ch {
                b'#' => colour,
                b'o' => BLACK,
                _ => continue,
            };
            c.set(x + dx, y + dy as i32, want, false, weight);
        }
    }
}

/// A black space round a creature in the snow: the run it is in, opened as wide as it is.
fn chamber(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
    for dy in 0..h {
        for dx in -1..=w {
            c.set(x + dx, y + dy, BLACK, false, 4);
        }
    }
}

/// The top row of the storey at `d` (fractional while climbing).
fn storey_top(ground: f32, d: f32) -> i32 {
    (ground - STOREY * (d + 1.0)).round() as i32
}

/// Paints who lives there over the land.
pub fn paint_life(c: &mut Canvas, l: &Layout, life: &Life, m: &Moment) {
    let g = l.heights();
    let surface = g.surface(m.depth);
    let snow = m.depth > 0.05;
    for h in &life.holes {
        let fade = (h.age / 9.0).min(1.0);
        let deep = (h.depth * (1.0 - fade)).min(g.ground - surface);
        for k in 0..deep.round() as i32 {
            for dx in -1..=1 {
                c.set(h.x.round() as i32 + dx, surface as i32 + k, BLACK, false, 5);
            }
        }
    }
    if snow {
        for n in &life.nests {
            let y = g.ground as i32 - 2;
            sprite(c, n.round() as i32 - 2, y, &NEST, GREEN, false, 5);
        }
    }
    for s in &life.stoats {
        let y = storey_top(g.ground, s.d);
        let left = s.facing < 0.0;
        let frame = ((s.x * 0.5).floor() as i32).rem_euclid(2) as usize;
        let frame = if s.eating > 0.0 { 0 } else { frame };
        let coat = if snow { WHITE } else { RED };
        let x = s.x.round() as i32 - 5;
        if snow {
            chamber(c, x, y, 11, 3);
        }
        sprite(c, x, y, &STOAT[frame], coat, left, 14);
    }
    for le in &life.lemmings {
        let y = storey_top(g.ground, le.d);
        let x = le.x.round() as i32;
        let left = le.heading() < 0.0;
        if le.young > 0.0 {
            sprite(c, x - 2, y + 1, &PUP, YELLOW, left, 13);
            continue;
        }
        let frame = if le.moving() {
            ((le.x * 0.7).floor() as i32).rem_euclid(2) as usize
        } else {
            0
        };
        if snow {
            chamber(c, x - 3, y, 7, 3);
        }
        sprite(c, x - 3, y, &LEMMING[frame], YELLOW, left, 15);
    }
    for o in &life.owls {
        paint_owl(c, o, surface);
    }
    for s in &life.skuas {
        let x = s.x.round() as i32 - 5;
        let y = (surface - s.h).round() as i32 - 1;
        let rows = if (s.phase * 6.0).sin() > 0.0 {
            &SKUA_UP
        } else {
            &SKUA_DOWN
        };
        sprite(c, x, y, rows, WHITE, s.vx < 0.0, 9);
    }
}

/// A snowy owl, its feet at `surface - h`.
fn paint_owl(c: &mut Canvas, o: &Owl, surface: f32) {
    let x = o.x.round() as i32;
    let feet = (surface - o.h).round() as i32;
    let (rows, colour): (&[&str], u8) = match o.state {
        Flight::Perched => (&OWL_PERCHED, WHITE),
        Flight::Dropping => (&OWL_STOOP, WHITE),
        Flight::Down => {
            let y = surface.round() as i32 - 2;
            sprite(c, x - 4, y, &OWL_IN_SNOW, WHITE, false, 14);
            return;
        }
        _ if o.wing.sin() > 0.0 => (&OWL_UP, WHITE),
        _ => (&OWL_DOWN, WHITE),
    };
    let w = rows[0].len() as i32;
    let top = feet - rows.len() as i32 + 1;
    sprite(
        c,
        (x - w / 2).clamp(-w, W as i32),
        top,
        rows,
        colour,
        false,
        14,
    );
}
