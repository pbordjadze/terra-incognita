//! The yard and the farm beyond the deck: the tables, the women at them, the timbers' piles, the
//! neighbours' buggies and each friend's coming and going; the house, its shade tree and the windmill.

use crate::figures::{Body, Dress};
use crate::frame::{self, YARD};
use crate::game::{self, side_of, Stage, BENTS};
use crate::play::Crew;
use crate::scene::{self, man, pt, slot_u, Look, ARRIVE, DEPART, LINGER, WALK_OFF};
use crate::sheet::{dye, Ink, Sheet, V3};

/// The yard: the tables (laid for dinner from the first), the women at them, children, the neighbours'
/// buggies, and each friend's coming and going.
pub fn yard(sh: &mut Sheet, look: &Look) {
    let dinner = look.game.stage == Stage::Dinner;
    // the tables along the yard, laid from the first: cloths, bowls, the women at them
    for (k, (x, z)) in [(-10.8f32, 37.0f32), (-14.2, 41.0)].iter().enumerate() {
        table(sh, *x, *z);
        for j in 0..3u32 {
            let feet = [x - 1.0, YARD, z - 1.6 + j as f32 * 1.6];
            man(
                sh,
                feet,
                |f, s| Body::stand(f, s, 0.0),
                &Dress::woman(j + 3 * k as u32),
                false,
            );
        }
        if dinner {
            for j in 0..4 {
                let feet = [x + 1.0, YARD, z - 2.2 + j as f32 * 1.4];
                man(
                    sh,
                    feet,
                    |f, s| Body::stand(f, s, 0.0),
                    &Dress::man(90 + j + 4 * k as u32),
                    false,
                );
            }
        }
    }
    for (j, (x, z)) in [(-8.8f32, 35.0f32), (-16.0, 44.5)].iter().enumerate() {
        man(
            sh,
            [*x, YARD, *z],
            |f, s| Body::stand(f, s * 0.6, 0.0),
            &Dress::man(50 + j as u32),
            false,
        );
    }
    // the neighbours' buggies, standing in a row by the lane
    for j in 0..2 {
        buggy(
            sh,
            [-9.0 - 2.6 * j as f32, YARD, 47.0 + 1.5 * j as f32],
            -1.0,
            0.0,
            1.0,
        );
    }
    piles(sh, look);
    for c in look.yard {
        friend(sh, look, c);
    }
}

/// A long table, along the barn: its cloth and the bowls on it.
fn table(sh: &mut Sheet, x: f32, z: f32) {
    let y = YARD + 0.75;
    let Some(p) = sh.cam.project([x, y, z]) else {
        return;
    };
    sh.floor(true);
    sh.plane(
        [
            [x - 0.3, YARD, z - 2.2],
            [x + 0.9, YARD, z - 2.2],
            [x + 0.9, YARD, z + 2.2],
            [x - 0.3, YARD, z + 2.2],
        ],
        Ink::tone(0.15).ghost(0.4),
    );
    sh.floor(false);
    sh.begin(p[2] + 0.4);
    sh.plane(
        [
            [x - 0.45, y - 0.3, z - 2.0],
            [x - 0.45, y, z - 2.0],
            [x - 0.45, y, z + 2.0],
            [x - 0.45, y - 0.3, z + 2.0],
        ],
        Ink::tone(0.8),
    );
    sh.plane(
        [
            [x - 0.45, y, z - 2.0],
            [x + 0.45, y, z - 2.0],
            [x + 0.45, y, z + 2.0],
            [x - 0.45, y, z + 2.0],
        ],
        Ink::tone(0.96),
    );
    let s = sh.cam.scale(p[2]);
    for j in 0..6 {
        if let Some(c) = pt(sh, [x, y + 0.06, z - 1.7 + j as f32 * 0.68]) {
            sh.oval(
                c,
                0.15 * s,
                0.06 * s,
                Ink::tone(0.28 + 0.14 * (j % 2) as f32),
            );
        }
    }
}

/// The next bents' timbers stacked in the yard, a pile each: as many as are still to go up.
fn piles(sh: &mut Sheet, look: &Look) {
    let g = look.game;
    let laid = if matches!(
        g.stage,
        Stage::Lay | Stage::Peg | Stage::Raise | Stage::Plumb
    ) {
        usize::from(g.bent) + 1
    } else {
        BENTS
    };
    for j in 0..BENTS.saturating_sub(laid) {
        let x = 8.2 + 1.3 * j as f32;
        let z0 = 24.0 + 0.8 * j as f32;
        let z = z0 + 5.5;
        if let Some(p) = sh.cam.project([x, YARD + 0.3, z0 + 2.7]) {
            sh.begin(p[2]);
            for (k, (dx, dy)) in [
                (-0.3f32, 0.13f32),
                (0.0, 0.13),
                (0.3, 0.13),
                (-0.15, 0.39),
                (0.15, 0.39),
                (0.0, 0.65),
            ]
            .iter()
            .enumerate()
            {
                let tone = frame::oak().shade(0.85 + 0.06 * (k % 3) as f32);
                sh.timber(
                    [x + dx, YARD + dy, z0],
                    [x + dx, YARD + dy, z],
                    0.26,
                    tone,
                    -1.0,
                );
            }
        }
    }
}

