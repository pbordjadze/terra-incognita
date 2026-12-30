//! A plate's picture put together (`Look` in, `Sheet` out): the deck and the frame, the crews at the bent in
//! the stage's pose (lifting by hand, then on pikes; pinning; carrying; resting), the master carpenter
//! calling, the ropers behind, the tables in the yard, the buggies, and at the end everyone up on the frame
//! for the picture. Things that moved while the plate was open leave a ghost (a heave, a mallet's swing).

use crate::figures::{Body, Dress, P2};
use crate::frame::{self, Pose, DECK_NEAR, INNER, OUTER, PLATE, TIE, TIMBER_COUNT, TOP};
use crate::game::{self, on_side, side_of, Game, Rules, Stage, BENTS, NEIGHBOURS, NONE, PEGS};
use crate::play::Crew;
use crate::sheet::{dye, Ink, Sheet, V3};

/// Men at each side's lift.
pub const MEN: usize = 6;
/// Seconds a friend's buggy takes up the lane and their crew to come onto the deck.
pub const ARRIVE: f64 = 6.0;
/// And to go.
pub const DEPART: f64 = 7.0;
const PIKE: f32 = 4.2;
const GRIP: f32 = 1.35;

/// What the picture is of.
pub struct Look<'a> {
    pub game: &'a Game,
    pub rules: Rules,
    pub crews: &'a [u8],
    /// this phone's seat, and whether friends are here (then its own crew is marked)
    pub me: u8,
    pub together: bool,
    pub yard: &'a [Crew],
    /// the bent's angles shown, and a moment before (a ghost where they differ)
    pub th: [f32; 2],
    pub th_was: [f32; 2],
    /// the plate's time (this phone's seconds)
    pub t: f64,
    /// each side's last heave (this phone's seconds) and whose
    pub heaved: [f64; 2],
    pub heaved_by: [u8; 2],
    /// pegs lately struck: which, by whom, when
    pub strikes: &'a [(u8, u8, f64)],
    /// the master carpenter's arm (0 down, 1 up)
    pub call: f32,
}

/// Who a man at a side's place `i` is: a player's crew (their seat) when they hold the side and are in
/// place, else a neighbour.
pub fn owner(look: &Look, side: u8, i: usize) -> Option<u8> {
    let players: Vec<u8> = look
        .crews
        .iter()
        .copied()
        .filter(|&s| side_of(s, look.crews) == side && in_place(look, s))
        .collect();
    let n = players.len();
    // the players' men take the places nearest the middle, where the camera sees them best
    let k = 3 * n.min(2);
    (n > 0 && i >= MEN.saturating_sub(k)).then(|| players[(MEN - 1 - i) % n])
}

/// The colourist's mark for this phone's own crew: a pool of its dye brushed on the floor under each of
/// its men (every crew wears its seat's dye on every phone; each phone pools its own).
fn mark_mine(sh: &mut Sheet, look: &Look, who: Option<u8>, feet: V3) {
    if who != Some(look.me) {
        return;
    }
    if let Some(p) = sh.cam.project(feet) {
        let s = sh.cam.scale(p[2]);
        sh.wash([p[0], p[1] - 0.05 * s], 0.95 * s, dye(look.me), 0.95);
    }
}

/// A heave where it landed: a flash of the crew's dye on the floor under the men who gave it.
fn mark_heave(sh: &mut Sheet, who: Option<u8>, by: u8, age: f64, feet: V3) {
    if who != Some(by) || !(0.0..0.9).contains(&age) {
        return;
    }
    if let Some(p) = sh.cam.project(feet) {
        let s = sh.cam.scale(p[2]);
        let k = (1.0 - age as f32 / 0.9).powi(2);
        sh.wash(
            [p[0], p[1] - 0.3 * s],
            (1.1 + 0.8 * age as f32) * s,
            dye(by),
            k,
        );
    }
}

/// Whether a seat's crew is on the deck (not still coming up from the buggy).
pub fn in_place(look: &Look, seat: u8) -> bool {
    look.yard
        .iter()
        .any(|c| c.seat == seat && c.went.is_none() && look.t - c.came >= ARRIVE)
}

