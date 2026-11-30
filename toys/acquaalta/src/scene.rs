//! One square of the band painted from the scene as it is: the water first (an aniline wash laid in
//! horizontal strokes over every texel the water covers, the lit Basilica and the lamps mirrored in it in
//! broken strokes of colour, the ripples ruled in ink, the margin drawn where it wets the stones), the drains
//! boiling, then the boards and the people far to near, the pigeons, and last the ground painted out in black.
//!
//! Like the band's figures, the water is drawn in a cycle: its ripples are one of `RIPPLES` drawings, so the
//! square comes round to a drawing already made as the band's did.

use crate::band::{hash, Hand, Ink, Square, N};
use crate::crowd::{Crowd, BOARD, DECK, ROWS};
use crate::figure::{self, aniline as a, Place};
use crate::view;
use crate::water::Ground;

/// Drawings in the water's cycle.
pub const RIPPLES: u32 = 6;

/// The décor's glass, at half size, for the reflections (RGB transmission 0..1).
pub struct Decor {
    pub w: usize,
    pub h: usize,
    pub rgb: Vec<[f32; 3]>,
}

impl Decor {
    /// From the slide's RGBA8 pixels, halved.
    pub fn from_slide(width: u32, height: u32, px: &[u8]) -> Decor {
        let (w, h) = ((width / 2) as usize, (height / 2) as usize);
        let mut rgb = vec![[0.0; 3]; w * h];
        for y in 0..h {
            for x in 0..w {
                let mut c = [0.0; 3];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let i = ((2 * y + dy) * width as usize + 2 * x + dx) * 4;
                    for k in 0..3 {
                        c[k] += px[i + k] as f32 / 255.0 * 0.25;
                    }
                }
                rgb[y * w + x] = c;
            }
        }
        Decor { w, h, rgb }
    }

    /// The glass at a slide pixel.
    pub fn at(&self, p: [f32; 2]) -> [f32; 3] {
        let x = ((p[0] * 0.5) as isize).clamp(0, self.w as isize - 1) as usize;
        let y = ((p[1] * 0.5) as isize).clamp(0, self.h as isize - 1) as usize;
        self.rgb[y * self.w + x]
    }
}

/// What the square is painted from.
pub struct Scene<'a> {
    pub ground: &'a Ground,
    pub crowd: &'a Crowd,
    pub decor: &'a Decor,
    /// the wind across (0..1) and whether the drains run
    pub wind: f32,
    pub drains: bool,
    /// the band's frame number (which drawing of each cycle)
    pub frame: u32,
}

/// The square is painted in `STAGES` slices, as many an update as fit in its share of the frame, so no one
/// frame carries the whole drawing: the water's depths (two halves), its wash (four quarters), the ripples,
/// margin, drains and rain, the far figures, the near ones (two halves, farther first), and the stone steps
/// nearest of all. If they have not all been painted when the drum is due to turn, it waits for them.
pub const STAGES: usize = 11;
const NEAR: f32 = 9.5;

pub fn paint(sq: &mut Square, s: &Scene, depth: &mut Vec<f32>, stage: usize) {
    // the water can stand up to 1.4 m on the Basilica's front
    let top = view::texel([0.0, view::slide(0.0, view::FRONT, 1.4)[1]])[1].max(0.0) as usize;
    let q = |k: usize| top + (N - top) * k / 4;
    match stage {
        0 => {
            sq.clear();
            depth.clear();
            depth.resize(N * N, 0.0);
            depths(s, depth, top..q(2));
        }
        1 => depths(s, depth, q(2)..N),
        2..=5 => wash(sq, s, depth, q(stage - 2)..q(stage - 1)),
        6 => {
            let cyc = s.frame % RIPPLES;
            ripples(sq, s, depth, top, cyc);
            margin(sq, depth, top, cyc);
            drains(sq, s);
            rain(sq, s);
        }
        7 => items(sq, s, false, Half::Whole),
        8 => items(sq, s, true, Half::Farther),
        9 => items(sq, s, true, Half::Nearer),
        _ => crate::post::post(sq, s),
    }
}