/// A friend's buggy and crew: along the lane behind the barn as they come, and the crew down the deck to
/// their side, raising their hats as they get there; as they go, hats raised and back up the deck, and the
/// buggy away the way it came.
fn friend(sh: &mut Sheet, look: &Look, c: &Crew) {
    let park = [
        8.6 + 2.4 * f32::from(c.seat % 3),
        YARD,
        37.5 + 1.2 * f32::from(c.seat % 2),
    ];
    let lane = |k: f32| [park[0] + 34.0 * (1.0 - k), YARD, park[2] + 4.0 * (1.0 - k)];
    let (drive, walk, gone) = match c.went {
        None => {
            let a = (look.t - c.came) as f32;
            if a >= ARRIVE as f32 {
                buggy(sh, park, -1.0, 0.0, 1.0);
                return;
            }
            ((a / 2.4).min(1.0), ((a - 2.4) / 3.6).clamp(0.0, 1.0), false)
        }
        Some(w) => {
            let a = (look.t - w) as f32;
            if a >= DEPART as f32 {
                return;
            }
            // first their goodbye at their places (`scene::LINGER`), then back up the deck
            let a = a - LINGER as f32;
            if a < 0.0 {
                buggy(sh, park, -1.0, 0.0, 1.0);
                return;
            }
            let walk = 1.0 - (a / WALK_OFF as f32).min(1.0);
            let drive = 1.0 - ((a - WALK_OFF as f32) / 3.4).clamp(0.0, 1.0);
            (drive, walk, true)
        }
    };
    let moving = drive > 0.0 && drive < 1.0;
    let k = drive * (2.0 - drive);
    let dir = if gone && moving { 1.0 } else { -1.0 };
    if moving {
        let was = if gone { k + 0.04 } else { k - 0.04 };
        buggy(sh, lane(was.clamp(0.0, 1.0)), dir, look.t as f32, 0.3);
    }
    buggy(sh, lane(k), dir, look.t as f32, 1.0);
    if walk > 0.0 && walk < 1.0 {
        crew_walk(sh, look, c, park, walk, gone);
    }
}

/// A friend's three men between the ramp at the floor's near right (where the lane comes up from the
/// buggies) and their side of the bent (`walk` 0 at the ramp, 1 there): they come up past the camera,
/// hats raised as they get there; going, they set off from their places in their dye and walk down the deck
/// and off the plate past the camera, the dye going out of them only as they reach the ramp.
fn crew_walk(sh: &mut Sheet, look: &Look, c: &Crew, _park: V3, walk: f32, gone: bool) {
    let side = side_of(c.seat, look.crews);
    let cam = sh.cam.pos;
    let ramp = [cam[0] + 1.0, 0.0, cam[2] + 0.4];
    for j in 0..3 {
        let k = (walk - j as f32 * 0.07).clamp(0.0, 1.0);
        let to = if gone {
            // their places (`scene::grounded`)
            [
                slot_u(side, 3 + j as usize) * 1.05,
                0.0,
                scene::cam_z(look) - 3.4,
            ]
        } else {
            [
                slot_u(side, 3) * 0.8 + (j as f32 - 1.0) * 0.55,
                0.0,
                cam[2] + 6.5 + j as f32 * 0.5,
            ]
        };
        let from = [
            ramp[0] + (j as f32 - 1.0) * 0.55,
            0.0,
            ramp[2] + j as f32 * 0.5,
        ];
        let feet = frame_lerp(from, to, k);
        let d = Dress::man(u32::from(c.seat) * 3 + j).dyed(dye(c.seat));
        let d = if gone {
            Dress {
                wash: d.wash * (k / 0.3).min(1.0),
                ..d
            }
        } else {
            d
        };
        // hats raised on getting there
        if !gone && k > 0.85 {
            let up = 0.5 + 0.5 * ((look.t * 5.0 + f64::from(j)).sin() as f32);
            man(sh, feet, |f, s| Body::call(f, s, up), &d, false);
        } else {
            let ph = (look.t * 1.8 + f64::from(j) * 0.3).fract() as f32;
            man(sh, feet, |f, s| Body::walk(f, s, ph, 0.0), &d, !gone);
        }
    }
}

