//! What the town puts on the glass besides the room: each projector's beam (`beams.rs`), the lamps as points of
//! light (a bare fixture a glaring point; a shielded one, seen from above, mostly the pool it lights), the
//! windows, the cars' lights and beams, and snow falling near the eye.

use crate::beams::Beam;
use crate::camera::{self, Camera};
use crate::cars::Traffic;
use crate::data::Kind;
use crate::town::Town;
use toy_kit::paint::Painter;

/// The colours: low-pressure sodium's amber (and its pink when it has just struck), a 4000 K white LED, a
/// window's tungsten, a car's halogen and its tail lamp.
pub const SODIUM: [f32; 3] = [1.0, 0.58, 0.16];
const STRIKE: [f32; 3] = [1.0, 0.32, 0.38];
pub const LED: [f32; 3] = [0.86, 0.92, 1.0];
const WINDOW: [f32; 3] = [1.0, 0.78, 0.5];
const HEADLAMP: [f32; 3] = [1.0, 0.95, 0.85];
const TAIL: [f32; 3] = [1.0, 0.12, 0.08];

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// A lamp's colour: sodium warming from its strike, or white.
pub fn lamp_colour(warm: f32, white: f32) -> [f32; 3] {
    mix3(mix3(STRIKE, SODIUM, warm.clamp(0.0, 1.0)), LED, white)
}

/// Every lamp's place on the glass (points) and its distance (m), worked out once for a camera.
pub fn places(town: &Town, cam: &Camera) -> Vec<([f32; 2], f32)> {
    town.lamps
        .iter()
        .map(|l| {
            let (alt, az) = camera::direction(l.at);
            let d = (l.at[0] * l.at[0] + l.at[1] * l.at[1]).sqrt();
            (cam.to_pt(alt, az), d)
        })
        .collect()
}

/// The beams: each projector whose line has drawn any of its circle, and each car's headlights.
/// `haze` is the haze's gain, `white` the white light's share, `t` the time (the gate's weave, 24 a second).
pub fn beams(town: &Town, traffic: &Traffic, rule: bool, white: f32, t: f32, out: &mut Vec<Beam>) {
    out.clear();
    let frame = (t * 24.0).floor();
    for p in &town.projectors {
        if p.arc <= 0.002 || p.lumens <= 0.0 {
            continue;
        }
        // the projector's tremor: the film weaves a little in the gate, frame by frame
        let weave = ((frame * 12.9898 + p.seed * 78.233).sin() * 43758.547).fract() - 0.5;
        let up = p.level * p.lumens * p.up_share;
        let lean = (p.seed - 0.5) * 0.12;
        let axis = norm([lean, (p.arc0 - 0.5) * 0.08, 1.0]);
        let col = lamp_colour(p.warm, white);
        out.push(Beam {
            apex: [p.at[0], p.at[1], p.at[2] + 10.0],
            len: 650.0 + 500.0 * p.seed,
            axis,
            tan_half: (0.30 + 0.16 * p.seed).tan(),
            col,
            // white light scatters more in the haze (Rayleigh, and the eye's rods)
            power: up / 5.0e6 * (1.0 + 0.15 * white) * if rule { 1.0 } else { 0.8 },
            arc0: p.arc0 + weave * 0.0015,
            arc: p.arc,
            seed: p.seed,
            pen: if p.arc < 1.0 { 2.2 } else { 0.0 },
        });
    }
    for c in traffic.cars.iter().filter(|c| c.seen) {
        out.push(Beam {
            apex: [c.at[0], c.at[1], c.at[2] + 0.7],
            len: 110.0,
            axis: norm([c.heading[0], c.heading[1], -0.06]),
            tan_half: 0.2,
            col: HEADLAMP,
            power: 0.012,
            arc0: 0.0,
            arc: 1.0,
            seed: 0.3,
            pen: 0.0,
        });
    }
}

fn norm(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    [v[0] / l, v[1] / l, v[2] / l]
}

/// Paints the lamps, windows and cars' lights (light, added).
/// How the lamps are seen this frame: the camera, pixels a point, the shielding rule, the white light's share.
pub struct Look<'a> {
    pub cam: &'a Camera,
    pub ppp: f32,
    pub rule: bool,
    pub white: f32,
}

