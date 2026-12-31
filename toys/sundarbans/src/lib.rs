//! The Sundarbans (a working title): the mangrove forest's tidal creeks near Khulna, Bangladesh, in the
//! honey season. A crew of mawali, the honey collectors, row their country boat up the creeks on the flood
//! to the giant honey bees' combs, smoke the bees off and cut the comb, and must be back in the river
//! before the ebb drains the creeks to mud (`go.rs`, on the ground `creeks.rs` lays out). The tide is
//! semidiurnal and its range follows the moon, so each go is a few days on and a different tide; a boat
//! caught in a creek sits on the mud until the next flood lifts it.
//!
//! Painted as a Gazir pat, the scroll of Bengal's patuas that a performer unrolls panel by panel as he
//! sings it: flat figures outlined in lamp-soot black and filled with vermilion, indigo, turmeric, the
//! clay gopimati and conch-shell white, on coarse cotton sized and grounded in chalk, the panels ruled
//! apart by bands (`figures.rs`, `panel.wgsl`, `cloth.wgsl`). Each go is a panel; when it ends the scroll
//! turns to the next. A finger is the performer's bamboo pointer: the boat rows where it points.

pub mod comb;
pub mod creeks;
pub mod crew;
pub mod figures;
pub mod go;
pub mod sound;
pub mod tiger;

use creeks::{GX, GY};
use figures::{Place, CHALK, INK};
use go::{Go, Phase};
use sound::{Line, Sound};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::field::Field;
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Synth, Toy};

/// Where it is: the Sundarbans' creeks south of Khulna (lon, lat).
pub const PLACE: (f64, f64) = (89.45, 22.05);

/// How long the scroll takes to turn to the next panel (s).
const TURN: f32 = 2.8;

/// The panel's place on the screen: pixels a cell, the settled panel's top, a panel's height, the band
/// between panels, the scroll's pitch, the left edge.
#[derive(Clone, Copy, Debug)]
struct Layout {
    s: f32,
    top: f32,
    ph: f32,
    band: f32,
    pitch: f32,
    x0: f32,
}

impl Layout {
    fn new(w: f32, h: f32) -> Layout {
        let w = w.max(1.0);
        let h = h.max(1.0);
        let s = (w * 0.9 / GX as f32).min(h / (GY as f32 + 18.0)).max(0.05);
        let ph = GY as f32 * s;
        let band = ((h - ph) * 0.5).max(9.0 * s);
        Layout {
            s,
            top: (h - ph) * 0.5,
            ph,
            band,
            pitch: ph + band,
            x0: (w - GX as f32 * s) * 0.5,
        }
    }
}

pub struct Sundarbans {
    go: Go,
    next: Option<Go>,
    /// the scroll's turn: how far (s), or None when settled
    turn: Option<f32>,
    on: [bool; 3],
    tally: u32,
    fields: [Field; 2],
    cur: usize,
    cells: Vec<[f32; 4]>,
    cloth: Backdrop,
    stack: wgpu::TextureView,
    painter: Painter,
    pointer: Painter,
    sound: Sound,
    finger: Option<(u64, [f64; 2])>,
    t: f64,
    lay: Layout,
    size: [u32; 2],
    motion: bool,
    opened: bool,
    ppp: f64,
}

