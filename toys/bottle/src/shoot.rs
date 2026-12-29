//! The camera's side: the uniform for the passes, the close view of a friend's bottle and then its track, the
//! bottle waiting off Hatteras, and the cels inked for a drawing.

use crate::{closeup, ink, pass, pen, stage, Bottle, CLOSE, HATTERAS_TAP, TRACK};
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
            self.frame.uniform(),
            [
                if self.close_age().is_some() { 1.0 } else { 0.0 },
                self.frame.horizon,
                0.0,
                0.0,
            ],
        )
    }

    /// How long the close view of a friend's bottle has been up, while it is.
    pub(crate) fn close_age(&self) -> Option<f64> {
        let r = self.reveal.filter(|_| self.told)?;
        let age = self.t - r;
        (0.0..CLOSE).contains(&age).then_some(age)
    }

    /// How far a friend's bottle's track has drawn itself (0..1), after the close view.
    pub(crate) fn track_drawn(&self) -> f64 {
        match self.reveal {
            Some(r) if self.told => ((self.t - r - CLOSE) / TRACK).clamp(0.0, 1.0),
            Some(_) => 0.0,
            None => 1.0,
        }
    }

    /// The bottle waiting off Hatteras, when nothing else is happening to it.
    fn waiting(&self) -> Option<[f64; 2]> {
        let busy = self.out.is_some()
            || self.sea.is_none()
            || self.splash.is_some_and(|(_, t0)| self.t - t0 < 2.5)
            || self
                .reveal
                .is_some_and(|r| self.t - r < CLOSE + TRACK + 10.0);
        if busy {
            return None;
        }
        self.open_sea(HATTERAS_TAP.0, HATTERAS_TAP.1)
    }

    pub(crate) fn ink_cel(&mut self, ctx: &mut Ctx, enc: &mut wgpu::CommandEncoder) {
        let open = self.open();
        let held = self
            .out
            .as_ref()
            .and_then(|o| o.from)
            .filter(|_| open > 0.5);
        let reveal = self.track_drawn();
        let waiting = self.waiting();
        let ringed = self.reveal.map_or(0.0, |r| {
            let age = self.t - r - CLOSE - TRACK;
            (age / 0.4).clamp(0.0, 1.0) * (1.0 - ((age - 8.0) / 2.0).clamp(0.0, 1.0))
        }) as f32;
        let drawing = self.drawn.unwrap_or(0).rem_euclid(stage::CYCLE) as f32;
        if let Some(age) = self.close_age() {
            let rise = ((age - 0.3) / 1.6).clamp(0.0, 1.0) as f32;
            let pt = &mut self.stage.painter;
            closeup::draw(pt, &self.frame, drawing, rise, self.view.ppp as f32);
            self.stage.ink(&ctx.gpu, enc, false);
            self.stage.ink(&ctx.gpu, enc, true);
            return;
        }
        let pt = &mut self.stage.painter;
        ink::sea(
            pt,
            &ink::Sea {
                view: &self.view,
                fleet: &self.fleet,
                now: self.now,
                t: self.drawn.unwrap_or(0) as f64 * stage::TWOS as f64 / stage::FPS,
                near: self.near,
                reveal,
                held,
                ghost_age: self.t - self.ghost_t,
                waiting,
                ringed,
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
                    let w = [ink::BLACK[0], ink::BLACK[1], ink::BLACK[2], 0.8 * open];
                    pt.ring(p, 5.0 * ppp, 1.0 * ppp, 0.8, w);
                }
                let fade = ((open - 0.6) / 0.4).clamp(0.0, 1.0);
                let legs = o.note.legs.len() + 1;
                pen::note(pt, &self.card, &o.note.strokes, legs, o.inked, fade, ppp);
                pen::cork(pt, &self.card, fade, self.t);
            }
        }
        self.stage.ink(&ctx.gpu, enc, true);
    }
}
