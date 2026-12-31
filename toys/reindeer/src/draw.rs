//! Each drawing on the board, as the hand makes it: the cloth over last drawing's moving marks, then the
//! moving things chalked where they are now (the water's run, the herd, the boat, the herders); while a
//! go is chalked in, the next strokes of its scenery, and each figure stroke by stroke as it first
//! comes; and at a go's end the cloth across the whole board.

use crate::chalk::{self, Hand};
use crate::herd::At;
use crate::sim::{End, Phase, Rng, Sim, WIPE};
use crate::view::View;
use crate::water::SOUND;
use crate::{scene, Reindeer};
use toy_kit::Ctx;

/// The water's moving marks: short strokes the current carries.
pub const DASHES: usize = 130;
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

/// Seconds the hand takes to chalk a go's scenery in, and to chalk one figure in.
pub const BUILD: f64 = 2.6;
const FIGURE: f64 = 0.3;
/// A swimmer's track: where it was, a point a second, for this many seconds.
pub const TRACK: usize = 24;

/// Whether a swimmer is being carried past the landing: where it will come ashore if it swims on as
/// it is and the tide goes on carrying it, against the beach's end down-current.
pub fn carried_past(sim: &Sim, p: [f64; 2]) -> bool {
    let w = &sim.water;
    if !w.runs || w.tide == 0.0 {
        return false;
    }
    let left = ((w.far(p[0]) - p[1]) / crate::water::SWIM).max(0.0);
    let ashore = p[0] + w.tide_now() * 0.7 * left;
    (ashore - w.beach) * w.tide.signum() > w.half
}

impl Reindeer {
    /// How much of a figure the hand has chalked in, if it began at `start` seconds into the go.
    fn drawn_in(&self, start: f64) -> f64 {
        ((self.build - start) / FIGURE).clamp(0.0, 1.0)
    }

    /// Keeps only the first `f` of the marks laid since `from`: a figure part chalked.
    fn part(marks: &mut Vec<chalk::Mark>, from: usize, f: f64) {
        if f < 1.0 {
            let n = ((marks.len() - from) as f64 * f).ceil() as usize;
            marks.truncate(from + n);
        }
    }

    /// The water running: each mark as long as the current is quick there, with its hook downstream.
    fn water_marks(&mut self, h: &mut Hand) {
        let sim = &self.sim;
        let v = &self.view;
        let top = crate::water::TIDE_MAX * 0.3;
        for (i, p) in self.dashes.iter().enumerate() {
            if self.build < 0.3 + 0.012 * i as f64 {
                break;
            }
            let c = sim.water.current(*p, sim.clock);
            let u = (c[0].abs() / top).min(1.0);
            let way = if c[0] < 0.0 { -1.0 } else { 1.0 };
            let a = v.px(*p);
            let len = (5.0 + 26.0 * u) * v.ppp;
            let b = [a[0] + way * len, a[1]];
            let k = 0.28 + 0.4 * u;
            h.line(a, b, 0.55 + 0.25 * u, k);
            if u > 0.12 {
                // the hook: the stroke flicked back where it ends, as a sketch draws water running
                let hook = (2.0 + 4.0 * u) * v.ppp;
                h.line(b, [b[0] - way * hook, b[1] - 0.8 * hook], 0.5, k * 0.9);
            }
        }
    }

    /// The tracks behind swimmers the tide is carrying past the landing: dotted, as a sketch shows a
    /// way taken. At a go lost to the tide, every swept one's whole track.
    fn track_marks(&self, h: &mut Hand) {
        let sim = &self.sim;
        let swept_end = matches!(sim.phase, Phase::Over(End::Swept, _));
        for (d, t) in sim.herd.iter().zip(&self.tracks) {
            let show = (d.at == At::Water && carried_past(sim, d.p)) || (swept_end && d.swept);
            if !show {
                continue;
            }
            for (j, p) in t.iter().enumerate() {
                let age = (self.track_n + TRACK - j) % TRACK;
                if p[0].is_finite() && age % 2 == 1 && (swept_end || age < 14) {
                    h.dot(self.view.px(*p), 0.6, 0.45);
                }
            }
        }
    }

    /// A go's ending, as a lightning sketch ends: one large drawing chalked stroke by stroke in the
    /// space the cloth has cleared above the landing (`flourish.rs`).
    fn flourish(&self, h: &mut Hand) {
        let Phase::Over(end, t) = self.sim.phase else {
            return;
        };
        let from = h.marks.len();
        crate::flourish::ending(h, &self.view, &self.sim.water, end);
        Self::part(h.marks, from, ((t - 0.5) / 2.4).clamp(0.0, 1.0));
    }

    /// The sea mark (the clock), the finger's ripples and the boat's course to it.
    fn clock_marks(&self, h: &mut Hand) {
        let from = h.marks.len();
        crate::clock::stake(h, &self.view, &self.sim);
        Self::part(h.marks, from, self.drawn_in(0.25));
        if let Some((at, c)) = self.touch {
            crate::clock::touch(h, &self.view, c, self.t - at);
        }
        if self.sim.playing() && self.finger.as_ref().is_some_and(|f| f.steering) {
            crate::clock::course(h, &self.view, self.sim.boat.p, self.sim.boat.target);
        }
    }

