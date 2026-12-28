//! The camera's side: the uniform for the passes, the iris on a friend's bottle, and the cels inked for a
//! drawing.

use crate::fleet::Kind;
use crate::{ink, pass, stage, Bottle};
use toy_kit::Ctx;

impl Bottle {
    pub(crate) fn uniform(&self, card: f32) -> [f32; pass::FLOATS] {
        let coast = self.sea.as_ref().map_or([0.0, 0.0, 1.0, 1.0], |s| {
            let (_, size, c0) = s.coast();
            [c0[0] as f32, c0[1] as f32, size[0] as f32, size[1] as f32]
        });
        let frame = (self.t * stage::FPS).floor();
        let d = self.drawn.unwrap_or(0);
        let k = if self.motion {
            (frame as i64 / stage::TWOS).rem_euclid(stage::CYCLE)
        } else {
            0
        };
        let m = if self.motion { 1.0 } else { 0.0 };
        stage::uniform(
            &self.view,
            coast,
            [
                (self.t % 3600.0) as f32,
                (frame % 9973.0) as f32 * m + (d % 7) as f32 * (1.0 - m),
                k as f32,
                self.view.ppp as f32,
            ],
            [
                self.card.center[0],
                self.card.center[1],
                self.card.half[0],
                self.card.half[1],
            ],
            [card, m, 3.7, 0.0],
            self.iris(),
        )
    }

    /// The iris on a friend's bottle as its track draws itself: closing round the track's head, holding on the
    /// bottle, then opening again.
    pub(crate) fn iris(&self) -> [f32; 4] {
        let Some(r) = self.reveal.filter(|_| self.told) else {
            return [0.0; 4];
        };
        let age = self.t - r;
        if !(0.0..8.0).contains(&age) {
            return [0.0; 4];
        }
        let Some(b) = self.fleet.bottles.iter().find(|b| b.kind == Kind::Friend) else {
            return [0.0; 4];
        };
        let d = b.last();
        let f = ((age - 0.4) / 3.5).clamp(0.0, 1.0);
        let j = ((d.track.len() as f64 - 1.0) * f).floor() as usize;
        let q = d.track[j.min(d.track.len().saturating_sub(1))];
        let Some(p) = self.view.px(q[0] as f64, q[1] as f64) else {
            return [0.0; 4];
        };
        let h = self.view.size[1];
        let small = 95.0 * self.view.ppp;
        let radius = if age < 1.0 {
            h - (h - small) * age
        } else if age < 6.0 {
            small
        } else {
            small + (h * 1.2 - small) * ((age - 6.0) / 2.0)
        };
        let strength = (age / 0.5).min(1.0) * (1.0 - ((age - 6.5) / 1.5).clamp(0.0, 1.0));
        [p[0] as f32, p[1] as f32, radius as f32, strength as f32]
    }

    pub(crate) fn ink_cel(&mut self, ctx: &mut Ctx, enc: &mut wgpu::CommandEncoder) {
        let open = self.open();
        let held = self
            .out
            .as_ref()
            .and_then(|o| o.from)
            .filter(|_| open > 0.5);
        let reveal = self
            .reveal
            .map_or(1.0, |r| ((self.t - r - 0.4) / 3.5).clamp(0.0, 1.0));
        let pt = &mut self.stage.painter;
        ink::sea(
            pt,
            &ink::Sea {
                view: &self.view,
                fleet: &self.fleet,
                now: self.now,
                t: self.drawn.unwrap_or(0) as f64 * stage::TWOS as f64 / stage::FPS,
                near: self.near,
                reveal: if self.told { reveal } else { 0.0 },
                held,
                ghost_age: self.t - self.ghost_t,
            },
        );
        if let Some((at, t0)) = self.splash {
            ink::splash(pt, &self.view, self.near, at, self.t - t0);
        }
        self.stage.ink(&ctx.gpu, enc, false);
        let pt = &mut self.stage.painter;
        if let Some(o) = &mut self.out {
            if open > 0.01 {
                let ppp = self.view.ppp as f32;
                // where on the sea it is, when the card leaves that in sight
                let spot = self
                    .view
                    .px(o.at.0, o.at.1)
                    .map(|p| [p[0] as f32, p[1] as f32]);
                if let Some(p) = spot.filter(|p| !self.card.inside(*p)) {
                    let w = [ink::WHITE[0], ink::WHITE[1], ink::WHITE[2], 0.8 * open];
                    pt.ring(p, 5.0 * ppp, 1.2 * ppp, 0.8, w);
                }
                let fade = ((open - 0.6) / 0.4).clamp(0.0, 1.0);
                let legs = o.note.legs.len() + 1;
                ink::note(pt, &self.card, &o.note.strokes, legs, o.inked, fade, ppp);
                ink::cork(pt, &self.card, fade, self.t);
            }
        }
        self.stage.ink(&ctx.gpu, enc, true);
    }
}