fn dress_for(owner: Option<u8>, k: u32) -> Dress {
    match owner {
        Some(s) => Dress::man(k).dyed(dye(s)),
        None => Dress::man(k),
    }
}

/// The across-place of side `side`'s man `i`.
pub(crate) fn slot_u(side: u8, i: usize) -> f32 {
    let u = -4.5 + i as f32 * 0.72;
    if side == 0 {
        u
    } else {
        -u
    }
}

/// Puts a man on the floor at `feet` (world): his shadow under him, him at his depth.
pub(crate) fn man(
    sh: &mut Sheet,
    feet: V3,
    f: impl Fn(P2, f32) -> Body,
    d: &Dress,
    away: bool,
) -> Option<Body> {
    let p = sh.cam.project(feet)?;
    let s = sh.cam.scale(p[2]);
    let b = f([p[0], p[1]], s);
    sh.floor(true);
    if d.a > 0.5 {
        sh.oval(
            [p[0] + 0.35 * s, p[1] + 0.02 * s],
            0.42 * s,
            0.07 * s,
            Ink::tone(0.12).ghost(0.45),
        );
    }
    sh.floor(false);
    sh.begin(p[2]);
    b.draw(sh, d, away);
    Some(b)
}

pub(crate) fn pt(sh: &Sheet, p: V3) -> Option<P2> {
    sh.cam.project(p).map(|q| [q[0], q[1]])
}

/// The rising bent's crews, on their pikes or lifting by hand.
fn lifters(sh: &mut Sheet, look: &Look, pose: &Pose, was: &Pose) {
    for side in 0..2u8 {
        let age = look.t - look.heaved[usize::from(side)];
        let effort = (1.0 - age / 0.45).clamp(0.0, 1.0) as f32;
        for i in 0..MEN {
            let who = owner(look, side, i);
            let d = dress_for(who, i as u32 + 7 * u32::from(side));
            let u = slot_u(side, i);
            if effort > 0.5 {
                lifter(sh, was, u, effort, &d.ghost(0.16));
            }
            if let Some(feet) = lifter(sh, pose, u, effort, &d) {
                mark_mine(sh, look, who, feet);
                mark_heave(sh, who, look.heaved_by[usize::from(side)], age, feet);
            }
        }
    }
}

/// One man at the lift.
fn lifter(sh: &mut Sheet, pose: &Pose, u: f32, effort: f32, d: &Dress) -> Option<V3> {
    let uc = u.clamp(-OUTER, OUTER);
    let rmax = if uc.abs() <= INNER + 0.3 {
        TOP
    } else if uc.abs() >= OUTER - 0.5 {
        PLATE
    } else {
        TIE
    };
    let top = pose.at(uc, rmax);
    if top[1] <= 2.05 {
        // by hand, under the top
        let feet = [u, 0.0, top[2] - 0.32];
        let h = [top[0], top[1].max(0.9), top[2]];
        let hp = pt(sh, h)?;
        man(
            sh,
            feet,
            |f, s| Body::lift(f, s, [[hp[0] - 0.12 * s, hp[1]], [hp[0] + 0.12 * s, hp[1]]]),
            d,
            true,
        );
        return Some(feet);
    }
    // on a pike: its iron in the timber as high as it reaches
    let th = (pose.th[0] + (pose.th[1] - pose.th[0]) * ((uc + OUTER) / (2.0 * OUTER))).to_radians();
    let r = rmax.min((GRIP + 0.97 * PIKE) / th.sin().max(0.05));
    let c = pose.at(uc, r);
    let dy = (c[1] - GRIP).max(0.0);
    let dz = (PIKE * PIKE - dy * dy).max(0.1).sqrt();
    let hand = [c[0] + (u - uc) * 0.4, GRIP - 0.08 * effort, c[2] - dz];
    let dir = [hand[0] - c[0], hand[1] - c[1], hand[2] - c[2]];
    let l = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2])
        .sqrt()
        .max(1e-3);
    let unit = [dir[0] / l, dir[1] / l, dir[2] / l];
    let along = |k: f32| {
        [
            hand[0] + unit[0] * k,
            hand[1] + unit[1] * k,
            hand[2] + unit[2] * k,
        ]
    };
    let feet = [hand[0], 0.0, hand[2] - 0.42];
    let (g1, g2) = (pt(sh, hand)?, pt(sh, along(0.55))?);
    let fp = sh.cam.project(feet)?;
    sh.begin(fp[2] + 0.05);
    sh.timber(c, along(1.1), 0.08, Ink::tone(0.22).ghost(d.a), -1.0);
    man(sh, feet, |f, s| Body::push(f, s, [g1, g2], effort), d, true);
    Some(feet)
}

