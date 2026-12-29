//! The panner's hands on the pan's rim, near the lens, a little below either side as a pan is held: the
//! fingers gone under the pan, the thumb lying over the rim into the water, the back of the hand and its
//! knuckles outside the rim catching the sun, the wrist, and the forearm in the sleeve of a checked wool
//! shirt (the Mackinaw cloth the stampeders wore), the cuff turned back, running off the card's side.
//! Skin has a photograph's fine grain (`card.wgsl`'s grit) and the wet thumbnail a little sheen.

use crate::cam::Cam;
use crate::scene::{grey, ink, Place};

/// Both hands, on the pan placed at `at` (they move with it).
pub fn hands(pt: &mut Cam, at: Place) {
    for side in [-1.0f32, 1.0] {
        hand(pt, at, side);
    }
}

/// Where on the rim a hand holds the pan (radians below the side).
const GRIP: f32 = 0.66;

fn hand(pt: &mut Cam, at: Place, side: f32) {
    let r = at.r;
    let soft = r * 0.008;
    // the hand's own directions: out from the pan's middle through the grip, and along the rim upward
    let o = [side * GRIP.cos(), GRIP.sin()];
    let t = [side * GRIP.sin(), -GRIP.cos()];
    let p = |a: f32, b: f32| at.px([a * o[0] + b * t[0], a * o[1] + b * t[1]]);
    let skin = |v: f32, a: f32| ink(v, 0.3, 0.03, a);
    let wrist = sleeve(pt, at, p(2.4, -0.15), p(1.36, -0.02));
    // the wrist and the back of the hand, outside the rim: one broad mass narrowing to the wrist
    let heel = p(1.28, 0.0);
    let back = p(1.14, 0.02);
    pt.line(wrist, heel, r * 0.1, soft, skin(0.38, 1.0));
    pt.line(heel, back, r * 0.135, soft, skin(0.42, 1.0));
    // the four fingers, each its own: from its knuckle on the back of the hand over the rim's outside
    // and gone under it, a dark crease round each where it presses on its neighbour, the knuckle lit
    for k in 0..4 {
        let b = -0.13 + 0.09 * k as f32;
        let kn = p(1.08, b);
        let end = p(0.99, b * 1.06);
        let thick = r * (0.036 - 0.004 * (k as f32 - 1.5).abs());
        pt.line(kn, end, thick + r * 0.009, soft, skin(0.14, 0.9));
        pt.line(kn, end, thick, soft, skin(0.44 - 0.03 * k as f32, 1.0));
        // the finger's lit ridge, toward the sun
        let ridge = [-side * r * 0.006, -r * 0.01];
        pt.line(
            [kn[0] + ridge[0], kn[1] + ridge[1]],
            [end[0] + ridge[0], end[1] + ridge[1]],
            thick * 0.35,
            thick * 0.4,
            skin(0.6, 0.55),
        );
        pt.disc(
            [kn[0] - o[0] * r * 0.005, kn[1] - r * 0.012],
            r * 0.016,
            soft * 2.0,
            skin(0.62, 0.6),
        );
    }
    for k in 0..4 {
        let b = -0.13 + 0.09 * k as f32;
        let j = p(1.025, b * 1.03);
        let side_t = [t[0] * r * 0.016, t[1] * r * 0.016];
        pt.line(
            [j[0] - side_t[0], j[1] - side_t[1]],
            [j[0] + side_t[0], j[1] + side_t[1]],
            r * 0.004,
            soft,
            skin(0.2, 0.6),
        );
    }
    // the sun on the back of the hand, its tendons faint
    let lit = [-side * r * 0.01, -r * 0.03];
    pt.line(
        [heel[0] + lit[0], heel[1] + lit[1]],
        [back[0] + lit[0], back[1] + lit[1]],
        r * 0.05,
        r * 0.04,
        skin(0.6, 0.5),
    );
    // the thumb lying over the rim into the pan, its shadow on the water, its nail
    let base = p(1.1, 0.16);
    let joint = p(1.01, 0.18);
    let tip = p(0.93, 0.17);
    pt.line(
        [base[0] + r * 0.03, base[1] + r * 0.05],
        [tip[0] + r * 0.03, tip[1] + r * 0.05],
        r * 0.04,
        r * 0.03,
        grey(0.04, 0.45),
    );
    pt.line(back, base, r * 0.06, soft, skin(0.4, 1.0));
    pt.line(base, joint, r * 0.048, soft, skin(0.46, 1.0));
    pt.line(joint, tip, r * 0.04, soft, skin(0.5, 1.0));
    pt.line(
        [base[0] + lit[0], base[1] + lit[1]],
        [tip[0] + lit[0], tip[1] + lit[1]],
        r * 0.012,
        soft * 2.0,
        skin(0.68, 0.7),
    );
    pt.disc(joint, r * 0.02, soft, skin(0.36, 0.5));
    pt.disc(tip, r * 0.024, soft, ink(0.7, 0.05, 0.3, 0.9));
    pt.disc(
        [tip[0] + lit[0], tip[1] + lit[1] * 0.5],
        r * 0.009,
        soft,
        ink(0.95, 0.0, 0.5, 0.8),
    );
}