/// The boards, people and pigeons, far to near: those beyond `NEAR`, or those within it.
fn items(sq: &mut Square, s: &Scene, near: bool, half: Half) {
    let mut order: Vec<(f32, Item)> = Vec::new();
    for (k, p) in s.crowd.people.iter().enumerate() {
        order.push((p.z, Item::Person(k)));
    }
    for (k, b) in s.crowd.boards.iter().enumerate() {
        order.push((ROWS[b.row] + 0.4, Item::Board(k)));
    }
    for (k, g) in s.crowd.pigeons.iter().enumerate() {
        order.push((g.z, Item::Pigeon(k)));
    }
    order.retain(|o| (o.0 <= NEAR) == near);
    order.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let mid = order.len().div_ceil(2);
    let span = match half {
        Half::Whole => 0..order.len(),
        Half::Farther => 0..mid,
        Half::Nearer => mid..order.len(),
    };
    for &(_, item) in &order[span] {
        match item {
            Item::Person(k) => person(sq, s, k),
            Item::Board(k) => board(sq, s, k),
            Item::Pigeon(k) => pigeon(sq, s, k),
        }
    }
}

/// Which of a list of figures (far to near) a slice paints.
enum Half {
    Whole,
    Farther,
    Nearer,
}

#[derive(Clone, Copy)]
enum Item {
    Person(usize),
    Board(usize),
    Pigeon(usize),
}

/// The depth of the water under every texel of the ground.
///
/// The water is drawn where its surface is, standing as high above the stones as it is deep: each texel's
/// line of sight is followed down to the surface (a few steps, the depth changing under it), and past the
/// Piazza's end onto the Basilica's front, where the water climbs the doorways.
fn depths(s: &Scene, depth: &mut [f32], rows: std::ops::Range<usize>) {
    let cyc = s.frame % RIPPLES;
    let (f, eye, front) = (view::F, view::EYE, view::FRONT);
    // found every other row too, each pair of rows taking the lower's depth (the surface changes slowly)
    for y in rows.step_by(2) {
        let dy = view::slide_of([0.0, y as f32 + 1.0])[1] - view::VY;
        if dy <= 0.5 {
            continue;
        }
        // and every other texel along the row; the margin's wobble at each
        for x in (0..N).step_by(2) {
            let px = view::slide_of([x as f32 + 1.0, 0.0])[0] - view::VX;
            let z0 = f * eye / dy;
            let d = if z0 > front {
                // on the wall: how far the water stands above this point of it
                let up = eye - dy * front / f;
                s.ground.depth(px * front / f, front - 0.5) - up * 100.0
            } else {
                let mut hs = s.ground.depth(px * z0 / f, z0) / 100.0;
                for _ in 0..2 {
                    let z = f * (eye - hs) / dy;
                    hs = s.ground.depth(px * z / f, z.min(61.5)) / 100.0;
                }
                hs * 100.0
            };
            // the hand's wobble on the margin: its own for each drawing of the cycle
            let wob = (hash(cyc * 7919 + (x as u32 >> 3), y as u32 >> 2) - 0.5) * 0.5;
            for yy in y..(y + 2).min(N) {
                depth[yy * N + x] = d.max(0.0) + wob;
                depth[yy * N + x + 1] = d.max(0.0) + wob;
            }
        }
    }
}

