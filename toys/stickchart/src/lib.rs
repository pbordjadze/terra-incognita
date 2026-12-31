//! Stick Chart (a working title): the trade swell of the Marshall Islands meeting the atolls. It slows on
//! each atoll's shallow sides and bends round it, and its two arms cross in the island's lee, the confused
//! sea the navigators call *nit in kōt*; on the weather side the swell thrown back heaps the incoming one
//! up. Marshallese navigators feel these in a canoe's motion and teach them with frames of sticks for
//! swells and shells for islands. Here a finger sets a shell down in the water and the swell bends round
//! it; a drag on the water turns the swell.
//!
//! It is filmed as the Physical Science Study Committee filmed its waves (Educational Services Inc.,
//! 1959–61): a ripple tank under a point lamp, the waves' shadows and bright lines thrown on white paper
//! below and photographed from above in black and white. The water is a real wave simulation (`tank.rs`),
//! the lamp's light really refracted through it onto the paper (`lamp.rs`, `lamp.wgsl`), the camera's
//! grain and weave on top (`screen.wgsl`), the rays drawn on in white dots as the films drew theirs
//! (`chart.rs`). The sound is the lab's: the water lapping at the shells, the generator, and quiet
//! oscillators on probes behind the shells (`sound.rs`).

pub mod chart;
pub mod lamp;
pub mod sound;
pub mod tank;
pub mod turn;

use tank::{Tank, LAMBDA, MARGIN};
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Majuro, Marshall Islands (lon, lat).
pub const PLACE: (f64, f64) = (171.38, 7.09);

/// Film frames a second.
const FPS: f64 = 24.0;
/// Seconds of swell run before the first frame, so it opens already bent round the islands.
const AHEAD: f32 = 26.0;
/// Steps of warming in one slice.
const SLICE: u32 = 16;
/// The share of a frame's update (s) a turn's new swell may be run in for, the tank's own steps counted.
const TURN_SPEND: f64 = 0.0015;
/// How far under the water the paper lies, in the lamp's bend (cells).
const FALL: f32 = 4.2;

/// A finger: where it came down (points), when, on which shell if any, and whether it has moved.
struct Hold {
    id: u64,
    from: [f64; 2],
    at: f64,
    shell: Option<usize>,
    moved: bool,
    /// the shell's middle when taken
    grab: [f32; 2],
}

pub struct StickChart {
    tank: Tank,
    lamp: lamp::Lamp,
    chart: chart::Chart,
    turn: turn::Turn,
    painter: Painter,
    sound: sound::Sound,
    size: [u32; 2],
    ppp: f64,
    /// points a grid cell
    cell_pt: f64,
    still: bool,
    t: f64,
    exposed: Option<i64>,
    frame: i64,
    hold: Option<Hold>,
    warm_left: u32,
    stroke: i64,
    rng: u64,
    /// when the rays next run round a shell of their own accord (s; once the last have gone), and which
    rays_at: Option<f64>,
    rays_turn: usize,
    /// the wash of a shell dragged through the water (0..1, dying away)
    wash: f32,
}

/// The grid for a screen of `pts` points: about 2.5 points a cell, at most some 80,000 cells.
fn grid_for(pts: [f64; 2]) -> ([usize; 2], f64) {
    let w = pts[0].max(1.0);
    let h = pts[1].max(1.0);
    let mut vw = (w / 2.5).round().clamp(60.0, 260.0);
    let mut vh = (vw * h / w).round().clamp(40.0, 600.0);
    while vw * vh > 80_000.0 {
        vw *= 0.95;
        vh *= 0.95;
    }
    let vw = vw.round().max(8.0);
    let vh = vh.round().max(8.0);
    ([vw as usize + 2 * MARGIN, vh as usize + 2 * MARGIN], w / vw)
}

