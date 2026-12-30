//! The finished frame: the plates and rafters going up, everyone up on it for the picture, and dinner.

use crate::figures::{Body, Dress};
use crate::frame::{self, TIE, TOP};
use crate::game::{self, Stage, BENTS};
use crate::scene::{dress_for, in_place, man, mark_mine, standing_by, Look};
use crate::sheet::Sheet;

pub(crate) fn finale_scene(sh: &mut Sheet, look: &Look) {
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
            let d = dress_for(look, who, k);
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
        let d = dress_for(look, who, 70 + j as u32);
        man(sh, feet, |f, s| Body::stand(f, s, jig), &d, true);
        mark_mine(sh, look, who, feet);
    }
}
