//! Each drawing on the board, as the hand makes it: the cloth over last drawing's moving marks, then the
//! moving things chalked where they are now (the water's run, the herd, the boat, the herders); while a
//! go is chalked in, the next strokes of its scenery; after a herd is brought over, its tally stroke;
//! and at a go's end the cloth across the whole board but the tally.

use crate::chalk::{self, Hand};
use crate::herd::At;
use crate::sim::{Phase, Rng, Sim, SKETCH, WIPE};
use crate::view::View;
use crate::water::SOUND;
use crate::{scene, Reindeer};
use toy_kit::Ctx;

/// The water's moving marks: short strokes the current carries.
pub const DASHES: usize = 90;
/// How much of a wiped mark's chalk the cloth leaves.
const GHOST: f32 = 0.13;

fn dash_at(rng: &mut Rng, sim: &Sim, v: &View) -> [f64; 2] {
    let y = 14.0 + (SOUND - 24.0) * rng.unit();
    let [x0, x1] = v.span(y, 20.0);
    let x = x0 + (x1 - x0) * rng.unit();
    [x, y.clamp(sim.water.near(x) + 8.0, sim.water.far(x) - 8.0)]
}

pub fn seed_dashes(d: &mut Vec<[f64; 2]>, sim: &Sim, v: &View) {
    d.clear();
    let mut rng = Rng::new(sim.seed ^ u64::from(sim.go));
    for _ in 0..DASHES {
        d.push(dash_at(&mut rng, sim, v));
    }
}

/// The water's marks carried on: those swept off the board come back in at the other side.
pub fn move_dashes(d: &mut [[f64; 2]], sim: &Sim, v: &View, dt: f64) {
    let mut rng = Rng::new((sim.clock * 1000.0) as u64 ^ 0xDA5);
    for p in d.iter_mut() {
        let c = sim.water.current(*p, sim.clock);
        p[0] += (c[0] + sim.water.wind_now(sim.clock) * 0.2) * dt;
        let [x0, x1] = v.span(p[1], 30.0);
        if p[0] > x1 || p[0] < x0 || !p[0].is_finite() {
            *p = dash_at(&mut rng, sim, v);
            p[0] = if c[0] >= 0.0 { x0 + 1.0 } else { x1 - 1.0 };
        }
    }
}

impl Reindeer {
    /// The moving marks of this drawing.
    fn live_marks(&mut self) {
        self.live.clear();
        let sim = &self.sim;
        let v = &self.view;
        let mut h = Hand {
            marks: &mut self.live,
            rng: Rng::new(self.drawing as u64 ^ 0xC4A1),
            r: (1.15 * self.ppp) as f32,
        };
        let sketching = match sim.phase {
            Phase::Sketch(s) => Some(s / SKETCH),
            _ => None,
        };
        if matches!(sim.phase, Phase::Wipe(_)) {
            return;
        }
        // the water running: each mark as long as the current is quick there
        for p in &self.dashes {
            let c = sim.water.current(*p, sim.clock);
            let len = 5.0 + c[0].abs() * 0.9;
            let a = v.px(*p);
            let b = v.px([p[0] + len * c[0].signum().max(-1.0) + 0.01, p[1]]);
            let k = 0.3 + (c[0].abs() / 25.0).min(0.4);
            h.line(a, b, 0.55, k);
        }
        if sketching.is_some_and(|u| u < 0.65) {
            return;
        }
        for (k, p) in sim.herders.iter().enumerate() {
            chalk::herder(&mut h, v, *p, sim.clock * 0.6 + k as f64 * 0.5);
        }
        // far ones first, so the near ones are drawn over them
        let mut order: Vec<usize> = (0..sim.herd.len()).collect();
        order.sort_by(|&a, &b| sim.herd[b].p[1].total_cmp(&sim.herd[a].p[1]));
        let lead = (sim.herd[0].at == At::Water).then_some(sim.herd[0].p);
        let mut boat_drawn = false;
        for i in order {
            let d = &sim.herd[i];
            if !boat_drawn && d.p[1] < sim.boat.p[1] {
                chalk::boat(&mut h, v, sim.boat.p, sim.boat.face, lead, sim.bell);
                boat_drawn = true;
            }
            chalk::deer(&mut h, v, d, true);
        }
        if !boat_drawn {
            chalk::boat(&mut h, v, sim.boat.p, sim.boat.face, lead, sim.bell);
        }
    }