impl StickChart {
    fn pt_of(&self, c: [f32; 2]) -> [f64; 2] {
        [
            (c[0] as f64 - MARGIN as f64) * self.cell_pt,
            (c[1] as f64 - MARGIN as f64) * self.cell_pt,
        ]
    }
    fn cell_of(&self, p: [f64; 2]) -> [f32; 2] {
        [
            (p[0] / self.cell_pt) as f32 + MARGIN as f32,
            (p[1] / self.cell_pt) as f32 + MARGIN as f32,
        ]
    }
    /// The picture's cells (x0, y0, x1, y1).
    fn bounds(&self) -> [f32; 4] {
        let m = MARGIN as f32;
        [m, m, self.tank.nx as f32 - m, self.tank.ny as f32 - m]
    }
    fn random(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }

    /// A new tank for this screen, its shells where `shares` say (as shares of the picture) and its swell
    /// at `angle`.
    fn make(ctx: &Ctx, shells: &[([f32; 2], f32, f32)], angle: f32) -> (Tank, lamp::Lamp, f64) {
        let pts = [
            ctx.width.max(1) as f64 / ctx.ppp.max(0.1),
            ctx.height.max(1) as f64 / ctx.ppp.max(0.1),
        ];
        let (grid, cell_pt) = grid_for(pts);
        let mut tank = Tank::new(grid[0], grid[1], angle);
        let vis = [(grid[0] - 2 * MARGIN) as f32, (grid[1] - 2 * MARGIN) as f32];
        for &(share, turn, size) in shells {
            let at = [
                MARGIN as f32 + share[0] * vis[0],
                MARGIN as f32 + share[1] * vis[1],
            ];
            tank.set_down(at, size, turn, -10.0);
        }
        tank.settle();
        let lamp = lamp::Lamp::new(
            &ctx.gpu,
            [grid[0] as u32, grid[1] as u32],
            [ctx.width.max(1), ctx.height.max(1)],
        );
        (tank, lamp, cell_pt)
    }

    /// The shells as shares of the picture, their turns and sizes (for a resize or a save).
    fn shares(&self) -> Vec<([f32; 2], f32, f32)> {
        let b = self.bounds();
        self.tank
            .shells
            .iter()
            .map(|s| {
                (
                    [
                        (s.at[0] - b[0]) / (b[2] - b[0]),
                        (s.at[1] - b[1]) / (b[3] - b[1]),
                    ],
                    s.turn,
                    s.size,
                )
            })
            .collect()
    }

    /// Each shell's probe, just behind it down the swell.
    fn probe(&self, i: usize) -> [f32; 2] {
        let s = &self.tank.shells[i];
        let (sn, cs) = self.tank.angle.sin_cos();
        let d = s.reach() * 1.1;
        [s.at[0] + cs * d, s.at[1] + sn * d]
    }

    fn tell_sound(&mut self) {
        let e = &self.sound.0;
        let n = self.tank.shells.len().min(6);
        e.shells.set(n as f32);
        let (sn, cs) = self.tank.angle.sin_cos();
        for i in 0..n {
            let p = self.probe(i);
            e.probe[i].set(self.tank.at(p));
            // the weather side, just off the shell's edge
            let s = &self.tank.shells[i];
            let d = s.size * 1.3;
            e.rim[i].set(self.tank.at([s.at[0] - cs * d, s.at[1] - sn * d]));
        }
        e.sea.set(self.far_sea());
        // the generator's bar strikes once a period, as hard as the sea running out of the tank's far side
        let n = (self.tank.t / tank::PERIOD as f64).floor() as i64;
        if n != self.stroke {
            self.stroke = n;
            e.stroke.add(self.far_sea());
        }
        e.wash.set(self.wash);
        let dragging = self
            .hold
            .as_ref()
            .is_some_and(|h| h.moved && h.shell.is_none());
        e.turning.set(if dragging || self.turn.busy() {
            1.0
        } else {
            0.0
        });
    }