/// The ropers beyond the bent, holding it from going over.
fn ropers(sh: &mut Sheet, pose: &Pose) {
    for (k, u) in [-INNER, INNER].iter().enumerate() {
        let top = pose.at(*u, TOP);
        let feet = [*u * 1.6, 0.0, pose.z + 5.5];
        let hand = [feet[0] + 0.1, 1.0, feet[2] - 0.35];
        let (Some(a), Some(b)) = (pt(sh, top), pt(sh, hand)) else {
            continue;
        };
        let z = sh.cam.project(feet).map_or(0.0, |p| p[2]);
        sh.begin(z + 0.2);
        let w = 0.025 * sh.cam.scale(z);
        sh.seg(a, b, w * 0.6, w, Ink::tone(0.55));
        man(
            sh,
            feet,
            |f, s| Body::haul(f, s, b),
            &Dress::man(20 + k as u32),
            false,
        );
    }
}

/// Which way this phone looks over the deck: -1 from my crew's side at the left, 1 at the right.
fn my_hand(look: &Look) -> f32 {
    if side_of(look.me, look.crews) == 0 {
        -1.0
    } else {
        1.0
    }
}

/// My crew's head man, nearest the camera on my crew's side, in my crew's dye: he takes up the master's
/// call with his arm, and the picture is seen over his shoulder.
fn foreman(sh: &mut Sheet, look: &Look) {
    let c = sh.cam.pos;
    let feet = [c[0] + 1.45 * my_hand(look), 0.0, c[2] + 2.9];
    let d = Dress {
        hat: 0.1,
        ..Dress::man(5).dyed(dye(look.me))
    };
    let d = Dress { wash: 1.0, ..d };
    if let Some(p) = sh.cam.project(feet) {
        let s = sh.cam.scale(p[2]);
        sh.floor(true);
        sh.wash([p[0], p[1] - 0.05 * s], 0.9 * s, dye(look.me), 0.9);
        sh.floor(false);
    }
    let arm = if look.game.stage == Stage::Raise {
        look.call
    } else {
        0.15
    };
    man(sh, feet, |f, s| Body::call(f, s, arm), &d, true);
}

/// The master carpenter out on the deck's middle: calling the lift, or sighting his plumb line, his back
/// to the camera, facing the bent.
fn master(sh: &mut Sheet, look: &Look) {
    let feet = [
        sh.cam.pos[0] - 0.5 * my_hand(look),
        0.0,
        sh.cam.pos[2] + 6.5,
    ];
    let d = Dress {
        hat: 0.06,
        ..Dress::man(3)
    };
    if look.game.stage == Stage::Plumb {
        if let Some(b) = man(sh, feet, Body::plumb, &d, true) {
            let h = b.hand(1);
            let bob = [h[0], h[1] + 1.1 * b.s];
            sh.seg(h, bob, 0.012 * b.s, 0.012 * b.s, Ink::tone(0.7));
            sh.oval(bob, 0.04 * b.s, 0.06 * b.s, Ink::tone(0.1));
        }
    } else {
        man(sh, feet, |f, s| Body::call(f, s, look.call), &d, true);
    }
}