    /// The cloth's strokes across the board, from `a` to `b` of the way (0..1): rows back and forth,
    /// the tally's corner left alone.
    fn cloth(&self, a: f64, b: f64) -> Vec<chalk::Mark> {
        let rows = 7.0;
        let (w, hgt) = (self.view.size[0], self.view.size[1]);
        let band = hgt / rows;
        let mut out = Vec::new();
        let steps = 24;
        for i in 0..steps {
            let u0 = a + (b - a) * i as f64 / steps as f64;
            let u1 = a + (b - a) * (i + 1) as f64 / steps as f64;
            let pt = |u: f64| {
                let r = (u * rows).floor().min(rows - 1.0);
                let f = u * rows - r;
                let f = if r as i64 % 2 == 0 { f } else { 1.0 - f };
                let skip = if r == 0.0 { 230.0 * self.ppp } else { 0.0 };
                [
                    skip + (w - skip) * f,
                    (r + 0.5) * band + (f * 9.0).sin() * band * 0.15,
                ]
            };
            let (p, q) = (pt(u0), pt(u1));
            if (p[1] - q[1]).abs() > band * 0.5 {
                continue;
            }
            out.push(chalk::Mark {
                a: [p[0] as f32, p[1] as f32],
                b: [q[0] as f32, q[1] as f32],
                r: (band * 0.62) as f32,
                k: 0.0,
            });
        }
        out
    }

    /// The scenery and the tally onto the board layer, as far as they are due.
    fn board_marks(&mut self, enc: &mut wgpu::CommandEncoder, ctx: &Ctx) {
        let r = self.chalk_r();
        if self.sketched != Some(self.sim.go) {
            if self.sketched.is_some() && self.wiped < 1.0 {
                // the cloth's wipe went unseen (no drawing was asked for while it ran): finish it first
                let strokes = self.cloth(self.wiped, 1.0);
                for layer in [&self.board, &self.smear] {
                    chalk::wipe(&mut self.painter, &strokes, 0.1);
                    self.painter
                        .render(&ctx.gpu, enc, &layer.view, self.size, None);
                }
            }
            self.wiped = 0.0;
            self.scenery = scene::scenery(
                &self.view,
                &self.sim.water,
                self.sim.seed ^ u64::from(self.sim.go),
                r,
            );
            self.sketched = Some(self.sim.go);
            self.shown = 0;
        }
        if self.whole {
            self.board.clear(enc);
            self.smear.clear(enc);
            self.shown = 0;
            self.tallied = 0;
            self.whole = false;
        }
        let due = match self.sim.phase {
            Phase::Sketch(s) => ((s / SKETCH).powf(0.8) * self.scenery.len() as f64) as usize,
            Phase::Wipe(_) => self.shown,
            _ => self.scenery.len(),
        }
        .min(self.scenery.len());
        if due > self.shown {
            chalk::chalk(&mut self.painter, &self.scenery[self.shown..due]);
            self.shown = due;
        }
        if self.sim.wins != self.tallied {
            let marks = scene::tally(&self.view, self.sim.wins, r);
            let before = scene::tally(&self.view, self.tallied.min(self.sim.wins), r).len();
            chalk::chalk(&mut self.painter, &marks[before.min(marks.len())..]);
            self.tallied = self.sim.wins;
        }
        if !self.painter.is_empty() {
            self.painter
                .render(&ctx.gpu, enc, &self.board.view, self.size, None);
        }
    }

    pub(crate) fn draw_board(&mut self, ctx: &mut Ctx) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        // at a go's end, the cloth over everything (both layers) but the tally
        if let Phase::Wipe(s) = self.sim.phase {
            let u = (s / WIPE).min(1.0);
            if u > self.wiped {
                let strokes = self.cloth(self.wiped, u);
                for layer in [&self.board, &self.smear] {
                    chalk::wipe(&mut self.painter, &strokes, 0.1);
                    self.painter
                        .render(&ctx.gpu, &mut enc, &layer.view, self.size, None);
                }
                self.wiped = u;
            }
        } else if matches!(self.sim.phase, Phase::Play | Phase::Over(..))
            && self.sketched == Some(self.sim.go)
        {
            self.wiped = 0.0;
        }
        self.board_marks(&mut enc, ctx);
        // the moving things: the cloth over their last drawing, then chalked anew
        self.live_marks();
        chalk::wipe(&mut self.painter, &self.last, GHOST);
        chalk::chalk(&mut self.painter, &self.live);
        self.painter
            .render(&ctx.gpu, &mut enc, &self.smear.view, self.size, None);
        std::mem::swap(&mut self.last, &mut self.live);
        ctx.gpu.queue.submit([enc.finish()]);
    }
}