    /// The sea where the swell leaves the picture: its height's spread over a line across the far side.
    fn far_sea(&self) -> f32 {
        let b = self.bounds();
        let m = self.tank.middle();
        let (sn, cs) = self.tank.angle.sin_cos();
        let half = [(b[2] - b[0]) * 0.5, (b[3] - b[1]) * 0.5];
        // how far along the swell to the picture's far edge, from the middle
        let along = (half[0] / cs.abs().max(1e-3)).min(half[1] / sn.abs().max(1e-3)) * 0.85;
        let mut sum = 0.0;
        for k in -4..=4 {
            let off = k as f32 * along * 0.15;
            let p = [m[0] + cs * along - sn * off, m[1] + sn * along + cs * off];
            let h = self.tank.at(p);
            sum += h * h;
        }
        (sum / 9.0).sqrt()
    }

    fn set_down_at(&mut self, ctx: &mut Ctx, p: [f64; 2]) {
        let at = self.cell_of(p);
        let size = LAMBDA * (0.55 + 0.2 * self.random());
        let turn = self.random() * std::f32::consts::TAU;
        self.tank.set_down(at, size, turn, self.t);
        self.turn.follow(&self.tank);
        let i = self.tank.shells.len() - 1;
        let b = self.bounds();
        let a = self.tank.angle;
        self.chart.sticks(&self.tank, i, a, self.t + 0.25, b);
        self.sound.0.set.add(1.0);
        ctx.haptic();
    }

    /// The rays run round each shell in turn while the water is left alone: first at the opening, then a
    /// little after the last rays have faded, so the chart is drawn again and again as a teacher would.
    fn rays_again(&mut self, t: f64) {
        if self.chart.showing() || self.hold.is_some() || self.turn.busy() {
            self.rays_at = None;
            return;
        }
        let at = *self.rays_at.get_or_insert(t + 2.5);
        let n = self.tank.shells.len();
        if t < at || n == 0 {
            return;
        }
        self.rays_at = None;
        let (b, a) = (self.bounds(), self.tank.angle);
        self.chart.sticks(&self.tank, self.rays_turn % n, a, t, b);
        self.rays_turn += 1;
    }

    /// The shell nearest the middle of the tank.
    fn middle_shell(&self) -> Option<usize> {
        let m = self.tank.middle();
        let far = |i: usize| {
            let a = self.tank.shells[i].at;
            (a[0] - m[0]).hypot(a[1] - m[1])
        };
        (0..self.tank.shells.len()).min_by(|&a, &b| far(a).total_cmp(&far(b)))
    }

    fn down(&mut self, e: &PointerEvent) {
        if self.hold.is_some() {
            return;
        }
        let p = [e.x, e.y];
        let c = self.cell_of(p);
        // a finger near a shell takes it: shells are small under a fingertip
        let reach = 14.0 / self.cell_pt as f32;
        let shell = self.tank.in_shell(c).or_else(|| {
            self.tank
                .shells
                .iter()
                .position(|s| s.inside(c) < 1.0 + reach / s.size)
        });
        let grab = shell.map_or([0.0; 2], |i| self.tank.shells[i].at);
        self.hold = Some(Hold {
            id: e.id,
            from: p,
            at: e.t,
            shell,
            moved: false,
            grab,
        });
    }

