//! The score: what the substorm tells the instrument each frame, as Wilfred's keyboard notations told him
//! which slider to move. Each curtain sets one reflector strip's bend (where its lip throws the lower
//! border: the curtain's foot seen from the shore, `foot`), its twist (the line its light fans along: up the
//! field line through the foot to its top, `mid` and `top`), and its diaphragm (how much light it is let
//! have, station by station); each pulsating patch opens one dimpled cone's shutter. The colour record is
//! turned by the storm, and the lamp's rheostat goes up with it.

use crate::sky::{Sky, MAX_CURTAINS, MAX_PATCHES, NODES, PINK, RAYS};
use crate::view::{cot_dip, View};

/// The forms the instrument holds (forms.wgsl's FORMS): every curtain and patch at once.
pub const FORMS: usize = 16;
/// The uniform's vec4s: four of settings, three a form, two a station of every form.
pub const LEN: usize = 4 + FORMS * 3 + FORMS * NODES * 2;
/// Cells between two stations along a strip, and across it (forms.wgsl's SUB and ACROSS).
pub const SUB: u32 = 8;
pub const ACROSS: u32 = 18;

const _: () = assert!(MAX_CURTAINS + MAX_PATCHES <= FORMS);

/// The instrument's settings this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Desk {
    /// the shafts' turn (radians)
    pub shafts: f32,
    /// the lamp's rheostat (0..1.5) and how warm a dimmed lamp burns (0..1)
    pub lamp: f32,
    pub warmth: f32,
    /// the rays' strength (eased toward 1 or 0 by their switch)
    pub rays: f32,
    /// red and pink on the record (eased by their switches)
    pub red: f32,
    pub pink: f32,
}

/// The vertices one form takes (forms.wgsl).
pub fn vertices_per_form() -> u32 {
    (NODES as u32 - 1) * SUB * ACROSS * 2 * 3
}

/// A point of the sky on the screen; a point behind the watcher is put far off below.
fn put(view: &View, p: [f32; 3]) -> [f32; 2] {
    view.project(p).unwrap_or([view.aspect * 0.5, 3.0])
}

/// Writes the score for `sky` into `out` (LEN vec4s) and returns the forms in use.
pub fn write(
    sky: &Sky,
    view: &View,
    desk: &Desk,
    time: f32,
    target: [u32; 2],
    out: &mut Vec<[f32; 4]>,
) -> usize {
    out.clear();
    out.resize(LEN, [0.0; 4]);
    let flood = 0.6 + 0.6 * sky.storm;
    out[0] = [view.aspect, target[0] as f32, target[1] as f32, time];
    out[1] = [desk.lamp, desk.warmth, desk.rays, desk.shafts];
    out[2] = [desk.red, desk.pink, flood, 0.0];
    let lens = view.lens();
    out[3] = [lens[0], lens[1], 0.0, 0.0];
    let cot = cot_dip();
    let mut f = 0;
    for c in &sky.curtains {
        if f >= FORMS || c.bright < 0.003 {
            continue;
        }
        let pink = if sky.on[PINK] { sky.burst } else { 0.0 };
        let km = c.half * 2.0 / (NODES - 1) as f32;
        out[4 + f * 3] = [0.0, 1.0, c.seed, km.max(1.0)];
        let flame = if c.flame >= 0.0 {
            (c.flame / 0.75).fract()
        } else {
            -1.0
        };
        let rays = if c.flame >= 0.0 { 1.6 } else { 1.0 };
        out[4 + f * 3 + 1] = [pink, flame, rays, c.h1];
        for (i, p) in c.pts.iter().enumerate() {
            let foot = put(view, [p[0], p[1], c.h0]);
            let hm = 0.5 * (c.h0 + c.h1);
            let (mid, top) = if sky.on[RAYS] || desk.rays > 0.5 {
                (
                    put(view, [p[0], p[1] - (hm - c.h0) * cot, hm]),
                    put(view, [p[0], p[1] - (c.h1 - c.h0) * cot, c.h1]),
                )
            } else {
                // without the field to guide it, the light stands straight up the screen
                let up = (put(view, [p[0], p[1], c.h1])[1] - foot[1]).min(-0.02);
                ([foot[0], foot[1] + up * 0.5], [foot[0], foot[1] + up])
            };
            let k = 4 + FORMS * 3 + (f * NODES + i) * 2;
            out[k] = [foot[0], foot[1], top[0], top[1]];
            out[k + 1] = [mid[0], mid[1], c.at(i), c.h0];
        }
        f += 1;
    }
    for p in &sky.patches {
        if f >= FORMS || p.bright < 0.003 {
            continue;
        }
        let h = 105.0;
        let c = put(view, [p.at[0], p.at[1], h]);
        let e1 = put(view, [p.at[0] + p.r[0], p.at[1], h]);
        let e2 = put(view, [p.at[0], p.at[1] + p.r[1], h]);
        out[4 + f * 3] = [1.0, p.bright * 0.42, p.seed, 0.0];
        out[4 + f * 3 + 1] = [c[0], c[1], e1[0] - c[0], e1[1] - c[1]];
        out[4 + f * 3 + 2] = [e2[0] - c[0], e2[1] - c[1], 0.0, 0.0];
        f += 1;
    }
    out[2][3] = f as f32;
    f
}