fn stack_texture(ctx: &Ctx) -> wgpu::TextureView {
    ctx.gpu
        .texture(&wgpu::TextureDescriptor {
            label: Some("sundarbans-pat"),
            size: wgpu::Extent3d {
                width: ctx.width.max(1),
                height: ctx.height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: ctx.gpu.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

fn field(ctx: &Ctx, label: &str) -> Field {
    Field::new(
        &ctx.gpu,
        label,
        [GX as u32, GY as u32],
        include_str!("panel.wgsl"),
        Some(toy_kit::Gpu::over()),
    )
}

fn ease(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

impl Sundarbans {
    /// How far the scroll has turned (px), and the place of the go's panel and the next's.
    fn offset(&self) -> f32 {
        self.turn
            .map(|u| ease(u / TURN) * self.lay.pitch)
            .unwrap_or(0.0)
    }

    fn place(&self, k: f32) -> Place {
        Place {
            o: [
                self.lay.x0,
                self.lay.top - self.offset() + k * self.lay.pitch,
            ],
            s: self.lay.s,
        }
    }

    fn cell_of(&self, p: [f64; 2], ppp: f64) -> [f32; 2] {
        let pl = self.place(0.0);
        [
            ((p[0] * ppp) as f32 - pl.o[0]) / pl.s,
            ((p[1] * ppp) as f32 - pl.o[1]) / pl.s,
        ]
    }

    fn to_points(&self, c: [f32; 2], ppp: f64) -> [f64; 2] {
        let q = self.place(0.0).px(c);
        [q[0] as f64 / ppp, q[1] as f64 / ppp]
    }

    fn upload(&mut self, ctx: &Ctx, slot: usize, which_next: bool) {
        let go = if which_next {
            self.next.as_ref()
        } else {
            Some(&self.go)
        };
        if let Some(g) = go {
            g.map.cells(&mut self.cells);
            self.fields[slot].upload(&ctx.gpu, &self.cells);
        }
    }

    fn begin_turn(&mut self, ctx: &Ctx) {
        if let Phase::Home { .. } = self.go.phase {
            self.tally += self.go.combs;
        }
        let mut next = Go::new(self.go.n + 1, self.on);
        next.tally = self.tally;
        self.next = Some(next);
        self.turn = Some(0.0);
        self.upload(ctx, 1 - self.cur, true);
    }

    fn end_turn(&mut self) {
        if let Some(n) = self.next.take() {
            self.go = n;
            self.cur = 1 - self.cur;
        }
        self.turn = None;
        self.sound.sing(Line::Opening);
    }

    fn hear(&mut self, ctx: &mut Ctx, h: go::Heard) {
        for _ in 0..h.strokes.min(2) {
            self.sound.stroke();
        }
        if h.cut > 0 {
            self.sound.cut();
            self.sound.sing(Line::Cut);
            ctx.haptic();
        }
        if h.grounded {
            self.sound.sing(Line::Stranded);
            ctx.haptic();
        }
        if h.home {
            self.sound.sing(Line::Home);
            self.sound.kingfisher();
            self.sound.cut();
        }
        if h.lifted {
            self.sound.sing(Line::Lifted);
        }
        if h.turn {
            self.sound.sing(Line::Turn);
            self.sound.roll();
        }
        if h.scrape {
            self.sound.scrape();
        }
        if h.tiger {
            self.sound.tiger();
        }
        if h.plops > 0 {
            self.sound.plop();
        }
        let g = &self.go;
        let b = g.boat.p;
        let mut bees: f32 = 0.0;
        for hv in g.hives.iter().filter(|h| !h.taken) {
            let d = (hv.p[0] - b[0]).hypot(hv.p[1] - b[1]);
            bees =
                bees.max((1.0 - d / 14.0).clamp(0.0, 1.0) * 0.6 + (hv.smoke / 2.4).min(1.0) * 0.4);
        }
        let full = g.amp * std::f32::consts::TAU / go::PERIOD;
        let r = (g.rate / full.max(1e-3)).clamp(-1.0, 1.0);
        self.sound.set(g.boat.pull, bees, (-r).max(0.0), r.max(0.0));
    }
}

fn paint_go(p: &mut Painter, g: &Go, pl: &Place, band: f32, t: f32, settled: bool) {
    {
        for &q in &g.map.pugs {
            if g.level < g.map.at([q[0], q[1]]) - 0.05 {
                figures::pug(p, pl, q);
            }
        }
        for c in &g.critters {
            figures::critter(p, pl, c, t);
        }
        let mut deer = g.map.deer.iter().peekable();
        for tr in &g.map.trees {
            while let Some(d) = deer.next_if(|d| d[1] < tr.p[1]) {
                figures::deer(p, pl, *d, t);
            }
            figures::tree(p, pl, tr, t);
        }
        for d in deer {
            figures::deer(p, pl, *d, t);
        }
        figures::fish(p, pl, t, g.n);
        g.tiger.paint(p, pl, t);
        let tip = crew::boat(p, pl, g, t);
        // the combs hang in front of the boat under them, as a pat overlaps its figures
        for h in &g.hives {
            comb::hive(p, pl, h, t);
        }
        for h in g.hives.iter().filter(|h| !h.taken && h.smoke > 0.05) {
            let from = tip.unwrap_or_else(|| pl.px(g.boat.p));
            crew::smoke(p, pl, from, h.p, h.smoke / 2.4, t);
        }
        figures::tide_strip(p, pl, g, band, t);
        if settled {
            // the honey brought home, pots on a shelf in the band below, today's set down once home
            let (home, grow) = match g.home_rest() {
                Some(u) => (g.combs, u),
                None => (0, 1.0),
            };
            figures::tally(
                p,
                pl,
                pl.o[1] + GY as f32 * pl.s,
                band,
                g.tally + home,
                home,
                grow,
            );
        }
    }
}

impl Sundarbans {
    fn compose(&mut self, ctx: &Ctx, enc: &mut wgpu::CommandEncoder) {
        let t = self.t as f32;
        let k = self.lay.s / 16.8;
        self.painter.render(
            &ctx.gpu,
            enc,
            &self.stack,
            self.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        let panels: [(usize, f32); 2] = [(self.cur, 0.0), (1 - self.cur, 1.0)];
        for (slot, at) in panels {
            let g = if at == 0.0 {
                Some(&self.go)
            } else {
                self.next.as_ref()
            };
            let Some(g) = g else { continue };
            let pl = self.place(at);
            let falling =
                (-g.rate / (g.amp * std::f32::consts::TAU / go::PERIOD).max(1e-3)).clamp(0.0, 1.0);
            let params = BackdropParams {
                time: t,
                scale: 1.0,
                center: [0.0, 0.0],
                p: [
                    pl.o[0],
                    pl.o[1],
                    pl.s,
                    g.level,
                    falling,
                    (1.0 - falling) * (g.rate > 0.0) as u32 as f32,
                    k,
                    g.n as f32,
                ],
            };
            self.fields[slot].render(&ctx.gpu, enc, &self.stack, self.size, &params, false);
        }
        let pl = self.place(0.0);
        paint_go(&mut self.painter, &self.go, &pl, self.lay.band, t, true);
        if let Some(n) = &self.next {
            let pl = self.place(1.0);
            paint_go(&mut self.painter, n, &pl, self.lay.band, t, false);
        }
        self.painter
            .render(&ctx.gpu, enc, &self.stack, self.size, None);
    }

    /// The performer's bamboo pointer: a short stick laid on the panel toward where the finger points,
    /// kept inside the panel.
    fn paint_pointer(&mut self, ctx: &Ctx) {
        let Some((_, at)) = self.finger else { return };
        let k = ctx.ppp as f32;
        let tip = [(at[0] * ctx.ppp) as f32, (at[1] * ctx.ppp) as f32];
        let s = self.lay.s;
        let pl = self.place(0.0);
        let (lo, hi) = (pl.o, [pl.o[0] + GX as f32 * s, pl.o[1] + GY as f32 * s]);
        let inside = |q: [f32; 2]| q[0] > lo[0] && q[0] < hi[0] && q[1] > lo[1] && q[1] < hi[1];
        if !inside(tip) {
            return;
        }
        // down and to the right, as a performer standing at the scroll's right holds it, at most this long
        let d = [0.42, 0.91];
        let mut len = s * 3.5;
        while len > s && !inside([tip[0] + d[0] * len, tip[1] + d[1] * len]) {
            len -= s * 0.5;
        }
        let foot = [tip[0] + d[0] * len, tip[1] + d[1] * len];
        self.pointer.line(foot, tip, s * 0.2 + 1.2, 0.9, INK);
        self.pointer
            .line(foot, tip, s * 0.2, 0.9, [0.80, 0.67, 0.40, 1.0]);
        let mut x = s * 2.0;
        while x < len {
            let q = [tip[0] + d[0] * x, tip[1] + d[1] * x];
            let n = [-d[1] * s * 0.22, d[0] * s * 0.22];
            self.pointer.line(
                [q[0] - n[0], q[1] - n[1]],
                [q[0] + n[0], q[1] + n[1]],
                k * 0.5,
                0.7,
                [0.45, 0.33, 0.16, 1.0],
            );
            x += s * 2.5;
        }
        self.pointer.disc(tip, s * 0.16, 0.8, CHALK);
    }
}

impl Toy for Sundarbans {
    // (its fields' and its cloth's pipelines are made on threads of their own; `&`, so all are polled)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.fields[0].ready() & self.fields[1].ready() & self.cloth.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let stack = stack_texture(ctx);
        let cloth = Backdrop::textured(
            &ctx.gpu,
            "sundarbans-cloth",
            include_str!("cloth.wgsl"),
            &stack,
        );
        let on = [true; 3];
        let mut s = Sundarbans {
            go: Go::new(0, on),
            next: None,
            turn: None,
            on,
            tally: 0,
            fields: [
                field(ctx, "sundarbans-panel-a"),
                field(ctx, "sundarbans-panel-b"),
            ],
            cur: 0,
            cells: Vec::with_capacity(GX * GY),
            cloth,
            stack,
            painter: Painter::new(&ctx.gpu),
            pointer: Painter::new(&ctx.gpu),
            sound: Sound::default(),
            finger: None,
            t: 0.0,
            lay: Layout::new(ctx.width as f32, ctx.height as f32),
            size: [ctx.width, ctx.height],
            motion: !ctx.reduce_motion,
            opened: false,
            ppp: ctx.ppp,
        };
        s.upload(ctx, 0, false);
        Ok(s)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width, ctx.height];
        self.ppp = ctx.ppp;
        self.lay = Layout::new(ctx.width as f32, ctx.height as f32);
        self.stack = stack_texture(ctx);
        self.cloth = Backdrop::textured(
            &ctx.gpu,
            "sundarbans-cloth",
            include_str!("cloth.wgsl"),
            &self.stack,
        );
        self.finger = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        if !(p[0].is_finite() && p[1].is_finite()) {
            return;
        }
        match e.phase {
            Touch::Down => {
                if self.finger.is_none() {
                    self.finger = Some((e.id, p));
                    self.sound.touch();
                }
            }
            Touch::Move => {
                if let Some((id, at)) = &mut self.finger {
                    if *id == e.id {
                        *at = p;
                    }
                }
            }
            _ => {
                if self.finger.is_some_and(|(id, _)| id == e.id) {
                    self.finger = None;
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = (dt as f32).clamp(0.0, 0.1);
        if !self.opened {
            self.opened = true;
            self.sound.sing(Line::Opening);
        }
        let aim = match (self.turn, self.finger) {
            (None, Some((_, p))) => Some(self.cell_of(p, ctx.ppp)),
            _ => None,
        };
        let heard = self.go.step(dt, aim);
        self.hear(ctx, heard);
        if let Some(u) = self.turn {
            let u = u + dt * if self.motion { 1.0 } else { 2.5 };
            self.turn = Some(u);
            if u >= TURN {
                self.end_turn();
            }
        } else if self.go.over() {
            self.begin_turn(ctx);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.compose(ctx, &mut enc);
        let pl = self.place(0.0);
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                pl.o[1],
                self.lay.pitch,
                self.lay.ph,
                self.lay.x0,
                self.lay.x0 + GX as f32 * self.lay.s,
                self.go.gold,
                self.lay.s / 16.8,
                (self.t % 1000.0) as f32,
            ],
        };
        self.cloth
            .render(&ctx.gpu, &mut enc, target, self.size, &params);
        self.paint_pointer(ctx);
        self.pointer
            .render(&ctx.gpu, &mut enc, target, self.size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{} {}", self.go.n, self.tally))
    }

    fn restore(&mut self, ctx: &mut Ctx, saved: &str) {
        let mut it = saved.split_whitespace().map(|x| x.parse::<u32>().ok());
        let (Some(Some(n)), Some(Some(tally))) = (it.next(), it.next()) else {
            return;
        };
        self.tally = tally.min(10_000);
        self.go = Go::new(n.min(100_000), self.on);
        self.go.tally = self.tally;
        self.next = None;
        self.turn = None;
        self.upload(ctx, self.cur, false);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let g = &self.go;
        let hive = g
            .first_hive()
            .or(g.hives.first())
            .map(|h| h.stand)
            .unwrap_or(g.boat.p);
        let way = g.way_in();
        let mouth = way.first().copied().unwrap_or(g.boat.p);
        let creek = way.get(way.len() / 2).copied().unwrap_or(mouth);
        let far = g
            .map
            .nodes
            .iter()
            .max_by(|a, b| a.dist.total_cmp(&b.dist))
            .map(|n| n.p)
            .unwrap_or(g.boat.p);
        let ppp = self.ppp;
        vec![
            ("boat".into(), self.to_points(g.boat.p, ppp)),
            ("hive".into(), self.to_points(hive, ppp)),
            ("mouth".into(), self.to_points(mouth, ppp)),
            ("creek".into(), self.to_points(creek, ppp)),
            ("far".into(), self.to_points(far, ppp)),
            (
                "river".into(),
                self.to_points([g.boat.p[0], creeks::RIVER_ROW + 8.0], ppp),
            ),
        ]
    }

    fn demo(&self, ctx: &Ctx) -> Option<info::Demo> {
        // the finger leads the boat up the creek's middle to the comb
        let mut path = vec![self.to_points(self.go.boat.p, ctx.ppp)];
        let way = self.go.way_in();
        let step = (way.len() / 4).max(1);
        path.extend(
            way.iter()
                .step_by(step)
                .map(|&c| self.to_points(c, ctx.ppp)),
        );
        if let Some(&last) = way.last() {
            path.push(self.to_points(last, ctx.ppp));
        }
        Some(info::Demo::new(
            "Honey in the mangroves. Drag the boat to the comb, then back to the river.",
            vec![info::Stroke {
                start: 0.3,
                seconds: 3.0,
                path,
            }],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the Gazir pat",
            maker: "the patuas of Bengal",
            place: "rural Bangladesh",
            year: 1800,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Twice a day the sea fills these creeks, then drains them to mud. Honey collectors row in on the rising tide.",
            "Drag to row. Wait by a comb to smoke it.",
            "When must they turn back? The rules are above.",
        ]))
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&go::RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.on.get_mut(i) {
            *r = on;
        }
        self.go.on = self.on;
        if let Some(n) = &mut self.next {
            n.on = self.on;
        }
    }
}

pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "The Gazir pat",
            "the patuas of Bengal, painted scrolls of Gazi Pir",
            "Flat figures in soot, vermilion and indigo on chalked cotton, one panel after another, unrolled as it is sung.",
        ).here()
        .see("Read about the Gazir pat", "https://en.banglapedia.org/index.php/Gazir_Pat"),
        Exhibit::sound(
            "Gazir gan",
            "the song sung with the scroll",
            "The song of Gazi Pir that the patua sings panel by panel as he shows the scroll: a lead singer, drummers and a chorus on the refrain.",
        ).here()
        .see("Read about Gazir gan", "https://en.banglapedia.org/index.php/Gazir_Gan"),
        Exhibit::real(
            "Honey hunting in the Sundarbans",
            "the mawali, April to June",
            "Crews of seven or eight row in, smoke the bees off with torches of leaves and cut the comb. The tide decides where a boat can go.",
        ).here()
        .see("Read about the honey hunters", "https://www.tbsnews.net/feature/focus/honey-hunting-sundarbans-232387"),
        Exhibit::place(
            "The Sundarbans, south of Khulna, Bangladesh",
            "the delta of the Ganges, Brahmaputra and Meghna",
            "The tides are so large that about a third of the land goes under and comes back every day.",
        )
        .see("Read about the Sundarbans", "https://en.wikipedia.org/wiki/Sundarbans"),
    ]
}

toy_kit::ios_shell!(Sundarbans);