/// The pinners at the laid bent's pegs: whoever drove one lately, swinging; the neighbours waiting at the
/// ones not yet driven.
fn pinners(sh: &mut Sheet, look: &Look, pose: &Pose) {
    for i in 0..PEGS {
        let at = frame::peg_world(pose, i);
        let struck = look.strikes.iter().rev().find(|s| usize::from(s.0) == i);
        let (who, age) = match struck {
            Some(&(_, by, t)) if look.t - t < 0.7 => (by, (look.t - t) as f32),
            _ => {
                if look.game.pegs[i] != NONE || i % 2 == 1 {
                    continue;
                }
                (NEIGHBOURS, 1.0)
            }
        };
        let d = if usize::from(who) < game::SEATS {
            Dress::man(i as u32 + 30).dyed(dye(who))
        } else {
            Dress::man(i as u32 + 30)
        };
        let feet = [
            at[0] + if at[0] < 0.0 { 0.55 } else { -0.55 },
            0.0,
            at[2] - 0.5,
        ];
        let Some(peg) = pt(sh, at) else { continue };
        let up = !(0.0..0.22).contains(&age);
        if !up {
            // the swing, as the open plate caught it
            mallet(sh, feet, true, peg, &d.ghost(0.3));
        }
        mallet(sh, feet, up, peg, &d);
    }
}

fn mallet(sh: &mut Sheet, feet: V3, up: bool, peg: P2, d: &Dress) {
    if let Some(b) = man(sh, feet, |f, s| Body::mallet(f, s, up, peg), d, true) {
        let h = b.hand(0);
        let s = b.s;
        let head = if up {
            [h[0] - 0.1 * s, h[1] - 0.5 * s]
        } else {
            [peg[0], peg[1] - 0.12 * s]
        };
        sh.seg(h, head, 0.035 * s, 0.035 * s, Ink::tone(0.4).ghost(d.a));
        sh.seg(
            [head[0] - 0.16 * s, head[1]],
            [head[0] + 0.16 * s, head[1]],
            0.16 * s,
            0.16 * s,
            Ink::tone(0.3).ghost(d.a),
        );
    }
}

/// The crews standing by (each at their place by the laid bent, or back from a standing one).
fn standing_by(sh: &mut Sheet, look: &Look, z: f32, back: f32) {
    for side in 0..2u8 {
        for i in 0..MEN {
            let who = owner(look, side, i);
            let d = dress_for(who, i as u32 + 7 * u32::from(side));
            let u = slot_u(side, i);
            let jig = game::hash(i as u64, u64::from(side)) as f32;
            let feet = [u, 0.0, (z - back - 0.6 * jig).max(DECK_NEAR + 0.3)];
            man(sh, feet, |f, s| Body::stand(f, s, jig - 0.5), &d, true);
            mark_mine(sh, look, who, feet);
        }
    }
}

/// The crews waiting along each side of the laid bent while it is pinned, clear of its pegs.
fn flanking(sh: &mut Sheet, look: &Look, z: f32) {
    for side in 0..2u8 {
        let sign = if side == 0 { -1.0 } else { 1.0 };
        for i in 0..MEN {
            let who = owner(look, side, i);
            let d = dress_for(who, i as u32 + 7 * u32::from(side));
            let jig = game::hash(i as u64, u64::from(side) + 3) as f32;
            let u = sign * (OUTER + 0.7 + 0.55 * (i % 2) as f32 + 0.2 * jig);
            let feet = [u, 0.0, z - 0.8 - i as f32 * 1.15];
            man(sh, feet, |f, s| Body::stand(f, s, jig - 0.5), &d, false);
            mark_mine(sh, look, who, feet);
        }
    }
}

