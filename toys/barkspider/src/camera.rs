//! The camera over the sketchbook page, moving with the action as a page of drawings comes alive: the
//! whole open book while she waits on her tree; along the silk as it flies out over the water; in on the
//! twig at the moment the line catches; walking with her along the bridge and down her line; close on the
//! web while it fishes; and back out to the whole page for the evening's end, so the sun behind the far
//! trees and the row of sketches across the top are seen together.

use crate::ink::{Cam, Page};
use crate::play::{Phase, Play};
use crate::scene;
use crate::silk::State;

/// The whole page seen from far enough back that the book's edges and the table show round it.
pub const WHOLE: f64 = 0.94;
/// Seconds the camera stays on the twig after the silk catches.
const SNAG_S: f64 = 1.5;

fn whole(size: [f64; 2]) -> Cam {
    let mut c = Cam::whole(size);
    c.zoom = WHOLE;
    c
}

fn lerp(a: [f64; 2], b: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}

/// Where the camera wants to be now, and how quickly it should get there (a time constant, s).
pub fn aim(p: &Play, page: &Page, size: [f64; 2]) -> (Cam, f64) {
    let mut c = whole(size);
    let centre = [size[0] * 0.5, size[1] * 0.5];
    let swarm = page.px([p.go.swarm, 2.0]);
    // the moment the silk catches (or slips) across the water
    if let Some((at, t, _)) = p.snag {
        if p.t - t < SNAG_S && matches!(p.phase, Phase::Perch | Phase::Reel | Phase::Across) {
            c.focus = lerp(page.px(at), centre, 0.25);
            c.zoom = 1.55;
            return (c, 0.45);
        }
    }
    match p.phase {
        Phase::Perch | Phase::Reel => {
            let her = page.px(p.spinneret());
            match &p.line {
                Some(l) if l.state == State::Flying => {
                    // along the silk: from her to its free end, as far as it has gone
                    let end = page.px(l.end());
                    let span = (end[0] - her[0]).abs().max(size[0] * 0.25);
                    c.focus = lerp(lerp(her, end, 0.6), centre, 0.35);
                    c.zoom = (0.85 * size[0] / span).clamp(1.05, 1.45);
                    (c, 1.0)
                }
                _ if p.held => {
                    c.focus = lerp(her, centre, 0.55);
                    c.zoom = 1.12;
                    (c, 0.9)
                }
                _ => (c, 1.3),
            }
        }
        Phase::Across | Phase::Drop(_) => {
            let her = page.px(p.spider());
            c.focus = lerp(her, swarm, 0.3);
            c.zoom = 1.5;
            (c, 0.8)
        }
        Phase::Build | Phase::Catch => match &p.web {
            Some(w) => (fishing(p, page, size, w.hub, w.r), 1.6),
            None => (c, 1.3),
        },
        Phase::Torn(_) => match &p.web {
            Some(w) => {
                let hub = page.px([w.hub[0], w.hub[1] + 0.3 * w.r]);
                c.focus = lerp(hub, swarm, 0.2);
                let want = 0.5 * size[0] / (2.0 * w.r * page.s).max(1.0);
                c.zoom = want.clamp(1.4, 2.6);
                (c, 1.1)
            }
            None => (c, 1.3),
        },
        Phase::Won(s) => match &p.web {
            // a breath close on the full web, then back out to the whole page
            Some(w) if s < 3.2 => {
                c.focus = page.px(w.hub);
                c.zoom = 2.6;
                (c, 0.7)
            }
            _ => (c, 1.2),
        },
        Phase::Dark(_) | Phase::Turn(_) => (c, 1.2),
    }
}

/// While the web is spun and fishes: the web and the sun going down (the evening's clock) kept in one frame, the
/// camera drifting slowly over them, nearer the web and back, as a hand moves a page under the eye.
fn fishing(p: &Play, page: &Page, size: [f64; 2], hub: [f64; 2], r: f64) -> Cam {
    let mut c = whole(size);
    let web = page.px([hub[0], hub[1] + 0.2 * r]);
    let sun = page.px(scene::sun(&p.go, p.light));
    let (wr, sr) = (r * page.s * 1.15, scene::SUN_R * page.s * 1.3);
    let lo = [
        (web[0] - wr).min(sun[0] - sr),
        (web[1] - wr).min(sun[1] - sr),
    ];
    let hi = [
        (web[0] + wr).max(sun[0] + sr),
        // and room under the web for the mayflies dancing below it
        (web[1] + wr * 1.7).max(sun[1] + sr),
    ];
    let fit =
        (size[0] * 0.92 / (hi[0] - lo[0]).max(1.0)).min(size[1] * 0.9 / (hi[1] - lo[1]).max(1.0));
    // a slow drift: in toward the web and out again, across and back, about every 20 s
    let a = p.t * 0.31;
    let near = 0.5 - 0.5 * a.cos();
    c.zoom = (fit * (1.0 + 0.16 * near)).clamp(1.0, 2.4);
    let mid = lerp(lerp(lo, hi, 0.5), web, 0.3 * near);
    c.focus = [mid[0] + size[0] * 0.04 * (a * 0.7).sin() / c.zoom, mid[1]];
    c
}

/// Moves `cam` toward where it wants to be; keeps the page under the screen when nearer than whole.
pub fn ease(cam: &mut Cam, want: (Cam, f64), dt: f64, still: bool, t: f64) {
    let (want, tau) = want;
    let k = if still { 1.0 } else { (dt / tau).min(1.0) };
    let before = *cam;
    cam.screen = want.screen;
    cam.zoom += (want.zoom - cam.zoom) * k;
    for i in 0..2 {
        cam.focus[i] += (want.focus[i] - cam.focus[i]) * k;
    }
    let size = want.screen;
    for i in 0..2 {
        if cam.zoom <= 1.0 {
            // the whole page or more: centred, with the book's edges round it
            let mid = size[i] * 0.5;
            let near = ((cam.zoom - WHOLE) / (1.0 - WHOLE)).clamp(0.0, 1.0);
            cam.focus[i] = mid + (cam.focus[i] - mid) * near;
        } else {
            let half = size[i] * 0.5 / cam.zoom;
            cam.focus[i] = cam.focus[i].clamp(half, (size[i] - half).max(half));
        }
    }
    // the page plane leans away a little while the camera travels, and breathes when it rests
    let moving = (cam.zoom - before.zoom).abs() * 40.0
        + ((cam.focus[0] - before.focus[0]).hypot(cam.focus[1] - before.focus[1])
            / size[1].max(1.0))
            * 25.0;
    let breathe = if still { 0.0 } else { 0.03 * (t * 0.23).sin() };
    let tilt = (moving * 0.6).min(0.14) + breathe;
    cam.tilt += (tilt - cam.tilt) * (dt * 2.0).min(1.0);
}