    fn moved(&mut self, e: &PointerEvent) {
        let cell_pt = self.cell_pt as f32;
        let b = self.bounds();
        let from = self.hold.as_ref().map(|h| self.cell_of(h.from));
        let to = self.cell_of([e.x, e.y]);
        let Some(h) = self.hold.as_mut().filter(|h| h.id == e.id) else {
            return;
        };
        let d = [e.x - h.from[0], e.y - h.from[1]];
        if !h.moved && d[0].hypot(d[1]) > 10.0 {
            h.moved = true;
        }
        if !h.moved {
            return;
        }
        match h.shell {
            Some(i) if i < self.tank.shells.len() => {
                let s = &mut self.tank.shells[i];
                let was = s.at;
                s.at = [
                    (h.grab[0] + d[0] as f32 / cell_pt).clamp(b[0], b[2]),
                    (h.grab[1] + d[1] as f32 / cell_pt).clamp(b[1], b[3]),
                ];
                let now = self.tank.shells[i].at;
                let went = (now[0] - was[0]).hypot(now[1] - was[1]);
                self.wash = (self.wash + went * 0.12).min(1.0);
                self.tank.touch();
                self.turn.follow(&self.tank);
            }
            _ => {
                // the finger draws the swell's new heading, as the films drew theirs
                if let Some(from) = from {
                    self.chart.arrow = Some(chart::Arrow {
                        from,
                        to,
                        fading: None,
                    });
                }
            }
        }
    }

    fn up(&mut self, ctx: &mut Ctx, e: &PointerEvent) {
        let Some(h) = self.hold.take() else {
            return;
        };
        if h.id != e.id {
            self.hold = Some(h);
            return;
        }
        if e.phase == Phase::Cancel {
            if let Some(a) = self.chart.arrow.as_mut() {
                a.fading.get_or_insert(self.t);
            }
            return;
        }
        let p = [e.x, e.y];
        let b = self.bounds();
        let d = [p[0] - h.from[0], p[1] - h.from[1]];
        if h.moved {
            if let Some(i) = h.shell {
                // the rays round the shell where it was let go
                let a = self.tank.angle;
                self.chart.sticks(&self.tank, i, a, self.t, b);
            } else if d[0].hypot(d[1]) > 24.0 {
                // the swell runs the way the finger dragged: the generator is set to it
                let a = (d[1] as f32).atan2(d[0] as f32);
                self.turn.start(&self.tank, a);
                ctx.haptic();
            } else if let Some(a) = self.chart.arrow.as_mut() {
                a.fading.get_or_insert(self.t);
            }
        } else if e.t - h.at < 0.6 {
            match h.shell {
                Some(i) => {
                    if self.tank.lift(i).is_some() {
                        self.turn.follow(&self.tank);
                        self.sound.0.lift.add(1.0);
                        ctx.haptic();
                    }
                }
                None => self.set_down_at(ctx, p),
            }
        }
    }
}