/// The master carpenter's things in the near corner of the floor: the spare pike poles laid down, his
/// tool chest, the coil of rope.
fn near_things(sh: &mut Sheet, hand: f32) {
    let c = sh.cam.pos;
    let z = c[2] + 3.4;
    // across the camera, on the hand given (1 its right)
    let o = |dx: f32| c[0] + hand * (0.3 + dx);
    if let Some(p) = sh.cam.project([o(1.4), 0.0, z]) {
        sh.begin(p[2]);
        for k in 0..4 {
            let x = 0.6 + 0.16 * k as f32;
            sh.timber(
                [o(x), 0.05 + 0.03 * (k % 2) as f32, z - 1.4],
                [o(x + 0.5), 0.05, z + 3.6],
                0.07,
                Ink::tone(0.3 + 0.05 * k as f32),
                -1.0,
            );
        }
        // the chest, its lid lit
        sh.plane(
            [
                [o(1.3), 0.0, z],
                [o(2.1), 0.0, z],
                [o(2.1), 0.45, z],
                [o(1.3), 0.45, z],
            ],
            Ink::tone(0.2),
        );
        sh.plane(
            [
                [o(1.3), 0.45, z],
                [o(2.1), 0.45, z],
                [o(2.1), 0.45, z + 0.45],
                [o(1.3), 0.45, z + 0.45],
            ],
            Ink::tone(0.5),
        );
        if let Some(r) = pt(sh, [o(1.7), 0.06, z - 0.9]) {
            let s = sh.cam.scale(p[2] - 0.9);
            for k in 0..4 {
                let rr = (0.32 - 0.06 * k as f32) * s;
                sh.oval(r, rr, rr * 0.35, Ink::tone(0.75 - 0.12 * (k % 2) as f32));
            }
        }
    }
}

/// The timbers of the next bent carried out from the piles at the right, one after another, the carriers
/// walking in with each on their shoulders and laying it.
fn carriers(sh: &mut Sheet, look: &Look, z: f32) {
    let f = (look.game.since / game::LAY).clamp(0.0, 1.0) as f32;
    let k = ((f * TIMBER_COUNT as f32) as usize).min(TIMBER_COUNT - 1);
    let into = f * TIMBER_COUNT as f32 - k as f32;
    let x0 = 9.0 * (1.0 - into);
    let zc = z - 2.5 - 3.0 * (k % 3) as f32 / 2.0;
    let a = [x0 - 2.6, 1.45, zc];
    let b = [x0 + 2.6, 1.45, zc];
    if let Some(p) = sh.cam.project(a) {
        sh.begin(p[2] - 0.1);
        sh.timber(a, b, 0.26, frame::oak(), -1.0);
    }
    for (j, x) in [-2.2f32, -0.75, 0.75, 2.2].iter().enumerate() {
        let feet = [x0 + *x, 0.0, zc - 0.25];
        let ph = (look.t * 1.6 + j as f64 * 0.5).fract() as f32;
        man(
            sh,
            feet,
            |f, s| {
                let mut b = Body::walk(f, s, ph, -1.0);
                b.hands = [
                    [f[0] - 0.08 * s, f[1] - 1.5 * s],
                    [f[0] + 0.08 * s, f[1] - 1.55 * s],
                ];
                b
            },
            &Dress::man(40 + j as u32),
            false,
        );
    }
}

/// Everyone up on the frame for the picture: on each bent's tie beam, a few on the nearest top beam,
/// the crews' own on the nearest bent, the rest along the deck's edge.
fn on_the_frame(sh: &mut Sheet, look: &Look) {
    let mut k = 0u32;
    let players: Vec<u8> = look
        .crews
        .iter()
        .copied()
        .filter(|&s| in_place(look, s))
        .collect();
    for b in 0..BENTS {
        let z = frame::bent_z(b);
        let spots: &[f32] = if b == BENTS - 1 {
            &[-5.0, -3.4, -1.2, 1.2, 3.4, 5.0]
        } else {
            &[-4.4, -0.9, 3.6]
        };
        for (j, u) in spots.iter().enumerate() {
            let who = (b == BENTS - 1 && j < 2 * players.len().min(3))
                .then(|| players[j % players.len().max(1)]);
            let d = dress_for(who, k);
            let jig = game::hash(u64::from(k), 5) as f32 - 0.5;
            let feet = [*u + 0.3 * jig, TIE + 0.13, z - 0.05];
            man(sh, feet, |f, s| Body::stand(f, s, jig), &d, false);
            mark_mine(sh, look, who, feet);
            k += 1;
        }
    }
    for (j, u) in [-1.0f32, 1.0].iter().enumerate() {
        man(
            sh,
            [*u, TOP + 0.13, frame::bent_z(BENTS - 1)],
            |f, s| Body::call(f, s, j as f32),
            &Dress::man(60 + j as u32),
            false,
        );
    }
    // the women and the children come up from the tables for it, in front
    for j in 0..6u32 {
        let u = -3.4 + j as f32 * 1.35;
        let child = j % 3 == 1;
        let feet = [u + 0.5, 0.0, sh.cam.pos[2] + 6.0 + 0.3 * (j % 2) as f32];
        let k = if child { 0.68 } else { 1.0 };
        man(
            sh,
            feet,
            |f, s| Body::stand(f, s * k, 0.0),
            &if child {
                Dress::man(80 + j)
            } else {
                Dress::woman(j)
            },
            true,
        );
    }
    // the front row, the players' crews in the middle of it
    let n = players.len();
    for j in 0..7usize {
        let u = -3.4 + j as f32 * 1.12;
        let jig = game::hash(j as u64, 77) as f32 - 0.5;
        let mid = j.abs_diff(3);
        let who = (n > 0 && mid < 2 * n.min(2)).then(|| players[mid % n]);
        let feet = [u, 0.0, sh.cam.pos[2] + 4.4 + 0.3 * jig];
        let d = dress_for(who, 70 + j as u32);
        man(sh, feet, |f, s| Body::stand(f, s, jig), &d, true);
        mark_mine(sh, look, who, feet);
    }
}