/// The forearm from `elbow` to `wrist` in its checked wool sleeve, the cuff turned back; gives the wrist.
fn sleeve(pt: &mut Cam, at: Place, elbow: [f32; 2], wrist: [f32; 2]) -> [f32; 2] {
    let r = at.r;
    let soft = r * 0.008;
    let wool = |v: f32, a: f32| ink(v, 0.75, 0.0, a);
    let along = [wrist[0] - elbow[0], wrist[1] - elbow[1]];
    let len = (along[0] * along[0] + along[1] * along[1]).sqrt().max(1.0);
    let d = [along[0] / len, along[1] / len];
    let n = [-d[1], d[0]];
    let w = r * 0.17;
    // the arm's shadow on the water, then the sleeve and its check
    pt.line(
        [elbow[0] + r * 0.06, elbow[1] + r * 0.1],
        [wrist[0] + r * 0.06, wrist[1] + r * 0.1],
        w,
        r * 0.08,
        grey(0.03, 0.45),
    );
    pt.line(elbow, wrist, w, soft * 2.0, wool(0.32, 1.0));
    for k in 1..6 {
        let c = [
            elbow[0] + along[0] * k as f32 / 6.0,
            elbow[1] + along[1] * k as f32 / 6.0,
        ];
        pt.line(
            [c[0] - n[0] * w * 0.95, c[1] - n[1] * w * 0.95],
            [c[0] + n[0] * w * 0.95, c[1] + n[1] * w * 0.95],
            r * 0.028,
            soft,
            wool(0.12, 0.7),
        );
    }
    for k in [-0.45f32, 0.1, 0.6] {
        let off = [n[0] * w * k, n[1] * w * k];
        pt.line(
            [elbow[0] + off[0], elbow[1] + off[1]],
            [wrist[0] + off[0], wrist[1] + off[1]],
            r * 0.014,
            soft,
            wool(0.14, 0.6),
        );
    }
    // the sun along the sleeve's upper edge
    let up = if n[1] < 0.0 { n } else { [-n[0], -n[1]] };
    pt.line(
        [elbow[0] + up[0] * w * 0.7, elbow[1] + up[1] * w * 0.7],
        [wrist[0] + up[0] * w * 0.7, wrist[1] + up[1] * w * 0.7],
        r * 0.035,
        r * 0.035,
        wool(0.6, 0.4),
    );
    // the cuff turned back
    pt.line(
        [wrist[0] - n[0] * w, wrist[1] - n[1] * w],
        [wrist[0] + n[0] * w, wrist[1] + n[1] * w],
        r * 0.06,
        soft,
        wool(0.45, 1.0),
    );
    wrist
}
