//! The phone passed on, in the field: the morning just flown drifts off into the haze, cooling, while the
//! next colour's balloon is inflated on its tether at the launch site north of the pole, its burner
//! blasting as its crew fills it; let go, its tether drops into the grass. And while someone flies, the
//! pilot's reading of the next seconds: a dotted crayon line ahead of the basket that bends the moment
//! the burner or the vent does, though the balloon itself answers late.

use crate::draw::{balloon, flame, hash, Brush, Look, Parts, View};
use crate::flight::{self, wind, Balloon, FORECAST, RIM, START};
use crate::valley::ENVELOPE;
use toy_kit::paint::Painter;

/// How long the morning just flown takes to fade into the haze (s).
const FADE: f64 = 5.0;
/// After a round ends: when the next balloon starts filling, and how long it takes (s).
pub const FILL_FROM: f64 = 0.4;
pub const FILL: f64 = 1.2;
/// How long the dropped tether takes to fall (s).
const DROP: f64 = 1.2;

/// The morning just flown, drifting off.
#[derive(Clone, Debug)]
pub struct Leaving {
    pub b: Balloon,
    pub look: Look,
    pub age: f64,
    /// For a balloon that set down: how long before this it came to rest (s), so it goes on deflating.
    pub landed: Option<f64>,
}

impl Leaving {
    pub fn step(&mut self, dt: f64, on: &[bool; 2]) {
        self.age += dt;
        let w = wind(self.b.h, on[0], 1.0);
        self.b.step(dt, 0.0, 0.0, w, on[1]);
    }

    pub fn gone(&self) -> bool {
        self.age > FADE
    }

    pub fn draw(&self, wash: &mut Brush, wax: &mut Brush, v: &View, air: [f32; 3], boil: u32) {
        let f = v.at(self.b.x, self.b.h, 1.0);
        let full = self.landed.map_or(1.0, |l| deflated(l + self.age));
        let parts = Parts::new(f, ENVELOPE as f32 * v.s * full);
        let veil = (self.age / FADE).min(1.0) as f32 * 0.95;
        balloon(wash, wax, &parts, &self.look, veil, air, 11, boil);
    }
}

/// How full a balloon that set down still is, `since` seconds after its morning ended (1 full): its crew
/// pulls the crown line and the envelope sinks onto the basket, so the end is seen in the field.
pub fn deflated(since: f64) -> f32 {
    1.0 - 0.7 * flight::smoothstep(0.2, 2.2, since) as f32
}

/// How full the next balloon is, `since` seconds after the last round ended (0 laid out, 1 full).
pub fn filled(since: f64) -> f32 {
    flight::smoothstep(FILL_FROM, FILL_FROM + FILL, since) as f32
}

/// The tether's stake in the grass (m).
fn stake() -> [f64; 2] {
    [START[0] + 4.0, 0.0]
}

/// The next balloon on its tether at the launch site, `full` (0..1) inflated, its burner at `burn`.
#[allow(clippy::too_many_arguments)] // (the brushes, the light, the look and the filling)
pub fn waiting(
    wash: &mut Brush,
    wax: &mut Brush,
    light: &mut Painter,
    v: &View,
    look: &Look,
    full: f32,
    burn: f32,
    boil: u32,
) {
    if full <= 0.0 {
        return;
    }
    let f = v.at(START[0], START[1], 1.0);
    let parts = Parts::new(f, ENVELOPE as f32 * v.s * (0.3 + 0.7 * full));
    tether(wax, v, f, 0.0, boil);
    balloon(wash, wax, &parts, look, 0.0, [1.0; 3], 7, boil);
    flame(wax, light, &parts, burn, hash(boil, 98), 1.0);
}

/// The tether from the basket to its stake; `dropped` seconds after it was let go it falls into the
/// grass.
pub fn tether(wax: &mut Brush, v: &View, basket: [f32; 2], dropped: f64, boil: u32) {
    if dropped >= DROP {
        return;
    }
    let s = stake();
    let k = (dropped / DROP) as f32;
    let foot = v.at(s[0], s[1], 1.0);
    // the loose end falls from where the basket was to the grass beyond the stake
    let lay = v.at(s[0] + 5.0, 0.0, 1.0);
    let end = [
        basket[0] + (lay[0] - basket[0]) * k,
        basket[1] + (lay[1] - basket[1]) * k * k,
    ];
    let sag = 0.6 * v.s + k * 1.5 * v.s;
    let mid = [(foot[0] + end[0]) * 0.5, (foot[1] + end[1]) * 0.5 + sag];
    let ink = [0.30, 0.22, 0.16];
    wax.crayon(
        &[foot, mid, end],
        0.8 * v.ppp,
        ink,
        0.9 - 0.4 * k,
        1800,
        boil,
    );
    wax.crayon(
        &[foot, [foot[0], foot[1] - 1.2 * v.s]],
        1.2 * v.ppp,
        ink,
        0.9,
        1801,
        boil,
    );
}

/// The pilot's reading of the next seconds: crayon dots from the basket along `ahead`, in the flier's
/// colour, fading as they go.
pub fn forecast(wax: &mut Brush, v: &View, ahead: &[[f32; 2]; FORECAST], c: [f32; 3]) {
    for (i, p) in ahead.iter().enumerate() {
        if i % 2 == 1 {
            continue;
        }
        let k = 1.0 - i as f32 / FORECAST as f32;
        let q = v.at(p[0] as f64, p[1] as f64 + RIM * 0.5, 1.0);
        let r = v.ppp * (0.7 + 0.8 * k);
        wax.disc(q, r, [c[0], c[1], c[2], 0.35 + 0.55 * k]);
    }
}