/// The colourist's marks on the plate: a wash of the crew's dye on a peg just driven (a heave's is under
/// its men, `lifters`).
fn marks(sh: &mut Sheet, look: &Look, pose: &Pose) {
    for &(i, by, t) in look.strikes {
        let age = (look.t - t) as f32;
        if age > 1.0 || usize::from(by) >= game::SEATS {
            continue;
        }
        if let Some(p) = sh.cam.project(frame::peg_world(pose, usize::from(i))) {
            let s = sh.cam.scale(p[2]);
            sh.wash(
                [p[0], p[1]],
                (0.5 + 0.9 * age) * s,
                dye(by),
                (1.0 - age).powi(2),
            );
        }
    }
}

/// The pose of the bent being worked, given the angles shown.
pub fn work_pose(look: &Look, th: [f32; 2]) -> Pose {
    let g = look.game;
    let mut p = Pose {
        z: frame::bent_z(usize::from(g.bent).min(BENTS - 1)),
        th,
        shear: 0.0,
        gape: 0.0,
    };
    let rack = (th[0] - th[1]) / 20.0;
    if !look.rules.braces {
        p.shear = rack.clamp(-1.0, 1.0) * 0.08;
    }
    if !look.rules.pegs {
        p.gape = 0.22 * (th[0].max(th[1]) / 90.0);
    }
    p
}

/// Where the camera's stand faces: the bent being worked; moved up to the next one while its timbers are
/// carried out; back for the whole frame at the end.
pub fn cam_z(look: &Look) -> f32 {
    let g = look.game;
    let b = usize::from(g.bent).min(BENTS - 1);
    match g.stage {
        Stage::Lay if b > 0 => {
            let k = ((g.since / 1.6).clamp(0.0, 1.0) as f32).powi(2);
            let k = k * (3.0 - 2.0 * k.sqrt()).min(1.0);
            frame::bent_z(b - 1) + (frame::bent_z(b) - frame::bent_z(b - 1)) * k
        }
        Stage::Plates | Stage::Photo | Stage::Dinner => frame::bent_z(BENTS - 1) + 2.6,
        _ => frame::bent_z(b),
    }
}