/// The water's wash over rows `rows`: an aniline blue laid in horizontal strokes, the lit Basilica and the
/// lamps mirrored in it, each stroke shifted by the hand (and by the wind); the shift wanders smoothly down
/// the rows, so a reflection wavers rather than stepping.
fn wash(sq: &mut Square, s: &Scene, depth: &[f32], rows: std::ops::Range<usize>) {
    let cyc = s.frame % RIPPLES;
    // the mirror line: where the water meets the Basilica's front
    let foot = view::slide(
        0.0,
        view::FRONT,
        s.ground.depth(0.0, view::FRONT - 0.5) / 100.0,
    )[1];
    let wind = s.wind;
    for y in rows {
        let row_seed = cyc * 131 + (y as u32) / 3;
        let band = y as f32 / 5.0;
        let (b0, f) = (band.floor() as u32, band.fract());
        let f = f * f * (3.0 - 2.0 * f);
        let wave = |b: u32| hash(cyc * 131 + b, 1) - 0.5;
        let shift = (wave(b0) * (1.0 - f) + wave(b0 + 1) * f) * (6.0 + 22.0 * wind)
            + (hash(row_seed, 2) - 0.5) * (1.0 + 4.0 * wind);
        let fy = (y % 3) as f32 / 3.0;
        let sy = view::slide_of([0.0, y as f32 + 0.5])[1];
        let fresnel = (1.0 - (sy - foot) / 900.0).clamp(0.25, 1.0);
        for x in 0..N {
            let i = y * N + x;
            let d = depth[i];
            if d <= 0.25 {
                continue;
            }
            let p = view::slide_of([x as f32 + 0.5 + shift * 0.3, y as f32 + 0.5]);
            let src = [p[0] + shift, 2.0 * foot - p[1]];
            let refl = s.decor.at(src);
            let cover = ((d - 0.25) / 1.2).clamp(0.0, 1.0);
            let shallow = (d / 6.0).clamp(0.25, 1.0);
            // the stroke's density: soft along the row and from one stroke to the next
            let fx = x as f32 / 24.0;
            let (ix, tx) = (fx as u32, fx.fract());
            let tx = tx * tx * (3.0 - 2.0 * tx);
            let along = |r: u32| hash(r * 3 + ix, 5) * (1.0 - tx) + hash(r * 3 + ix + 1, 5) * tx;
            let st = along(row_seed) * (1.0 - fy) + along(row_seed + 1) * fy;
            let mut c = [0.0; 3];
            for k in 0..3 {
                let wash = [0.07, 0.15, 0.19][k] * (0.8 + 0.4 * st);
                c[k] = (wash + refl[k] * 1.15 * fresnel * shallow).min(0.95);
            }
            sq.t[i] = c;
            sq.cov[i] = cover;
            sq.wet[i] = true;
        }
    }
}

/// The sirocco's rain, driven slantwise: strokes scraped clear of the gelatine, new on every drawing, more
/// and longer and flatter as the wind rises (none in a calm).
fn rain(sq: &mut Square, s: &Scene) {
    let w = s.wind;
    if w < 0.15 {
        return;
    }
    let n = (((w - 0.15) / 0.85).powf(1.3) * 520.0) as u32;
    let slant = 0.25 + 0.9 * w;
    let len = 9.0 + 22.0 * w;
    for i in 0..n {
        let x = hash(s.frame, i * 3) * (N as f32 + 160.0) - 160.0 * slant.min(1.0);
        let y = hash(s.frame, i * 3 + 1) * N as f32;
        let l = len * (0.6 + 0.8 * hash(s.frame, i * 3 + 2));
        let (dx, dy) = (slant * l, l);
        let h = 0.35;
        sq.clear_poly(
            &[[x, y], [x + h, y], [x + dx + h, y + dy], [x + dx, y + dy]],
            0.45,
        );
    }
}

