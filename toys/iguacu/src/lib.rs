//! Iguaçu (a working title): the great dusky swifts of Iguaçu Falls, on the border of Brazil and
//! Argentina, in the late afternoon. A flock wheels over the falls; by ones and twos they dive at the
//! curtain, go through the falling water and cling to the wet rock behind it, where few predators can
//! follow; after a while one drops off its ledge and bursts out through the water again (`falls.rs`). A
//! tap on the falls sends swifts through there; a finger held pours more water, and they keep off it, or
//! are beaten down by it.
//!
//! Made as Ypê Nakashima made *Piconzé* (Telstar, São Paulo, 1966–72), Brazil's first colour animated
//! feature: a background painting on board, its sky and ground in gouache and the rest collaged from
//! magazine and newspaper cuttings (`board.rs`), under cels traced in ink and painted from numbered
//! pots, the figures moved on twos (`cels.rs`), all laid on the stand (`stand.rs`, `stand.wgsl`) and
//! shot on 35 mm colour (`camera.rs`, `print.wgsl`).

pub mod board;
pub mod camera;
pub mod cels;
pub mod falls;
pub mod museum;
pub mod sound;
pub mod spray;
pub mod stand;

use board::View;
use camera::Camera;
use falls::{Act, Falls};
use sound::Sound;
use stand::{hash, Stand};
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// The Brazilian walkway facing the Garganta do Diabo (lon, lat), Iguaçu National Park.
pub const PLACE: (f64, f64) = (-54.4383, -25.6953);

/// Drawings a second (on twos at 24 exposures), and with Reduce Motion.
const DRAWINGS_HZ: f64 = 12.0;
const STILL_HZ: f64 = 2.0;
/// Exposures a second (the grain and the gate's weave are new each one).
const EXPOSURES_HZ: f64 = 24.0;

pub struct Iguacu {
    falls: Falls,
    view: View,
    camera: Camera,
    board: Stand,
    cels: Stand,
    order: Vec<usize>,
    sound: Sound,
    board_laid: bool,
    drawn: Option<i64>,
    exposed: bool,
    t: f64,
    motion: bool,
}

fn view_of(ctx: &Ctx) -> View {
    View::new(ctx.width as f32, ctx.height as f32, ctx.ppp as f32)
}

impl Iguacu {
    /// A finger's point (points) on the falls (widths).
    fn at(&self, e: &PointerEvent, ppp: f64) -> [f32; 2] {
        let x = (e.x * ppp) as f32 / self.view.w;
        let y = (e.y * ppp) as f32 / self.view.w;
        let x = if x.is_finite() {
            x.clamp(0.0, 1.0)
        } else {
            0.5
        };
        let y = if y.is_finite() { y } else { self.falls.lip };
        [x, y]
    }

    /// The cels of drawing `d`, level by level.
    fn draw_cels(&mut self, d: i64) {
        let v = self.view;
        let st = &mut self.cels;
        st.clear();
        for s in &self.falls.swifts {
            if s.act == Act::Cling {
                cels::clinging(st, &v, s);
            }
        }
        cels::cel_tint(st, &v);
        spray::river(st, &v, &self.falls, d);
        cels::water(st, &v, &self.falls, d);
        cels::tears(st, &v, &self.falls);
        for s in &self.falls.swifts {
            if s.act == Act::Through {
                cels::entering(st, &v, s);
            }
        }
        cels::lips(st, &v, &self.falls);
        cels::cel_tint(st, &v);
        spray::spray(st, &v, &self.falls, d);
        cels::cel_tint(st, &v);
        self.order.clear();
        for (i, s) in self.falls.swifts.iter().enumerate() {
            if matches!(s.act, Act::Fly | Act::Dive | Act::Out | Act::Tumble) {
                self.order.push(i);
            }
        }
        let sw = &self.falls.swifts;
        self.order
            .sort_by(|a, b| sw[*a].depth.total_cmp(&sw[*b].depth));
        for &i in &self.order {
            cels::flying(st, &v, &sw[i]);
        }
        board::overlay(st, &v);
        self.drawn = Some(d);
        self.exposed = false;
    }
}

