//! One drawing, laid back to front as a painter lays a cel, from one of the camera's two places: at the
//! foot of the dune looking out to sea (the sky and crescent, the sea and its surf, the sand down to the
//! wash) or at the water's edge turned round to the land (the sky over it, the sand up to the dune, the dune,
//! its thicket and palms, the village). The hatchlings, their nests, tracks and fill moments and the
//! torch's pool are the same in both.

use crate::beach::{Beach, Camera, Surf};
use crate::figures::{self, Fill, Light};
use crate::hatch::Hatchery;
use crate::land::{self, Land};
use crate::scene::{self, Pen, Rows};

/// A place for the camera: its pinhole and the sand's rows of strokes as seen from it.
pub struct View {
    pub cam: Camera,
    pub rows: Rows,
}

impl View {
    pub fn new(cam: Camera, ppp: f32) -> View {
        View {
            rows: Rows::new(&cam, ppp),
            cam,
        }
    }
}

/// Everything a drawing shows, at one moment.
pub struct World<'a> {
    pub beach: &'a Beach,
    pub surf: &'a Surf,
    pub hy: &'a Hatchery,
    pub fills: &'a [Fill],
    pub light: Light,
    pub land: Land,
    pub t: f64,
}

/// Lays one drawing's strokes as seen from `view`.
pub fn paint(pen: &mut Pen, view: &View, w: &World, order: &mut Vec<(f32, usize)>) {
    let cam = &view.cam;
    let moon = scene::moon_at(cam);
    scene::sky(pen, cam, moon);
    scene::stars(pen, cam);
    if let Some((m, r)) = moon {
        scene::crescent(pen, m, r);
    }
    scene::sea(pen, cam, &view.rows, moon.map(|m| m.0));
    scene::bores(pen, cam, w.surf, w.t);
    figures::sand(pen, cam, &view.rows, w.surf, w.t, &w.light);
    land::paint(pen, cam, &w.land);
    // the figures keep their shapes through a turn; only the ground and sky are dragged by it
    let smear = std::mem::replace(&mut pen.smear, 0.0);
    figures::lights(pen, cam, &w.light);
    figures::nests(pen, cam, w.hy);
    figures::tracks(pen, cam, w.hy);
    figures::fills(pen, cam, w.fills, w.t);
    figures::hatchlings(pen, cam, w.hy, &w.beach.lamps, order);
    figures::glare(pen, cam, w.light.windows);
    figures::creepers(pen, cam, w.land.dune > 0.5);
    pen.smear = smear;
}
