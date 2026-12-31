//! The camera's side: the uniform for the passes, the close view of a friend's bottle and then its track, the
//! bottle waiting off Hatteras, and the cels inked for a drawing.

use crate::{
    closeup, ink, letters, pass, pen, stage, Bottle, CLOSE, HATTERAS_TAP, HOLD, OUT, TRACK,
};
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
            self.iris().map_or([0.0; 4], |(c, r)| [c[0], c[1], r, 1.0]),
            [
                if self.close_age().is_some() { 1.0 } else { 0.0 },
                self.frame.horizon,
                0.0,
                0.0,
            ],
            [
                self.view.focus[0] as f32,
                self.view.focus[1] as f32,
                self.view.zoom as f32,
                0.0,
            ],
        )
    }

    /// The film's time of the drawing being shown (seconds): what moves on the stand moves a drawing at a time.
    fn drawing_t(&self) -> f64 {
        self.drawn.unwrap_or(0) as f64
            * if self.motion {
                stage::TWOS as f64 / stage::FPS
            } else {
                1.0
            }
    }

    /// How long since a friend's bottle was found, once its drift is worked out.
    fn found_age(&self) -> Option<f64> {
        let r = self.reveal.filter(|_| self.told)?;
        Some(self.drawing_t().max(r) - r)
    }

    /// The iris: its centre and radius (pixels), while it opens on the close view, closes down on the bottle,
    /// and opens again on the chart.
    fn iris(&self) -> Option<([f32; 2], f32)> {
        if !self.motion {
            return None;
        }
        let a = self.found_age()?;
        let (w, h) = (self.view.size[0] as f32, self.view.size[1] as f32);
        let most = w.hypot(h);
        let ease = |x: f64| {
            let x = x.clamp(0.0, 1.0) as f32;
            x * x * (3.0 - 2.0 * x)
        };
        if a < CLOSE {
            let d = self.drawn.unwrap_or(0).rem_euclid(stage::CYCLE) as f32;
            let (p, _) = closeup::riding(&self.frame, d);
            let r = ease(a / 0.8).min(ease((CLOSE - a) / 0.7));
            (r < 0.999).then_some((p, most * r))
        } else {
            let r = ease((a - CLOSE) / 0.8);
            (r < 0.999).then_some(([w * 0.5, h * 0.5], most * 0.6 * r))
        }
    }

    /// How near the camera is to the found bottle's journey (0: the whole sea, 1: framed on it).
    fn chart_near(&self) -> f64 {
        match self.found_age() {
            Some(a) if self.framing.is_some() => {
                let x = ((a - CLOSE - TRACK - HOLD) / OUT).clamp(0.0, 1.0);
                1.0 - x * x * (3.0 - 2.0 * x)
            }
            _ => 0.0,
        }
    }

    /// The stand's camera trucked in on the found bottle's journey, and back out.
    pub(crate) fn frame_chart(&mut self) {
        let k = self.chart_near();
        let c = [self.view.size[0] * 0.5, self.view.size[1] * 0.5];
        let (f, z) = self.framing.unwrap_or((c, 1.0));
        let focus = [c[0] + (f[0] - c[0]) * k, c[1] + (f[1] - c[1]) * k];
        let zoom = 1.0 + (z - 1.0) * k;
        if (zoom - self.view.zoom).abs() > 1e-9 || focus != self.view.focus {
            self.view.truck(focus, zoom);
            self.dirty = true;
        }
    }

    /// The found bottle's label lettered beside it on the chart, stroke by stroke, once its track has drawn.
    fn letter(&mut self, strength: f32) {
        let Some(a) = self.found_age() else {
            return;
        };
        let Some(b) = self
            .fleet
            .bottles
            .iter()
            .find(|b| b.kind == crate::fleet::Kind::Friend)
        else {
            return;
        };
        let (lon, lat) = b.at(self.now);
        let Some(p) = self.view.px(lon, lat) else {
            return;
        };
        let ppp = self.view.ppp as f32;
        let len = ink::size_at(&self.view, self.near, lon, lat);
        let high = 17.0 * ppp;
        let w = self.view.size[0] as f32;
        let wide = letters::width(&self.label[0]).max(letters::width(&self.label[1])) * high;
        let gap = len * 2.3;
        let right = (p[0] as f32) < w * 0.55;
        let x = if right {
            p[0] as f32 + gap
        } else {
            p[0] as f32 - gap - wide
        };
        let x = x.clamp(8.0 * ppp, (w - wide - 8.0 * ppp).max(8.0 * ppp));
        let y = p[1] as f32 - len * 0.2 - high * 1.1;
        let ink = [ink::BLACK[0], ink::BLACK[1], ink::BLACK[2], 0.9 * strength];
        let pt = &mut self.stage.painter;
        let d = self.drawn.unwrap_or(0).rem_euclid(4) as u32;
        let all = letters::write(pt, &self.label[0], [x, y], high, ink, 0.0, d)
            + letters::write(pt, &self.label[1], [x, y], high, ink, 0.0, d);
        let upto = ((a - CLOSE - TRACK - 0.3) / 1.6).clamp(0.0, 1.0) as f32 * all as f32;
        let first = letters::write(pt, &self.label[0], [x, y], high, ink, upto, d) as f32;
        letters::write(
            pt,
            &self.label[1],
            [x, y + high * 1.45],
            high,
            ink,
            upto - first,
            d,
        );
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
                .is_some_and(|r| self.t - r < CLOSE + TRACK + HOLD + OUT);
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
        let ringed = self.found_age().map_or(0.0, |a| {
            ((a - CLOSE - TRACK) / 0.4).clamp(0.0, 1.0) * self.chart_near()
        }) as f32;
        let drawing = self.drawn.unwrap_or(0).rem_euclid(stage::CYCLE) as f32;
        if let Some(age) = self.close_age() {
            let rise = ((age - 0.3) / 1.6).clamp(0.0, 1.0) as f32;
            let marks = self
                .fleet
                .bottles
                .iter()
                .find(|b| b.kind == crate::fleet::Kind::Friend)
                .map_or(&[][..], |b| &b.note.strokes[..]);
            let pt = &mut self.stage.painter;
            closeup::draw(pt, &self.frame, drawing, rise, self.view.ppp as f32, marks);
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
        if ringed > 0.01 {
            self.letter(ringed);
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
                let d = self.drawn.unwrap_or(0).rem_euclid(4) as u32;
                pen::note(pt, &self.card, &o.note.strokes, legs, o.inked, fade, d);
                pen::cork(pt, &self.card, fade, self.t, d);
            }
        }
        self.stage.ink(&ctx.gpu, enc, true);
    }
}
