//! The Earth mark: Terra's way back from a toy, bottom left as the toy's own mark is bottom right (toy-kit
//! info.rs). Where the frame draws its own back button (`Ctx::native_chrome`), it is the frame's and this is
//! neither drawn nor touched.

use toy_kit::{Ctx, Phase, PointerEvent};

use crate::{State, Terra};

impl Terra {
    /// The Earth mark (a small globe: its rim, a meridian, the equator), on the marks' dark ground.
    pub(crate) fn draw_earth_mark(&mut self, ctx: &Ctx, target: &wgpu::TextureView, alpha: f32) {
        let k = ctx.ppp as f32;
        let s = earth_spot(ctx.points());
        let c = [s[0] as f32 * k, s[1] as f32 * k];
        let k = k * toy_kit::info::Info::mark_scale(ctx.points()) as f32;
        let lit = 0.62 * alpha;
        let p = &mut self.painter;
        p.disc(c, 9.5 * k, 3.0 * k, [0.0, 0.0, 0.0, 0.42 * alpha]);
        p.ring(c, 7.5 * k, 1.1 * k, 0.7, [1.0, 1.0, 1.0, lit]);
        p.line(
            [c[0] - 6.9 * k, c[1]],
            [c[0] + 6.9 * k, c[1]],
            0.5 * k,
            0.7,
            [1.0, 1.0, 1.0, lit],
        );
        // the meridian: an ellipse's two halves, drawn as short strokes
        let n = 14;
        let mut prev: Option<[f32; 2]> = None;
        for i in 0..=n {
            let a = std::f32::consts::PI * (i as f32 / n as f32 - 0.5);
            let q = [c[0] + a.cos() * 3.4 * k, c[1] + a.sin() * 7.2 * k];
            if let Some(pp) = prev {
                p.line(pp, q, 0.5 * k, 0.7, [1.0, 1.0, 1.0, lit]);
            }
            prev = Some(q);
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// Inside: the Earth mark's finger (true if it was the mark's); lifted on it, the toy goes back into its card.
    pub(crate) fn earth_mark_pointer(&mut self, ctx: &mut Ctx, e: &PointerEvent) -> bool {
        let s = earth_spot(ctx.points());
        let m = toy_kit::info::Info::mark_scale(ctx.points());
        let near = |k: f64| (e.x - s[0]).hypot(e.y - s[1]) < EARTH_REACH * m * k;
        if e.phase == Phase::Down && self.earth_finger.is_none() && near(1.0) {
            self.earth_finger = Some(e.id);
            return true;
        }
        if self.earth_finger != Some(e.id) {
            return false;
        }
        if matches!(e.phase, Phase::Up | Phase::Cancel) {
            self.earth_finger = None;
            if e.phase == Phase::Up && near(1.5) && matches!(self.state, State::Inside) {
                self.leave(ctx, e.t);
            }
        }
        true
    }

    /// Whether this finger ends a pinch that took a globe toy out past its whole Earth (as the kit's
    /// hand's own over-pinch would fly it Home): pinched to below the whole Earth (zoom 0.8), it goes back
    /// into its card.
    pub(crate) fn pinched_out(&mut self, e: &PointerEvent) -> bool {
        let spread = |f: &std::collections::HashMap<u64, [f64; 2]>| -> Option<f64> {
            let v: Vec<&[f64; 2]> = f.values().collect();
            (v.len() == 2).then(|| (v[0][0] - v[1][0]).hypot(v[0][1] - v[1][1]).max(1.0))
        };
        match e.phase {
            Phase::Down => {
                self.inside_fingers.insert(e.id, [e.x, e.y]);
                self.pinch = match (
                    spread(&self.inside_fingers),
                    self.room.as_ref().and_then(|r| r.camera()),
                ) {
                    (Some(d), Some(cam)) => Some((d, cam.zoom)),
                    _ => None,
                };
                false
            }
            Phase::Move => {
                if let Some(f) = self.inside_fingers.get_mut(&e.id) {
                    *f = [e.x, e.y];
                }
                false
            }
            Phase::Up | Phase::Cancel => {
                let out = match (self.pinch, spread(&self.inside_fingers)) {
                    // pinched in, ending at (or toward) the toy's whole Earth: its own hand stops a pinch at its
                    // least zoom, so the toy's camera is asked too, not only the fingers' spread
                    (Some((d0, z0)), Some(d)) => {
                        let now = self
                            .room
                            .as_ref()
                            .and_then(|r| r.camera())
                            .map_or(z0, |c| c.zoom);
                        e.phase == Phase::Up
                            && d / d0 < 0.85
                            && (z0 * d / d0 < 0.8
                                || now < 1.15
                                || (d / d0 < 0.65 && now > z0 * 0.85))
                    }
                    _ => false,
                };
                self.inside_fingers.remove(&e.id);
                self.pinch = None;
                out
            }
        }
    }
}

/// The Earth mark: bottom left, as the toy's own mark is bottom right (toy-kit info.rs).
pub(crate) fn earth_spot(points: [f64; 2]) -> [f64; 2] {
    let m = toy_kit::info::Info::mark_scale(points);
    [26.0 * m, points[1] - 34.0 * m]
}
pub(crate) const EARTH_REACH: f64 = 24.0;