/// The ripples ruled in ink across the water, closer and more broken in the wind; between them a stroke
/// scraped clear where a lamp catches.
fn ripples(sq: &mut Square, s: &Scene, depth: &[f32], top: usize, cyc: u32) {
    let mut hand = Hand::new(cyc * 17 + 3);
    let gap = 0.9 - 0.55 * s.wind;
    let mut z = 2.5 + gap * (cyc as f32 / RIPPLES as f32);
    while z < 60.0 {
        let k = view::scale(z);
        let (l, r) = crate::crowd::edges(z);
        let mut x = l + hand.f() * 2.0;
        while x < r {
            let len = (0.4 + 1.2 * hand.f()) * (1.0 - 0.5 * s.wind);
            let hs = s.ground.depth(x, z.min(61.5)) / 100.0;
            let a0 = view::at(x, z, hs);
            let a1 = view::at(x + len, z + len * 0.25 * s.wind, hs);
            let mid = [(a0[0] + a1[0]) * 0.5, (a0[1] + a1[1]) * 0.5];
            let (mx, my) = (mid[0] as isize, mid[1] as isize);
            if my >= top as isize
                && my < N as isize
                && mx >= 0
                && mx < N as isize
                && depth[my as usize * N + mx as usize] > 1.5
            {
                let w = (0.022 * k).clamp(0.5, 1.6);
                if hand.f() < 0.7 {
                    sq.segment(a0, [a1[0], a1[1] - 0.6 * w * hand.f()], w, 0.55);
                } else {
                    sq.clear_poly(
                        &[
                            [a0[0], a0[1] - w],
                            [a1[0], a1[1] - w],
                            [a1[0], a1[1]],
                            [a0[0], a0[1]],
                        ],
                        0.35,
                    );
                }
            }
            x += len + (0.5 + 1.5 * hand.f()) * (1.0 - 0.6 * s.wind);
        }
        z += gap * (1.0 + z / 14.0);
    }
}

/// The water's edge where it wets the stones, in ink.
fn margin(sq: &mut Square, depth: &[f32], top: usize, cyc: u32) {
    for y in top + 1..N - 1 {
        for x in 1..N - 1 {
            let i = y * N + x;
            let d = depth[i] > 0.6;
            let up = depth[i - N] > 0.6;
            let left = depth[i - 1] > 0.6;
            if d && (!up || !left) && hash(cyc + x as u32 * 3, y as u32) > 0.15 {
                let k = 1.0 - 0.7;
                for c in 0..3 {
                    sq.t[i][c] *= k;
                }
                sq.cov[i] = 1.0;
            }
        }
    }
}

/// The drains boiling where the lagoon comes up through them: a dome of water scraped clear with rings
/// round it, a drawing of six; once the water is deep, only the rings on its surface.
fn drains(sq: &mut Square, s: &Scene) {
    if !s.drains {
        return;
    }
    for (k, d) in s.ground.drains.iter().enumerate() {
        if d.flow < 0.4 {
            continue;
        }
        let deep = s.ground.depth(d.x, d.z);
        let c = view::at(d.x, d.z, 0.0);
        if c[1] < 0.0 || c[1] >= N as f32 || c[0] < -20.0 || c[0] > N as f32 + 20.0 {
            continue;
        }
        let m = view::scale(d.z);
        let phase = (s.frame + k as u32 * 5) % 6;
        let boil = (d.flow / 4.0).clamp(0.3, 1.0);
        let mut hand = Hand::new(k as u32 * 31 + phase);
        // the grate
        let gw = 0.25 * m;
        sq.ink(
            &[[c[0] - gw, c[1]], [c[0] + gw, c[1]]],
            (0.04 * m).max(0.8),
            &mut hand,
        );
        if deep < 14.0 {
            let h = (0.05 + 0.12 * boil) * m * (0.7 + 0.3 * ((phase as f32) * 1.05).sin());
            let dome = [
                [c[0] - 0.3 * m, c[1]],
                [c[0] - 0.12 * m, c[1] - h * 0.8],
                [c[0], c[1] - h],
                [c[0] + 0.12 * m, c[1] - h * 0.8],
                [c[0] + 0.3 * m, c[1]],
            ];
            sq.clear_poly(&dome, 0.8);
            sq.wash(&dome, &Ink::new(a::WATER, 0.5, 91 + phase).flat());
            sq.ink(&dome, (0.02 * m).max(0.6), &mut hand);
            for j in 0..2 {
                let r = (0.25 + 0.3 * (phase as f32 + 3.0 * j as f32) / 6.0) * m;
                let drops = [-0.6f32, 0.7];
                let p = [c[0] + drops[j] * r, c[1] - h * (0.6 + 0.4 * hand.f())];
                sq.dab(
                    p,
                    (0.03 * m).max(0.8),
                    &Ink::new([0.95, 0.97, 1.0], 0.2, 5).flat(),
                );
            }
        }
        for j in 0..2 {
            let r = (0.3 + 0.5 * ((phase + 3 * j) % 6) as f32 / 6.0) * m * (0.6 + boil);
            let ring: Vec<[f32; 2]> = (0..=16)
                .map(|i| {
                    let t = i as f32 / 16.0 * std::f32::consts::TAU;
                    [c[0] + t.cos() * r, c[1] + t.sin() * r * 0.22]
                })
                .collect();
            sq.ink(&ring, (0.018 * m).max(0.6), &mut hand);
        }
    }
}