/// The whole picture.
pub fn compose(sh: &mut Sheet, look: &Look) {
    sh.clear();
    sh.cam = crate::sheet::Cam::facing(sh.w, sh.h, cam_z(look));
    sh.floor(true);
    frame::deck(sh);
    sh.floor(false);
    crate::yard::farm(sh, look);
    let g = look.game;
    let stage = g.stage;
    let finale = matches!(stage, Stage::Plates | Stage::Photo | Stage::Dinner);
    let standing = if finale {
        BENTS
    } else {
        usize::from(g.bent).min(BENTS)
    };
    for k in 0..standing {
        let p = Pose::standing(k);
        sh.begin(p.depth());
        frame::bent(sh, &p, TIMBER_COUNT, look.rules.braces, None, 1.0);
    }
    if standing > 1 {
        sh.begin(frame::bent_z(standing - 1) + 2.0);
        frame::girts(sh, standing);
    }
    let pose = work_pose(look, look.th);
    match stage {
        Stage::Lay | Stage::Peg => work_on_floor(sh, look, &pose),
        Stage::Raise | Stage::Plumb => work_raise(sh, look, &pose),
        Stage::Plates | Stage::Photo | Stage::Dinner => finale_scene(sh, look),
    }
    if !finale {
        master(sh, look);
        near_things(sh, -my_hand(look));
        foreman(sh, look);
    }
    crate::yard::yard(sh, look);
    marks(sh, look, &pose);
    sh.finish();
}

fn peg_inks(g: &Game) -> [Option<Ink>; PEGS] {
    std::array::from_fn(|i| match g.pegs[i] {
        NONE => None,
        s if usize::from(s) < game::SEATS => Some(Ink::dyed(0.78, dye(s), 0.95)),
        _ => Some(Ink::tone(0.72)),
    })
}

fn work_on_floor(sh: &mut Sheet, look: &Look, pose: &Pose) {
    let g = look.game;
    let flat = Pose {
        th: [0.0; 2],
        ..*pose
    };
    let laid = if g.stage == Stage::Lay {
        ((g.since / game::LAY) * TIMBER_COUNT as f64) as usize
    } else {
        TIMBER_COUNT
    };
    let pegs = peg_inks(g);
    sh.floor(true);
    frame::bent(
        sh,
        &flat,
        laid,
        look.rules.braces,
        (g.stage == Stage::Peg).then_some(&pegs),
        1.0,
    );
    sh.floor(false);
    if g.stage == Stage::Lay {
        carriers(sh, look, pose.z);
        flanking(sh, look, pose.z);
    } else {
        pinners(sh, look, &flat);
        flanking(sh, look, pose.z);
    }
}

fn work_raise(sh: &mut Sheet, look: &Look, pose: &Pose) {
    let g = look.game;
    let was = work_pose(look, look.th_was);
    let moved = (look.th[0] - look.th_was[0]).abs() + (look.th[1] - look.th_was[1]).abs();
    if moved > 1.5 && g.stage == Stage::Raise {
        sh.begin(was.depth() + 0.01);
        frame::bent(sh, &was, TIMBER_COUNT, look.rules.braces, None, 0.2);
    }
    sh.begin(pose.depth());
    frame::bent(sh, pose, TIMBER_COUNT, look.rules.braces, None, 1.0);
    if g.stage == Stage::Raise {
        ropers(sh, pose);
        lifters(sh, look, pose, &was);
    } else {
        standing_by(sh, look, pose.z, 5.0);
        // the brace nailed at the left post
        let nail = [-OUTER + 0.6, 0.0, pose.z - 0.6];
        let at = [-OUTER, 1.2, pose.z];
        if let Some(peg) = pt(sh, at) {
            let up = !(1.1..1.35).contains(&g.since) && !(1.5..1.7).contains(&g.since);
            mallet(sh, nail, up, peg, &Dress::man(11));
        }
    }
    let _ = on_side(0, look.crews);
}

fn finale_scene(sh: &mut Sheet, look: &Look) {
    let g = look.game;
    match g.stage {
        Stage::Plates => {
            let up = (g.since / 2.0) as f32;
            let rafters = (((g.since - 2.0) / 0.25).max(0.0)) as usize;
            sh.begin(frame::bent_z(1));
            frame::roof(sh, up, rafters);
            standing_by(sh, look, frame::bent_z(BENTS - 1), 3.0);
        }
        Stage::Photo => {
            sh.begin(frame::bent_z(1));
            frame::roof(sh, 1.0, 99);
            on_the_frame(sh, look);
        }
        _ => {
            sh.begin(frame::bent_z(1));
            frame::roof(sh, 1.0, 99);
            standing_by(sh, look, frame::bent_z(BENTS - 1), 4.0);
        }
    }
}