fn frame_lerp(a: V3, b: V3, t: f32) -> V3 {
    crate::sheet::lerp3(a, b, t.clamp(0.0, 1.0))
}

/// A Lancaster buggy (its grey top), its horse ahead toward `dir` (-1 the picture's left), at `at`.
fn buggy(sh: &mut Sheet, at: V3, dir: f32, t: f32, a: f32) {
    let Some(p) = sh.cam.project(at) else { return };
    let s = sh.cam.scale(p[2]);
    let o = [p[0], p[1]];
    let q = |x: f32, y: f32| [o[0] + x * dir * s, o[1] - y * s];
    let ink = |v: f32| Ink::tone(v).ghost(a);
    sh.floor(true);
    sh.oval(
        [o[0] + 0.6 * s, o[1]],
        1.9 * s,
        0.25 * s,
        Ink::tone(0.12).ghost(0.4 * a),
    );
    sh.floor(false);
    sh.begin(p[2]);
    // the box and its grey top, the wheels
    sh.quad(
        q(-1.0, 0.75),
        q(0.6, 0.75),
        q(0.6, 1.25),
        q(-1.0, 1.25),
        ink(0.1),
    );
    sh.quad(
        q(-1.05, 1.25),
        q(0.65, 1.25),
        q(0.6, 2.2),
        q(-1.0, 2.2),
        ink(0.66),
    );
    sh.quad(
        q(-1.0, 2.2),
        q(0.6, 2.2),
        q(0.55, 2.3),
        q(-0.95, 2.3),
        ink(0.5),
    );
    for (x, r) in [(-0.7f32, 0.5f32), (0.35, 0.45)] {
        sh.oval(q(x, r), 0.06 * s, r * s, ink(0.06));
        sh.oval(q(x, r), 0.04 * s, (r - 0.05) * s, ink(0.55));
        let sp = t * 6.0;
        sh.seg(
            q(x, r),
            q(x + 0.02 * sp.sin(), r + r * 0.9 * sp.cos()),
            0.02 * s,
            0.02 * s,
            ink(0.1),
        );
    }
    // the shafts and the horse
    sh.seg(q(0.6, 0.9), q(1.9, 1.05), 0.04 * s, 0.04 * s, ink(0.1));
    let gait = (t * 7.0).sin() * 0.12;
    sh.poly(
        &[q(1.3, 1.0), q(2.7, 1.05), q(2.75, 1.55), q(1.3, 1.5)],
        ink(0.13),
    );
    sh.poly(
        &[q(2.55, 1.45), q(2.75, 1.5), q(3.15, 2.05), q(2.95, 2.15)],
        ink(0.13),
    );
    sh.poly(
        &[q(2.95, 2.15), q(3.2, 1.95), q(3.45, 1.85), q(3.1, 2.25)],
        ink(0.11),
    );
    for (x, ph) in [(1.45f32, 1.0f32), (1.65, -1.0), (2.45, -1.0), (2.65, 1.0)] {
        sh.seg(
            q(x, 1.05),
            q(x + gait * ph, 0.02),
            0.09 * s,
            0.07 * s,
            ink(0.11),
        );
    }
    sh.seg(q(1.3, 1.4), q(1.1, 0.8), 0.06 * s, 0.03 * s, ink(0.09));
}

/// The farm beyond the barn: the house, its shade tree, the windmill turning in the wind.
pub fn farm(sh: &mut Sheet, look: &Look) {
    house(sh);
    tree(sh);
    windmill(sh, look);
}

/// The house: stone, two storeys, its chimneys.
fn house(sh: &mut Sheet) {
    // the house: stone, two storeys, its chimneys
    let (hx, hz) = (17.0f32, 60.0f32);
    if let Some(p) = sh.cam.project([hx, 0.0, hz]) {
        sh.begin(p[2]);
        let cam = sh.cam;
        let q = |x: f32, y: f32, z: f32| {
            cam.project([hx + x, YARD + y, hz + z])
                .map(|v| [v[0], v[1]])
        };
        if let (Some(a), Some(b), Some(c), Some(d), Some(e)) = (
            q(-5.0, 0.0, 0.0),
            q(5.0, 0.0, -3.0),
            q(5.0, 7.0, -3.0),
            q(-5.0, 7.0, 0.0),
            q(0.0, 10.5, -1.5),
        ) {
            sh.quad(a, b, c, d, Ink::tone(0.78));
            sh.tri(d, c, e, Ink::tone(0.3));
            for k in 0..4 {
                for r in 0..2 {
                    let wx = -3.8 + 2.4 * k as f32;
                    if let (Some(w0), Some(w1)) = (
                        q(wx, 1.4 + 3.0 * r as f32, -0.9 * (wx + 5.0) / 3.3),
                        q(wx + 0.9, 2.9 + 3.0 * r as f32, -0.9 * (wx + 5.9) / 3.3),
                    ) {
                        sh.quad(w0, [w1[0], w0[1]], w1, [w0[0], w1[1]], Ink::tone(0.12));
                    }
                }
            }
        }
        for x in [-4.2f32, 4.2] {
            if let (Some(a), Some(b)) = (q(x, 7.5, -1.5 - x * 0.3), q(x, 10.6, -1.5 - x * 0.3)) {
                sh.seg(
                    a,
                    b,
                    0.7 * sh.cam.scale(p[2]),
                    0.7 * sh.cam.scale(p[2]),
                    Ink::tone(0.45),
                );
            }
        }
    }
}