/// A board on its trestles (or afloat), in Bismarck brown, its ends' legs in ink.
fn board(sq: &mut Square, s: &Scene, k: usize) {
    let b = &s.crowd.boards[k];
    let z = ROWS[b.row];
    let x0 = b.x + b.drift[0];
    let x1 = x0 + BOARD;
    let pav = s.ground.paving(x0 + 1.0, z);
    let deck = ((DECK - pav) / 100.0).max(0.1) + b.drift[1];
    let tilt = b.drift[2];
    let lift0 = deck - tilt * 0.3;
    let lift1 = deck + tilt * 0.3;
    let (zn, zf) = (z - 0.5, z + 0.5);
    let top = [
        view::at(x0, zf, lift0),
        view::at(x1, zf, lift1),
        view::at(x1, zn, lift1),
        view::at(x0, zn, lift0),
    ];
    let thick = 0.06;
    let face = [
        view::at(x0, zn, lift0),
        view::at(x1, zn, lift1),
        view::at(x1, zn, lift1 - thick),
        view::at(x0, zn, lift0 - thick),
    ];
    let mut hand = Hand::new(k as u32 * 11 + 1);
    if b.drift[1] <= 0.0 {
        for x in [x0 + 0.15, x1 - 0.15] {
            // the leg stands on the stones under it, measured from those under the plank's middle
            let under = s.ground.paving(x, zn);
            let leg_top = view::at(x, zn, deck - thick);
            let foot = view::at(x, zn, (under - pav) / 100.0);
            sq.ink(
                &[leg_top, foot],
                (0.035 * view::scale(zn)).max(0.8),
                &mut hand,
            );
        }
    }
    // the water standing round the trestles' legs, its line across them
    let hs = s.ground.depth(x0 + 1.0, z) / 100.0;
    if hs > 0.01 && b.drift[1] <= 0.0 {
        let h = hs.min(deck - thick);
        let front = [
            view::at(x0 - 0.1, zn, h),
            view::at(x1 + 0.1, zn, h),
            view::at(x1 + 0.1, zn, 0.0),
            view::at(x0 - 0.1, zn, 0.0),
        ];
        let mut wi = Ink::new(a::WATER, 0.8, 70 + k as u32);
        wi.angle = 0.0;
        wi.pool = 0.0;
        sq.wash(&front, &wi);
        for x in [x0 + 0.15, x1 - 0.15] {
            let c = view::at(x, zn, h);
            let r = 0.12 * view::scale(zn);
            sq.ink(&[[c[0] - r, c[1]], [c[0] + r, c[1] + 0.4]], 0.7, &mut hand);
        }
    }
    let mut wood = Ink::new(a::BROWN, 0.9, 200 + k as u32);
    wood.angle = 0.0;
    // the gelatine scraped clean under the plank first, so the water painted behind it doesn't show through
    sq.clear_poly(&top, 1.0);
    sq.clear_poly(&face, 1.0);
    sq.wash(&top, &wood);
    let mut side = wood;
    side.strength = 1.6;
    sq.wash(&face, &side);
    sq.outline(&top, 1.0, &mut hand);
    sq.outline(&face, 0.9, &mut hand);
    // a plank's joints
    for f in [0.33f32, 0.66] {
        let xa = x0 + BOARD * f;
        sq.ink(
            &[view::at(xa, zf, deck), view::at(xa, zn, deck)],
            0.6,
            &mut hand,
        );
    }
    // under water: washed over
    if let Some(w) = s.ground.surface(x0 + 1.0, z) {
        if w > DECK + 1.0 && b.drift[1] <= 0.0 {
            let mut wi = Ink::new(a::WATER, 0.9, 7);
            wi.pool = 0.0;
            sq.wash(&top, &wi);
            sq.wash(&face, &wi);
        }
    }
}