pub fn lamps(
    p: &mut Painter,
    town: &Town,
    traffic: &Traffic,
    places: &[([f32; 2], f32)],
    look: &Look,
) {
    let (cam, ppp, rule, white) = (look.cam, look.ppp, look.rule, look.white);
    for (i, l) in town.lamps.iter().enumerate() {
        if !l.seen {
            continue;
        }
        let pr = &town.projectors[l.group];
        // a square put out keeps a porch light here and there, dim and warm, so the streets still read
        let porch = PORCH * (1.0 - pr.level) * f32::from(i % 4 == 0 && l.kind != Kind::Window);
        if pr.level < 0.01 && porch <= 0.0 {
            continue;
        }
        let (pt, d) = places[i];
        let near = (2500.0 / d.max(300.0)).clamp(0.3, 1.6);
        let bare = !pr.shielded(rule);
        let (col, size, bright) = match l.kind {
            Kind::Window => {
                if !town.window_on.get(i).copied().unwrap_or(false) {
                    continue;
                }
                (WINDOW, 0.38, 0.28)
            }
            Kind::Flood => (lamp_colour(pr.warm, white.max(0.7)), 0.85, 1.0),
            _ => (
                lamp_colour(pr.warm, white),
                0.5,
                if bare { 0.95 } else { 0.42 },
            ),
        };
        let px = [pt[0] * ppp, pt[1] * ppp];
        let a = (bright * near * pr.level).max(porch * near).min(1.0);
        // a porch light is a warm bulb, whatever its street's lamps were
        let col = if porch * near > bright * near * pr.level {
            WINDOW
        } else {
            col
        };
        p.glow(px, px, size * ppp, 0.7 * ppp, [col[0], col[1], col[2], a]);
        if bare && l.kind != Kind::Window {
            // a bare lamp's glare in the haze
            p.glow(
                px,
                px,
                2.2 * ppp,
                2.6 * ppp,
                [col[0], col[1], col[2], 0.05 * a],
            );
        }
    }
    for c in traffic.cars.iter().filter(|c| c.seen) {
        let (alt, az) = camera::direction(c.at);
        let pt = cam.to_pt(alt, az);
        let px = [pt[0] * ppp, pt[1] * ppp];
        // which way it is going decides whether the eye meets its headlamps or its tail lamps
        let toward =
            -(c.at[0] * c.heading[0] + c.at[1] * c.heading[1]) / (c.at[0].hypot(c.at[1])).max(1.0);
        let (col, a) = if toward > 0.0 {
            (HEADLAMP, 0.6 + 0.4 * toward)
        } else {
            (TAIL, 0.55)
        };
        p.glow(px, px, 0.6 * ppp, 0.8 * ppp, [col[0], col[1], col[2], a]);
    }
}

/// Snowflakes near the eye: (x, y in points, size, phase), drifting down and sideways.
pub fn flakes(p: &mut Painter, flakes: &[[f32; 4]], ppp: f32, fall: f32) {
    for f in flakes {
        let px = [f[0] * ppp, f[1] * ppp];
        let a = fall * (0.25 + 0.35 * f[3]);
        p.glow(px, px, f[2] * ppp, 0.8 * ppp, [0.85, 0.86, 0.9, a]);
    }
}

/// How bright a porch light left on in a square put out is, against its street lamps.
const PORCH: f32 = 0.3;

/// The touches' answers: a ring opening from a tapped square (warm if it lit, grey if it went out), and a
/// shade sliding down over a held lamp (or up off it).
pub fn marks(p: &mut Painter, marks: &[crate::touch::Mark], ppp: f32, t: f64) {
    for m in marks {
        let age = ((t - m.t0) / crate::touch::MARK_S) as f32;
        if !(0.0..1.0).contains(&age) {
            continue;
        }
        let fade = 1.0 - age * age;
        let c = if m.on {
            [1.0, 0.8, 0.5]
        } else {
            [0.85, 0.9, 1.0]
        };
        let at = [m.at[0] * ppp, m.at[1] * ppp];
        if m.aim {
            // the aim: a small ring closing onto the square in the first fifth of a second, then gone
            let k = (age / 0.2).min(1.0);
            let r = (18.0 - 10.0 * k) * ppp;
            let a = 0.7 * (1.0 - smooth(0.3, 0.6, age));
            p.glow_ring(at, r, 1.5 * ppp, 1.0 * ppp, [c[0], c[1], c[2], a]);
            p.glow_ring(at, r, 5.0 * ppp, 4.0 * ppp, [c[0], c[1], c[2], 0.2 * a]);
        } else if m.shade {
            // the shade: a bar that drops onto the lamp and stays a moment (or lifts off it)
            let k = (age / 0.25).min(1.0);
            let y = if m.on {
                -22.0 + 18.0 * k
            } else {
                -4.0 - 18.0 * k
            };
            let (a, b) = (
                [at[0] - 14.0 * ppp, at[1] + y * ppp],
                [at[0] + 14.0 * ppp, at[1] + y * ppp],
            );
            p.glow(a, b, 2.0 * ppp, 1.5 * ppp, [c[0], c[1], c[2], fade]);
            p.glow(a, b, 6.0 * ppp, 6.0 * ppp, [c[0], c[1], c[2], 0.25 * fade]);
        } else {
            // the ring: opening from the square, bright, with a glow
            let r = (6.0 + 30.0 * age.sqrt()) * ppp;
            p.glow_ring(at, r, 2.0 * ppp, 1.2 * ppp, [c[0], c[1], c[2], fade]);
            p.glow_ring(at, r, 6.0 * ppp, 5.0 * ppp, [c[0], c[1], c[2], 0.25 * fade]);
        }
    }
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
