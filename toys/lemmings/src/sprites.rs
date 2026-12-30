//! Who lives on the page, drawn as a page artist drew a figure in mosaics. Each creature is one colour on
//! the black of its run, so every cell it covers is that colour on black and the row's codes cost nothing
//! inside it; markings are drawn as hollows. A Norway lemming two rows tall: a golden body, its black head
//! and shoulders a hollow outlined in gold with the eye in it, its legs in two running frames. A stoat:
//! long and low, white in winter, bounding. The snowy owl: a big round white face with yellow eyes, its
//! wings out when it flies, its talons down when it stoops; it lands in a burst of snow and rises with what
//! it caught. Figures stand on whole cells and move a cell across, a row down, at a time.

use crate::encode::W;
use crate::life::{Flight, Life, Owl, STOREY};
use crate::scene::{Canvas, Layout, Moment, RUN};
use crate::teletext::{BLACK, CYAN, GREEN, RED, WHITE, YELLOW};

// Facing right, top row first: '#' the creature's colour, 'K' black, 'Y' yellow, 'W' white, '.' left as
// it is.
const LEMMING: [[&str; 6]; 2] = [
    [
        "......####..",
        "..#####..##.",
        ".######.#.##",
        "#######...##",
        "###########.",
        ".##..##..##.",
    ],
    [
        "......####..",
        "..#####..##.",
        ".######.#.##",
        "#######...##",
        "###########.",
        "..##..##.##.",
    ],
];
const PUP: [&str; 3] = ["...##.", ".###.#", "#.#.#."];
const STOAT: [[&str; 6]; 2] = [
    [
        "...............###..",
        "..............#.####",
        "..##################",
        "#.################..",
        "....##.........##...",
        "....#...........#...",
    ],
    [
        "......#######...###.",
        "....############.###",
        "...####......#######",
        "..###.........#####.",
        ".##.##.........#..#.",
        "#...................",
    ],
];
// The snowy owl: a round head with its yellow eyes a full cell each, a body wider at the bottom flecked
// black; in flight its broad wings spread from the shoulders.
const OWL_PERCHED: [&str; 12] = [
    "....WWWWWW....",
    "..WWWWWWWWWW..",
    "..WWWWWWWWWW..",
    "..WWYYWWYYWW..",
    "..WWYYWWYYWW..",
    "..WWYYWWYYWW..",
    ".WWWWWWWWWWWW.",
    ".WWWKWWWWWWWW.",
    "WWWWWWWWKWWWWW",
    "WWKWWWWWWWWWWW",
    "WWWWWWWWWWKWWW",
    ".WWWWWWWWWWWW.",
];
const OWL_UP: [&str; 8] = [
    "WW......WWWWWWWW......WW",
    "WWWW...WWWWWWWWWW...WWWW",
    "WWWWWWWWWWWWWWWWWWWWWWWW",
    ".WWWWWWWYYWWWWYYWWWWWWW.",
    "...WWWWWYYWWWWYYWWWWW...",
    ".......WYYWWWWYYW.......",
    "........WWWWWWWW........",
    ".........WWWWWW.........",
];
const OWL_DOWN: [&str; 8] = [
    "........WWWWWWWW........",
    ".......WWWWWWWWWW.......",
    "..WWWWWWWWWWWWWWWWWWWW..",
    "WWWWWWWWYYWWWWYYWWWWWWWW",
    "WWWWWWWWYYWWWWYYWWWWWWWW",
    "WWWW...WYYWWWWYYW...WWWW",
    "WW......WWWWWWWW......WW",
    ".........WWWWWW.........",
];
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
                b'K' => BLACK,
                b'Y' => YELLOW,
                b'W' => WHITE,
                _ => continue,
            };
            c.set(x + dx, y + dy as i32, want, false, weight);
        }
    }
}

/// The left edge of a figure `w` wide centred on `x`, on a cell's edge.
fn cell_left(x: f32, w: i32) -> i32 {
    ((x - w as f32 / 2.0) / 2.0).round() as i32 * 2
}

/// The dark round a creature (its run opened round it, or its burrow's mouth): `w` wide, from `y` down
/// to the storey's floor.
fn chamber(c: &mut Canvas, x: i32, y: i32, w: i32, floor: i32) {
    for yy in y - 1..floor {
        for dx in -1..=w {
            c.set(x + dx, yy, RUN, false, 4);
        }
    }
}