impl Toy for StickChart {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        // Arno upstream, Majuro in its lee: the trade swell running down the glass, a little to the left
        let angle = std::f32::consts::FRAC_PI_2 + 0.2;
        let shells = [
            ([0.64, 0.25], 0.5, LAMBDA * 0.72),
            ([0.34, 0.66], 2.2, LAMBDA * 0.56),
        ];
        let (tank, lamp, cell_pt) = Self::make(ctx, &shells, angle);
        Ok(StickChart {
            tank,
            lamp,
            chart: chart::Chart::default(),
            turn: turn::Turn::default(),
            painter: Painter::new(&ctx.gpu),
            sound: sound::Sound::default(),
            size: [ctx.width.max(1), ctx.height.max(1)],
            ppp: ctx.ppp,
            cell_pt,
            still: ctx.reduce_motion,
            t: 0.0,
            exposed: None,
            frame: 0,
            hold: None,
            warm_left: (AHEAD / tank::DT) as u32,
            stroke: 0,
            rng: 0x005E_EDCA_110F_F5E7_u64,
            rays_at: Some(0.5),
            rays_turn: 0,
            wash: 0.0,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        if self.warm_left > 0 {
            let n = self.warm_left.min(SLICE);
            self.tank.run(n as f32 * tank::DT, n);
            self.warm_left -= n;
        }
        let ready = self.lamp.ready();
        self.warm_left == 0 && ready
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        let shares = self.shares();
        let angle = self.tank.angle;
        let on = self.tank.on;
        let (mut tank, lamp, cell_pt) = Self::make(ctx, &shares, angle);
        tank.on = on;
        tank.settle();
        self.tank = tank;
        self.lamp = lamp;
        self.cell_pt = cell_pt;
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.chart.traces.clear();
        self.chart.arrow = None;
        self.turn.clear();
        self.hold = None;
        self.exposed = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => self.down(&e),
            Phase::Move => self.moved(&e),
            Phase::Up | Phase::Cancel => self.up(ctx, &e),
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.rays_again(t);
        let dt = dt.clamp(0.0, 0.1) as f32;
        self.wash *= (-dt * 5.0).exp();
        let start = toy_kit::wall_clock();
        // (a long frame's water runs on a few steps only, and catches up never: no one sees it lag)
        self.tank.run(dt, 4);
        let swapped = self.turn.run(&mut self.tank, t, dt, start + TURN_SPEND);
        if swapped {
            // the new swell is in: the finger's arrow fades, and the rays run round the middle shell
            if let Some(a) = self.chart.arrow.as_mut() {
                a.fading.get_or_insert(t);
            }
            if let Some(i) = self.middle_shell() {
                let (a, b) = (self.tank.angle, self.bounds());
                self.chart.sticks(&self.tank, i, a, t + turn::FADE * 0.5, b);
            }
        }
        self.chart.forget(t);
        self.tell_sound();
        let fps = if self.still { FPS / 2.0 } else { FPS };
        self.frame = (t * fps).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if self.exposed != Some(self.frame) {
            let water = self.turn.water(&self.tank, self.t);
            self.lamp
                .expose(&ctx.gpu, &mut enc, &self.tank, water, FALL);
            self.exposed = Some(self.frame);
        }
        let ppp = self.ppp as f32;
        let k = if self.still { 0.0 } else { 1.0 };
        let mut r = (self.frame as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut next = || {
            r ^= r << 13;
            r ^= r >> 7;
            r ^= r << 17;
            (r >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
        };
        let mut shot = lamp::Shot {
            frame: (self.frame % 10_000) as f32,
            weave: [next() * 0.9 * ppp * k, next() * 0.7 * ppp * k],
            flicker: 1.0 + 0.025 * next() * k,
            still: self.still,
            t: self.t as f32,
            ..Default::default()
        };
        let px = (self.cell_pt * self.ppp) as f32;
        for (i, s) in self.tank.shells.iter().take(6).enumerate() {
            let p = self.pt_of(s.at);
            shot.shells[i] = (
                [
                    (p[0] * self.ppp) as f32,
                    (p[1] * self.ppp) as f32,
                    s.turn,
                    s.size * px,
                ],
                (self.t - s.born).max(0.0) as f32,
            );
            shot.count = i + 1;
        }
        self.lamp.shoot(
            &ctx.gpu,
            &mut enc,
            target,
            [ctx.width, ctx.height],
            ppp,
            &shot,
        );
        let m = MARGIN as f32;
        self.chart.paint(
            &mut self.painter,
            self.t,
            |c| [(c[0] - m) * px, (c[1] - m) * px],
            2.1 * ppp,
        );
        self.painter
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        // rounded, so what is given back saves the same again
        let angle = self.turn.target().unwrap_or(self.tank.angle);
        let mut out = format!("{:.4}", turn4(angle));
        for (s, turn, size) in self.shares() {
            out.push_str(&format!(
                " {:.4} {:.4} {:.4} {:.3}",
                s[0].clamp(0.0, 1.0),
                s[1].clamp(0.0, 1.0),
                turn4(turn),
                size
            ));
        }
        Some(out)
    }

    fn restore(&mut self, ctx: &mut Ctx, saved: &str) {
        let v: Vec<f32> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .filter(|x: &f32| x.is_finite())
            .collect();
        let Some((&angle, rest)) = v.split_first() else {
            return;
        };
        let shells: Vec<([f32; 2], f32, f32)> = rest
            .as_chunks::<4>()
            .0
            .iter()
            .take(tank::MAX_SHELLS)
            .map(|c| {
                (
                    [c[0].clamp(0.0, 1.0), c[1].clamp(0.0, 1.0)],
                    turn4(c[2]),
                    c[3].clamp(LAMBDA * 0.4, LAMBDA * 0.8),
                )
            })
            .collect();
        let on = self.tank.on;
        let angle = turn4(angle);
        let (mut tank, lamp, cell_pt) = Self::make(ctx, &shells, angle);
        tank.on = on;
        tank.settle();
        self.tank = tank;
        self.lamp = lamp;
        self.cell_pt = cell_pt;
        self.chart.traces.clear();
        self.chart.arrow = None;
        self.turn.clear();
        self.hold = None;
        self.exposed = None;
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = Vec::new();
        for (i, s) in self.tank.shells.iter().enumerate() {
            out.push((format!("shell{i}"), self.pt_of(s.at)));
        }
        let pts = [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ];
        out.push(("open".into(), [pts[0] * 0.72, pts[1] * 0.5]));
        out.push(("middle".into(), [pts[0] * 0.5, pts[1] * 0.5]));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let pts = [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ];
        Some(info::Demo::new(
            "Swell round an atoll. Tap to set a shell down.",
            vec![info::Stroke::tap(0.6, [pts[0] * 0.72, pts[1] * 0.5])],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "The trade swell meets an atoll in the Marshall Islands. Where does it go?",
            "Round both sides. It slows in the shallows, bends, and crosses itself behind. Marshallese navigators feel that crossing and know land is near.",
            "Each shell is an island, as on a stick chart. Tap to set one down or lift one. Drag the water to turn the swell.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Sound Waves in Air",
            maker: "Physical Science Study Committee",
            place: "Watertown, Massachusetts",
            year: 1961,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&tank::RULES, &self.tank.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.tank.on.get_mut(i) {
            *o = on;
            self.tank.touch();
            self.turn.follow(&self.tank);
        }
    }
}

/// An angle within one turn, to the four places it is saved to (so a saved turn reads back the same).
fn turn4(a: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let r = (a.rem_euclid(tau) * 1e4).round() / 1e4;
    // a whole turn to four places wraps to none
    if r >= (tau * 1e4).floor() / 1e4 {
        0.0
    } else {
        r
    }
}

/// The museum card's labels.
pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Sound Waves in Air",
            "Physical Science Study Committee, Educational Services Inc., 1961",
            "A real ripple tank under one lamp. The waves throw bright lines and shadows on white paper below, filmed from above.",
        ).at(-71.11, 42.37)
        .see(
            "Watch it at the Internet Archive",
            "https://archive.org/details/SoundWavesInAir",
        ),
        Exhibit::sound(
            "Sound Waves in Air",
            "Richard Bolt for the PSSC, 1961",
            "An audio oscillator and horn loudspeakers on a studio floor. Here the swell laps at each shell, and a quiet tone behind it rises with each crest.",
        ).at(-71.11, 42.37)
        .see(
            "Watch it at the Internet Archive",
            "https://archive.org/details/SoundWavesInAir",
        ),
        Exhibit::real(
            "Wave Navigation in the Marshall Islands",
            "Genz, Aucan, Merrifield, Finney, Joel and Kelen, Oceanography, 2009",
            "The east swell wraps round an atoll and crosses in its lee: nit in kōt, the bird cage. Captain Korent Joel felt it some 30 km from land.",
        ).here()
        .see(
            "Read the paper",
            "https://tos.org/oceanography/article/wave-navigation-in-the-marshall-islands-comparing-indigenous-and-western-sc",
        ),
        Exhibit::place(
            "Alele Museum, Majuro",
            "Majuro Atoll, Marshall Islands",
            "The national museum keeps stick charts beside model canoes. Coconut midribs for the swells, shells for the islands.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Alele_Museum"),
    ]
}

toy_kit::ios_shell!(StickChart);
