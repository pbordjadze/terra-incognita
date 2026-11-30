//! Terra's home as the lantern draws and sounds it: the Earth's slide with its pricked lights, and the rack.

use toy_kit::Ctx;

use crate::{lantern, State, Terra};

impl Terra {
    /// The Earth with its lights (dimmed by `fade`): a lantern slide, its lights pricked through it.
    pub(crate) fn draw_atlas(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView, fade: f64) {
        self.globe.upload(&ctx.gpu);
        let chosen = self.card.map(|_| self.door);
        self.life.paint(
            &mut self.painter,
            &self.globe,
            self.t,
            ctx.ppp,
            1.0,
            self.reduce_motion,
            chosen,
        );
        let size = [ctx.width, ctx.height];
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let holes = self.lantern.holes(&ctx.gpu, size);
        self.painter
            .render(&ctx.gpu, &mut enc, holes, size, Some([0.0, 0.0, 0.0, 0.0]));
        ctx.gpu.queue.submit([enc.finish()]);
        let unix = match self.sun_from {
            Some(s) => s + self.t,
            None => toy_kit::wall_clock(),
        };
        let shine = lantern::Shine {
            t: self.t,
            open: fade,
            reduce_motion: self.reduce_motion,
            sun: lantern::sun_at(unix),
        };
        self.lantern.draw(ctx, &self.globe, &shine, target);
    }

    /// The rack's teeth as the Earth's disc turned this frame (from `held`): heard, and under a finger felt.
    pub(crate) fn rack(&mut self, ctx: &mut Ctx, held: toy_kit::Camera, dt: f64) {
        if !matches!(self.state, State::Atlas) {
            return;
        }
        let (a, b) = (held, self.globe.camera);
        let dl = ((b.lon - a.lon + 540.0).rem_euclid(360.0)) - 180.0;
        let deg = (dl * a.lat.to_radians().cos()).hypot(b.lat - a.lat);
        // under a finger, each tooth is felt too: the crank's detent (the idle turn ticks unfelt)
        if self.hall.turn(deg, dt) > 0 && !self.downs.is_empty() {
            ctx.feel(toy_kit::Haptic::Tick);
        }
    }
}