/// The shade tree.
fn tree(sh: &mut Sheet) {
    // the shade tree: a trunk, a crown of many rounded masses, lit on the sun's side
    let (tx, tz) = (-15.0f32, 62.0f32);
    if let Some(p) = sh.cam.project([tx, YARD, tz]) {
        sh.begin(p[2]);
        let s = sh.cam.scale(p[2]);
        let base = [p[0], p[1]];
        sh.seg(
            base,
            [base[0] + 0.4 * s, base[1] - 7.0 * s],
            1.1 * s,
            0.7 * s,
            Ink::tone(0.12),
        );
        for k in 0..26u64 {
            let a = game::hash(k, 3) as f32 * std::f32::consts::TAU;
            let r = (game::hash(k, 4) as f32).sqrt();
            let c = [
                base[0] + (a.cos() * r * 7.5 + 0.4) * s,
                base[1] - (12.0 + a.sin() * r * 5.0) * s,
            ];
            let rr = (2.0 + 1.6 * game::hash(k, 5) as f32) * s;
            sh.oval(
                c,
                rr,
                rr * 0.85,
                Ink::tone(0.2 + 0.08 * game::hash(k, 6) as f32),
            );
            sh.oval(
                [c[0] - 0.4 * rr, c[1] - 0.35 * rr],
                rr * 0.45,
                rr * 0.35,
                Ink::tone(0.34),
            );
        }
    }
}

/// The windmill.
fn windmill(sh: &mut Sheet, look: &Look) {
    // the windmill on its lattice tower: its wheel turns with the plate
    let (wx, wz) = (-20.0f32, 52.0f32);
    if let Some(p) = sh.cam.project([wx, YARD, wz]) {
        sh.begin(p[2]);
        let s = sh.cam.scale(p[2]);
        let foot = [p[0], p[1]];
        let top = [foot[0], foot[1] - 13.0 * s];
        let ink = Ink::tone(0.14);
        for dx in [-1.4f32, 1.4] {
            sh.seg(
                [foot[0] + dx * s, foot[1]],
                [top[0] + dx * 0.15 * s, top[1]],
                0.12 * s,
                0.1 * s,
                ink,
            );
        }
        for k in 1..6 {
            let y = k as f32 / 6.0;
            let w = 1.4 * (1.0 - y) + 0.15 * y;
            let y0 = foot[1] - 13.0 * s * y;
            let y1 = foot[1] - 13.0 * s * (y - 1.0 / 6.0);
            let w1 = 1.4 * (1.0 - y + 1.0 / 6.0) + 0.15 * (y - 1.0 / 6.0);
            sh.seg(
                [foot[0] - w * s, y0],
                [foot[0] + w1 * s, y1],
                0.05 * s,
                0.05 * s,
                ink,
            );
            sh.seg(
                [foot[0] + w * s, y0],
                [foot[0] - w1 * s, y1],
                0.05 * s,
                0.05 * s,
                ink,
            );
        }
        let turn = look.t as f32 * 1.7;
        for k in 0..18 {
            let a = turn + k as f32 / 18.0 * std::f32::consts::TAU;
            let (c, sn) = (a.cos(), a.sin());
            sh.seg(
                [top[0] + c * 0.5 * s * 0.55, top[1] + sn * 0.5 * s],
                [top[0] + c * 2.4 * s * 0.55, top[1] + sn * 2.4 * s],
                0.28 * s,
                0.32 * s,
                Ink::tone(0.2),
            );
        }
        sh.seg(
            [top[0], top[1]],
            [top[0] + 2.6 * s, top[1] + 0.2 * s],
            0.08 * s,
            0.08 * s,
            ink,
        );
        sh.quad(
            [top[0] + 2.4 * s, top[1] - 0.6 * s],
            [top[0] + 3.4 * s, top[1] - 0.6 * s],
            [top[0] + 3.4 * s, top[1] + 0.8 * s],
            [top[0] + 2.4 * s, top[1] + 0.6 * s],
            ink,
        );
    }
}