impl Toy for Iguacu {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let view = view_of(ctx);
        Ok(Iguacu {
            falls: Falls::new(view.h / view.w),
            camera: Camera::new(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32),
            board: Stand::new(ctx.ppp as f32),
            cels: Stand::new(ctx.ppp as f32),
            order: Vec::with_capacity(falls::N),
            sound: Sound::default(),
            view,
            board_laid: false,
            drawn: None,
            exposed: false,
            t: 0.0,
            motion: !ctx.reduce_motion,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.view = view_of(ctx);
        self.falls.shape(self.view.h / self.view.w);
        self.camera
            .resize(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32);
        self.board.ppp = ctx.ppp as f32;
        self.cels.ppp = ctx.ppp as f32;
        self.board_laid = false;
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                let p = self.at(&e, ctx.ppp);
                if self.falls.holds.len() < 6 || self.falls.holds.iter().any(|h| h.0 == e.id) {
                    self.falls.hold(e.id, p[0]);
                    self.sound.pluck(p[0]);
                    ctx.haptic();
                }
            }
            Phase::Move => {
                if self.falls.holds.iter().any(|h| h.0 == e.id) {
                    let p = self.at(&e, ctx.ppp);
                    self.falls.hold(e.id, p[0]);
                }
            }
            Phase::Up => {
                let p = self.at(&e, ctx.ppp);
                if self.falls.release(e.id) {
                    let f = &self.falls;
                    let (l, b) = (f.lip_at(p[0]), f.base_at(p[0]));
                    let y = p[1].clamp(l + 0.05 * (b - l), b - 0.05 * (b - l));
                    self.falls.call(p[0], y);
                }
            }
            Phase::Cancel => {
                self.falls.release(e.id);
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.falls.step(dt as f32);
        self.sound.hear(&self.falls.heard);
        self.falls.heard = Default::default();
        let hz = if self.motion { DRAWINGS_HZ } else { STILL_HZ };
        let d = (t * hz).floor() as i64;
        if self.drawn != Some(d) {
            self.draw_cels(d);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if !self.board_laid {
            board::lay(&mut self.board, &self.view, &self.falls);
            self.camera.lay_background(&ctx.gpu, &self.board);
            self.board_laid = true;
            self.exposed = false;
        }
        if self.drawn.is_none() {
            self.draw_cels(0);
        }
        if !self.exposed {
            let d = self.drawn.unwrap_or(0);
            self.camera.expose(&ctx.gpu, &self.cels, d);
            self.exposed = true;
        }
        let m = if self.motion { 1.0 } else { 0.0 };
        let e = (self.t * EXPOSURES_HZ).floor();
        let ef = (e % 9973.0) as f32;
        let k = ctx.ppp as f32;
        let weave = [
            ((hash(ef, 1.0) - 0.5) * 0.8 + 0.4 * (ef * 0.21).sin()) * k * m,
            (hash(ef, 2.0) - 0.5) * 1.0 * k * m,
        ];
        let flicker = (hash(ef, 3.0) - 0.5) * 0.025 * m;
        self.camera.show(
            &ctx.gpu,
            target,
            self.t as f32,
            [weave[0], weave[1], flicker, ef * m, k, m, 0.0, 0.0],
        );
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let sw: f32 = self.falls.swell.iter().sum::<f32>() / falls::NC as f32;
        Some(format!("{:.3}", sw))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f32> = saved
            .split_whitespace()
            .filter_map(|x| x.parse::<f32>().ok())
            .filter(|x| x.is_finite())
            .collect();
        if let Some(sw) = v.first() {
            let sw = sw.clamp(0.0, 1.8);
            for s in self.falls.swell.iter_mut() {
                *s = sw;
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let v = self.view;
        let k = v.k as f64;
        let f = &self.falls;
        let pt = |x: f32| {
            let (l, b) = (f.lip_at(x), f.base_at(x));
            [
                x as f64 * v.w as f64 / k,
                ((l + 0.4 * (b - l)) * v.w) as f64 / k,
            ]
        };
        vec![
            ("falls".into(), pt(0.3)),
            ("left".into(), pt(0.27)),
            ("right".into(), pt(0.72)),
            ("middle".into(), pt(0.5)),
            (
                "sky".into(),
                [0.5 * v.w as f64 / k, (f.lip * v.w * 0.5) as f64 / k],
            ),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchors();
        let at = |n: &str| {
            a.iter()
                .find(|x| x.0 == n)
                .map(|x| x.1)
                .unwrap_or([200.0, 400.0])
        };
        Some(info::Demo::new(
            "Swifts at Iguaçu. Tap the falls to send them in.",
            vec![
                info::Stroke::tap(0.5, at("left")),
                info::Stroke::tap(1.6, at("right")),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Piconzé",
            maker: "Ypê Nakashima",
            place: "Telstar, São Paulo",
            year: 1972,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Great dusky swifts roost on the wet rock behind Iguaçu's falls, where little can follow them.",
            "How do they get there? Straight through the falling water.",
            "Tap the falls to send them in. Hold to pour more water. The rules are above.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&falls::RULES, &self.falls.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.falls.on.get_mut(i) {
            *r = on;
        }
        // a swift on a ledge the rule no longer allows leaves it
        if i == 0 {
            let want_open = !on;
            let leaving: Vec<usize> = self
                .falls
                .swifts
                .iter()
                .enumerate()
                .filter(|(_, s)| {
                    s.act == Act::Cling
                        && s.slot
                            .and_then(|k| self.falls.slots.get(k))
                            .is_some_and(|sl| sl.open != want_open)
                })
                .map(|(i, _)| i)
                .collect();
            for (n, i) in leaving.into_iter().enumerate() {
                // not all at once: within a couple of seconds
                let s = &mut self.falls.swifts[i];
                s.stay = s.age + 0.2 + 0.08 * n as f32;
            }
        }
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum::labels()
    }
}

toy_kit::ios_shell!(Iguacu);