fn person(sq: &mut Square, s: &Scene, k: usize) {
    let p = &s.crowd.people[k];
    let lift = p.lift(s.ground);
    let scale = view::scale(p.z);
    let at = view::at(p.x, p.z, lift);
    if at[0] < -0.6 * scale || at[0] > N as f32 + 0.6 * scale || at[1] - 2.0 * scale > N as f32 {
        return;
    }
    let place = Place {
        at,
        scale,
        facing: p.dir.signum(),
        water: p.water(s.ground),
        wind: s.wind,
        flip: 1.0,
    };
    let kf = ((p.phase * 8.0) as u32) % 8;
    // the figure's reflection first, hanging from the water's surface where it stands
    if let Some(surf) = s.ground.surface(p.x, p.z) {
        let hs = (surf - s.ground.paving(p.x, p.z)) / 100.0;
        if hs > 0.02 {
            let base = view::at(p.x, p.z, 0.0)[1];
            let mirror = Place {
                at: [at[0], base - (2.0 * hs - lift) * scale],
                flip: -1.0,
                water: 0.0,
                ..place
            };
            sq.ghost = 0.55 * (hs / 0.08).min(1.0);
            // the reflection begins at the surface: what is under the water reflects nothing
            sq.clip[0] = base - hs * scale;
            figure::person(
                sq,
                &p.look,
                &mirror,
                kf,
                (p.tilt * place.facing, p.inside_out),
            );
            sq.ghost = 0.0;
            sq.clip[0] = f32::MIN;
        }
    }
    // a wader is drawn only above the waterline: the legs below it are lost in the water already painted
    if place.water > 0.01 {
        sq.clip[1] = at[1] - place.water * scale;
    }
    figure::person(
        sq,
        &p.look,
        &place,
        kf,
        (p.tilt * place.facing, p.inside_out),
    );
    sq.clip[1] = f32::MAX;
    if p.crew.is_some_and(|c| c.1) && p.crew.is_some_and(|c| c.0 == 0) {
        // the board the crew carries between them, by its ends at their hands
        let y = 0.95 * p.look.height / 1.7;
        let (xa, xb) = (p.x - 0.25, p.x + 2.45);
        let plank = [
            view::at(xa, p.z, y + 0.05),
            view::at(xb, p.z, y + 0.05),
            view::at(xb, p.z, y - 0.03),
            view::at(xa, p.z, y - 0.03),
        ];
        sq.wash(&plank, &Ink::new(a::BROWN, 1.0, 9));
        sq.outline(&plank, 1.0, &mut Hand::new(4));
    }
    let kf2 = (s.frame % RIPPLES) + k as u32 * 3;
    figure::wade_over(sq, &place, 0.32 * p.look.height / 1.7, kf2);
}

fn pigeon(sq: &mut Square, s: &Scene, k: usize) {
    let g = &s.crowd.pigeons[k];
    let at = view::at(g.x, g.z, g.y);
    if at[0] < -20.0 || at[0] > N as f32 + 20.0 || at[1] < -20.0 {
        return;
    }
    let kf = (g.phase as u32) % if g.flying { 4 } else { 2 };
    let facing = if g.flying {
        -1.0
    } else if hash(g.seed, 1) < 0.5 {
        1.0
    } else {
        -1.0
    };
    crate::pigeon::pigeon(sq, at, view::scale(g.z), facing, kf, g.flying, g.seed);
}