    /// The moving marks of this drawing.
    fn live_marks(&mut self) {
        let mut live = std::mem::take(&mut self.live);
        live.clear();
        if matches!(self.sim.phase, Phase::Wipe(_)) {
            self.live = live;
            return;
        }
        let mut h = Hand {
            marks: &mut live,
            rng: Rng::new(self.drawing as u64 ^ 0xC4A1),
            r: (1.15 * self.ppp) as f32,
        };
        self.water_marks(&mut h);
        self.clock_marks(&mut h);
        self.track_marks(&mut h);
        self.flourish(&mut h);
        let sim = &self.sim;
        let v = &self.view;
        for (k, p) in sim.herders.iter().enumerate() {
            let from = h.marks.len();
            chalk::herder(&mut h, v, *p, sim.clock * 0.6 + k as f64 * 0.5);
            Self::part(h.marks, from, self.drawn_in(0.15 + 0.1 * k as f64));
        }
        // far ones first, so the near ones are drawn over them
        let mut order: Vec<usize> = (0..sim.herd.len()).collect();
        order.sort_by(|&a, &b| sim.herd[b].p[1].total_cmp(&sim.herd[a].p[1]));
        let pose = chalk::BoatPose {
            p: sim.boat.p,
            bow: sim.boat.bow,
            lead: (sim.herd[0].at == At::Water).then_some(sim.herd[0].p),
            bell: sim.bell,
            cheer: matches!(sim.phase, Phase::Over(End::Across, _)),
            bowed: matches!(sim.phase, Phase::Over(End::Swept | End::Milled, _)),
        };
        let boat_in = self.drawn_in(0.2);
        let mut boat_drawn = false;
        for i in order {
            let d = &sim.herd[i];
            if !boat_drawn && d.p[1] < sim.boat.p[1] {
                let from = h.marks.len();
                chalk::boat(&mut h, v, &pose);
                Self::part(h.marks, from, boat_in);
                boat_drawn = true;
            }
            let from = h.marks.len();
            chalk::deer(&mut h, v, d, true);
            Self::part(h.marks, from, self.drawn_in(0.35 + 0.05 * i as f64));
        }
        if !boat_drawn {
            let from = h.marks.len();
            chalk::boat(&mut h, v, &pose);
            Self::part(h.marks, from, boat_in);
        }
        self.live = live;
    }

    /// Samples each swimmer's place once a second of the go, for the tracks.
    pub(crate) fn keep_tracks(&mut self) {
        let sim = &self.sim;
        if self.track_go != Some(sim.go) || self.tracks.len() != sim.herd.len() {
            self.track_go = Some(sim.go);
            self.tracks.clear();
            self.tracks.resize(sim.herd.len(), [[f64::NAN; 2]; TRACK]);
            self.track_n = 0;
            self.track_at = sim.t;
        }
        if sim.t - self.track_at < 1.0 && sim.t >= self.track_at {
            return;
        }
        self.track_at = sim.t;
        let n = self.track_n % TRACK;
        for (d, t) in sim.herd.iter().zip(self.tracks.iter_mut()) {
            t[n] = if d.at == At::Water {
                d.p
            } else {
                t[(n + TRACK - 1) % TRACK]
            };
        }
        self.track_n = n + 1;
    }

    /// The cloth's strokes across the board, from `a` to `b` of the way (0..1): rows back and forth.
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
                [w * f, (r + 0.5) * band + (f * 9.0).sin() * band * 0.15]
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

    /// The scenery onto the board layer, as far as the hand has got.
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
                self.sim.wins,
                r,
            );
            self.sketched = Some(self.sim.go);
            self.shown = 0;
        }
        if self.whole {
            self.board.clear(enc);
            self.smear.clear(enc);
            self.shown = 0;
            self.whole = false;
        }
        let due = match self.sim.phase {
            Phase::Wipe(_) => self.shown,
            _ => ((self.build / BUILD).min(1.0).powf(0.8) * self.scenery.len() as f64) as usize,
        }
        .min(self.scenery.len());
        if due > self.shown {
            chalk::chalk(&mut self.painter, &self.scenery[self.shown..due]);
            self.shown = due;
        }
        if !self.painter.is_empty() {
            self.painter
                .render(&ctx.gpu, enc, &self.board.view, self.size, None);
        }
    }

    /// At a go's end the cloth clears a space above the landing for the ending's drawing.
    fn clear_patch(&mut self, enc: &mut wgpu::CommandEncoder, ctx: &Ctx) {
        let Phase::Over(_, t) = self.sim.phase else {
            self.cleared = 0.0;
            return;
        };
        let u = (t / 0.5).min(1.0);
        if u > self.cleared {
            let strokes = crate::flourish::clearing(&self.view, &self.sim.water, self.cleared, u);
            for layer in [&self.board, &self.smear] {
                chalk::wipe(&mut self.painter, &strokes, 0.06);
                self.painter
                    .render(&ctx.gpu, enc, &layer.view, self.size, None);
            }
            self.cleared = u;
        }
    }

    pub(crate) fn draw_board(&mut self, ctx: &mut Ctx) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        // at a go's end, the cloth over everything (both layers)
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
        self.clear_patch(&mut enc, ctx);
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