/// The top row of the storey at `d`, on a row's edge.
fn storey_top(ground: f32, d: f32) -> i32 {
    (ground - STOREY * (d.round() + 1.0)) as i32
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
            sprite(
                c,
                n.round() as i32 - 2,
                g.ground as i32 - 2,
                &NEST,
                GREEN,
                false,
                5,
            );
        }
    }
    for le in &life.lemmings {
        let floor = storey_top(g.ground, le.d) + STOREY as i32;
        let left = le.heading() < 0.0;
        if le.young > 0.0 {
            sprite(c, cell_left(le.x, 6), floor - 3, &PUP, YELLOW, left, 13);
            continue;
        }
        let x = cell_left(le.x, 12);
        let frame = if le.moving() {
            ((le.x * 0.5).floor() as i32).rem_euclid(2) as usize
        } else {
            0
        };
        let y = floor - 6;
        // in the runs, or in summer the dark of the heath round it at its burrow
        chamber(c, x, y, 12, floor);
        sprite(c, x, y, &LEMMING[frame], YELLOW, left, 15);
        if le.bolt > 0.0 {
            // running flat out: the snow it kicks streaming behind it
            let back = if left { x + 13 } else { x - 6 };
            for (dx, dy) in [(0, 1), (2, 1), (4, 1), (1, 4), (3, 4)] {
                c.set(back + dx, y + dy, WHITE, false, 15);
            }
        }
    }
    for s in &life.stoats {
        let floor = storey_top(g.ground, s.d) + STOREY as i32;
        let x = cell_left(s.x, 20);
        let frame = ((s.x * 0.5).floor() as i32).rem_euclid(2) as usize;
        let frame = if s.eating > 0.0 { 0 } else { frame };
        let y = floor - STOAT[frame].len() as i32;
        // in the runs, or in summer the dark of the heath round it at its burrow
        chamber(c, x, y, 20, floor);
        let coat = if snow { WHITE } else { RED };
        sprite(c, x, y, &STOAT[frame], coat, s.facing < 0.0, 14);
    }
    for o in &life.owls {
        paint_owl(c, o, surface);
    }
    for s in &life.skuas {
        let x = cell_left(s.x, 11);
        let y = (surface - s.h).round() as i32 - 1;
        let rows = if (s.phase * 6.0).sin() > 0.0 {
            &SKUA_UP
        } else {
            &SKUA_DOWN
        };
        sprite(c, x, y, rows, BLACK, s.vx < 0.0, 9);
    }
}

/// A snowy owl, its feet at `surface - h`, moving a cell across and a row down at a time.
fn paint_owl(c: &mut Canvas, o: &Owl, surface: f32) {
    let rows: &[&str] = match o.state {
        Flight::Perched | Flight::Down => &OWL_PERCHED,
        Flight::Dropping => &OWL_UP,
        _ if o.wing.sin() > 0.0 => &OWL_UP,
        _ => &OWL_DOWN,
    };
    let w = rows[0].len() as i32;
    let feet = if o.state == Flight::Down {
        surface - 1.0
    } else {
        surface - o.h
    };
    let top = ((feet - rows.len() as f32 + 1.0) / STOREY).round() as i32 * STOREY as i32;
    let x = cell_left(o.x, w).clamp(-w, W as i32);
    if o.state == Flight::Down {
        // the hollow its plunge made, dark round it
        let floor = surface as i32 + 4;
        for yy in top - 1..floor {
            for dx in -1..=w {
                c.set(x + dx, yy, BLACK, false, 8);
            }
        }
        if o.timer < 0.8 {
            splash(c, o.x, top as f32, o.timer);
        }
    }
    sprite(c, x, top, rows, WHITE, false, 14);
    if o.carrying {
        let under = top + rows.len() as i32;
        sprite(c, cell_left(o.x, 12), under, &LEMMING[0], YELLOW, false, 13);
    }
}

/// The snow thrown up where the owl went in, rising and spreading for a moment above `surface`.
fn splash(c: &mut Canvas, x: f32, surface: f32, t: f32) {
    let rise = (t * 14.0) as i32;
    for (dx, dy) in [
        (-9, 2),
        (-6, 4),
        (-3, 5),
        (3, 5),
        (6, 4),
        (9, 2),
        (-11, 0),
        (11, 0),
    ] {
        let spread = (dx as f32 * (1.0 + t)).round() as i32;
        let y = surface as i32 - dy - rise / 2;
        c.set(x.round() as i32 + spread, y, CYAN, false, 10);
        c.set(x.round() as i32 + spread + 1, y, CYAN, false, 10);
    }
}
