//! The Wobbly Bridge (a working title): the Millennium Bridge, London, on its opening day, 10 June 2000.
//! Each walker's step sways the deck a little sideways; once it sways, walkers fall into step with it to keep
//! their balance, which drives it harder: past a critical crowd the sway and the crowd's step start
//! together (`crowd.rs`, Strogatz et al. 2005). It opens with the crowd on and the span already going. A
//! tap sends a group of walkers on from the near end, a held finger a stream of them; a tap on the card
//! changes it. The dampers fitted in 2001 are a switch.
//!
//! It is drawn by a harmonograph, the Victorian instrument of two pendulums, a glass pen and a card
//! (`table.rs`): the bridge's sway moves the card, the crowd's push the pen, so their figure is the
//! unison spiral when they are in step and a scribble when they are not. The bridge itself is drawn in
//! iron-gall ink on the sheet above it (`scene.rs`), as the deck lies this moment. The sound is the
//! harmonograph's own analogy, tuning forks (`sound.rs`).

pub mod compose;
pub mod crowd;
pub mod scene;
pub mod sound;
pub mod table;

use crowd::Crowd;
use scene::{Pen, View};
use table::{Layout, Table, INKS};
use toy_kit::later::Later;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the Millennium Bridge's centre span over the Thames (lon, lat).
pub const PLACE: (f64, f64) = (-0.0985, 51.5095);

/// Tenths of a second the crowd runs before the toy opens.
const PRERUN: u32 = 120;

/// A finger: when and where it came down, whether it has moved, and the walkers it has sent so far.
struct Hold {
    id: u64,
    at: f64,
    from: [f64; 2],
    moved: bool,
    sent: f64,
}

pub struct Bridge {
    crowd: Crowd,
    table: Table,
    sound: sound::Sound,
    painter: Later<Painter>,
    /// tenths of a second of the crowd still to run before it opens (`warm`)
    prerun: u32,
    scene: compose::Target,
    ink: compose::Target,
    compose: compose::Compose,
    hold: Option<Hold>,
    size: [u32; 2],
    ppp: f64,
    t: f64,
    drawn_at: f64,
    seed: f32,
}

impl Bridge {
    fn layout(&self) -> Layout {
        Layout::new(self.size[0] as f64, self.size[1] as f64, self.ppp)
    }

    fn view(&self) -> View {
        let l = self.table.lay;
        View::new(self.size[0] as f64, self.ppp, l.sheet[1], l.sheet[3])
    }

    /// The card's rectangle now (px).
    fn on_card(&self, p: [f64; 2]) -> bool {
        let l = &self.table.lay;
        let cx = l.card[0] + self.table.dx;
        (p[0] - cx).abs() < l.half[0] && (p[1] - l.card[1]).abs() < l.half[1]
    }

    fn uniforms(&self) -> [f32; 32] {
        let l = &self.table.lay;
        let (w, h) = (self.size[0] as f64, self.size[1] as f64);
        let shift = self.table.shift(w);
        let brass = [l.card[0] + self.table.dx, l.card[1]];
        let card = [brass[0] + shift, l.card[1]];
        let nib = [l.card[0], l.card[1] + self.table.dy];
        let ink = INKS[self.table.ink];
        let lift = if self.table.down() { 0.0 } else { 1.0 };
        let fade = l.sheet[3] - 6.0 * self.ppp;
        let v = [
            [w, h, self.t, self.ppp],
            l.sheet,
            [card[0], card[1], l.half[0], l.half[1]],
            [
                brass[0],
                brass[1],
                l.half[0] + 14.0 * self.ppp,
                l.half[1] + 10.0 * self.ppp,
            ],
            [nib[0], nib[1], lift, self.table.dx + shift],
            [ink[0] as f64, ink[1] as f64, ink[2] as f64, fade],
            [l.pivot[0], l.pivot[1], l.r, self.seed as f64],
            [0.0; 4],
        ];
        let mut u = [0.0f32; 32];
        for (i, q) in v.iter().enumerate() {
            for (j, x) in q.iter().enumerate() {
                u[i * 4 + j] = *x as f32;
            }
        }
        u
    }

    /// The footfalls since the last frame, as forks struck (a sample of them, each as loud as it stands
    /// for).
    fn listen(&mut self) {
        let n = self.crowd.steps.len();
        if n > 0 {
            let each = (self.crowd.step_count as f32 / n as f32).sqrt().min(3.0);
            for s in &self.crowd.steps {
                let hz = (s.rate / std::f64::consts::TAU) as f32 * sound::OCTAVES_UP;
                let vel = (0.25 + 0.75 * s.near as f32) * 0.5 * each;
                self.sound.hit(sound::Hit {
                    hz,
                    vel,
                    pan: s.pan as f32,
                });
            }
        }
        self.crowd.steps.clear();
        self.crowd.step_count = 0;
        let r = self.table.lay.r;
        let pen = if self.table.down() {
            (self.table.speed / (r * 7.0)) as f32
        } else {
            0.0
        };
        let note = (crowd::OMEGA0 / std::f64::consts::TAU) as f32 * sound::OCTAVES_UP;
        self.sound.set(
            (self.crowd.amplitude() / table::X_FULL) as f32,
            pen,
            self.crowd.walkers.len() as f32 / 400.0,
            note,
        );
    }

    /// A tenth of a second of the crowd before the toy opens, drawing nothing.
    fn run_before(&mut self) {
        if self.prerun == 0 {
            return;
        }
        self.prerun -= 1;
        let table = &mut self.table;
        self.crowd.run(0.1, &mut |x, f| table.feed(x, f));
        if self.prerun > 40 {
            self.table.lift();
        }
        self.crowd.steps.clear();
        self.crowd.step_count = 0;
    }

    fn pt(&self, p: [f64; 2]) -> [f64; 2] {
        [p[0] / self.ppp, p[1] / self.ppp]
    }
}

impl Toy for Bridge {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let scene = compose::Target::new(&ctx.gpu, size);
        let ink = compose::Target::new(&ctx.gpu, size);
        let compose = compose::Compose::new(&ctx.gpu, &scene.view, &ink.view);
        let lay = Layout::new(size[0] as f64, size[1] as f64, ctx.ppp);
        let table = Table::new(lay, ctx.ppp);
        let crowd = Crowd::new(11);
        let gpu = ctx.gpu.clone();
        Ok(Bridge {
            crowd,
            table,
            sound: sound::Sound::default(),
            painter: Later::new(move || Painter::new(&gpu)),
            prerun: PRERUN,
            scene,
            ink,
            compose,
            hold: None,
            size,
            ppp: ctx.ppp,
            t: 0.0,
            drawn_at: 0.0,
            seed: 1.0,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        // the crowd has been on a while when it opens: the figure on the card already part drawn (its
        // last seconds are painted in the first frame), as much of the model as fits in 12 ms a slice
        // timed on the work clock (the wall's stands still within a web frame); none in the headless check,
        // which runs it all at once so its frames come out the same on every machine
        let start = toy_kit::work_clock();
        let within = || match (start, toy_kit::work_clock()) {
            (Some(s), Some(now)) => now - s < 0.012,
            _ => true,
        };
        while self.prerun > 0 && within() {
            self.run_before();
        }
        let painter = self.painter.ready();
        self.compose.ready() && painter && self.prerun == 0
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.scene = compose::Target::new(&ctx.gpu, self.size);
        self.ink = compose::Target::new(&ctx.gpu, self.size);
        self.compose
            .rebind(&ctx.gpu, &self.scene.view, &self.ink.view);
        self.table.lay = self.layout();
        self.table.ppp = self.ppp;
        self.table.clear = true;
        self.table.lift();
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x * self.ppp, e.y * self.ppp];
        match e.phase {
            Phase::Down => {
                if self.hold.is_none() {
                    self.hold = Some(Hold {
                        id: e.id,
                        at: e.t,
                        from: p,
                        moved: false,
                        sent: 0.0,
                    });
                }
            }
            Phase::Move => {
                if let Some(h) = self.hold.as_mut().filter(|h| h.id == e.id) {
                    if (p[0] - h.from[0]).hypot(p[1] - h.from[1]) > 18.0 * self.ppp {
                        h.moved = true;
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(h) = self.hold.take() else { return };
                if h.id != e.id {
                    self.hold = Some(h);
                    return;
                }
                if e.phase == Phase::Up && !h.moved && e.t - h.at < 0.4 {
                    if self.on_card(h.from) {
                        self.table.change();
                    } else {
                        self.crowd.add(16.0);
                    }
                    ctx.haptic();
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        while self.prerun > 0 {
            self.run_before();
        }
        // a held finger lets a stream of walkers on, about nine a second
        if let Some(h) = self.hold.as_mut() {
            let held = t - h.at;
            if held > 0.4 {
                let want = (held - 0.4) * 9.0;
                if want - h.sent >= 1.0 {
                    let n = (want - h.sent).floor();
                    h.sent += n;
                    self.crowd.add(n);
                }
            }
        }
        let table = &mut self.table;
        self.crowd.run(dt, &mut |x, f| table.feed(x, f));
        // the crowd part way into step (its order between scattered and locked): falling into step
        let order = self.crowd.order();
        self.table.catching = order > 0.12 && order < 0.55;
        self.table.update(dt);
        self.listen();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let dt = (self.t - self.drawn_at).clamp(1e-3, 0.25);
        self.drawn_at = self.t;
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if self.table.clear {
            self.ink.clear(&mut enc);
            self.table.clear = false;
            self.seed = (self.seed * 1.618 + 0.37).fract() * 97.0 + 1.0;
        }
        let view = self.view();
        self.painter.wait();
        let Some(painter) = self.painter.get_mut() else {
            return;
        };
        self.table.paint(painter, dt);
        painter.render(&ctx.gpu, &mut enc, &self.ink.view, self.size, None);
        let mut pen = Pen {
            p: painter,
            v: view,
            ink: scene::INK,
        };
        scene::draw(&mut pen, &self.crowd);
        painter.render(
            &ctx.gpu,
            &mut enc,
            &self.scene.view,
            self.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        let u = self.uniforms();
        self.compose.render(&ctx.gpu, &mut enc, target, &u);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!(
            "{} {} {}",
            self.crowd.x, self.crowd.v, self.table.ink
        ))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f64> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .filter(|x: &f64| x.is_finite())
            .collect();
        if v.len() == 3 {
            self.crowd.x = v[0].clamp(-0.2, 0.2);
            self.crowd.v = v[1].clamp(-0.2 * crowd::OMEGA0, 0.2 * crowd::OMEGA0);
            self.table.ink = (v[2].max(0.0) as usize) % INKS.len();
            self.table.lift();
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let v = self.view();
        let l = &self.table.lay;
        vec![
            ("deck".into(), scene::deck_pt(&v, &self.crowd, 40.0)),
            (
                "card".into(),
                self.pt([l.card[0] + self.table.dx, l.card[1] - l.half[1] * 0.85]),
            ),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let at = scene::deck_pt(&self.view(), &self.crowd, 40.0);
        Some(info::Demo::new(
            "Opening day on the bridge. Tap to send walkers on.",
            vec![
                info::Stroke::tap(0.5, at),
                info::Stroke::tap(1.3, at),
                info::Stroke::hold(2.2, 2.0, at),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "London, June 2000. Who set the new bridge swaying?",
            "No one. To keep their balance, walkers fall into step with the sway, and push it harder. Past about 150 on the span, it runs away.",
            "On the card, the pen turns its own way until they fall into step, then rides one loop. Tap or hold to send more.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the harmonograph",
            maker: "S. C. Tisley and Spiller",
            place: "London",
            year: 1874,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        use info::Exhibit;
        vec![
            Exhibit::look(
                "The harmonograph",
                "S. C. Tisley and Spiller, London, 1874",
                "One pendulum swings a card, the other a glass pen. One ink line holds both swings.",
            )
            .see(
                "See a book of its figures",
                "https://collection.sciencemuseumgroup.org.uk/documents/aa110067131/volume-entitled-harmonograms",
            ),
            Exhibit::sound(
                "Lissajous's tuning forks",
                "Jules Lissajous, Paris, 1855; forks by Rudolph Koenig",
                "Two forks at right angles throw a beam of light into a figure. Simple intervals hold it still.",
            )
            .see(
                "See a set at the Whipple Museum",
                "https://www.whipplemuseum.cam.ac.uk/explore-whipple-collections/acoustics/lissajous-tuning-forks-standardisation-musical-sound",
            ),
            Exhibit::real(
                "Crowd synchrony on the Millennium Bridge",
                "Strogatz, Abrams, McRobie, Eckhardt and Ott, Nature, 2005",
                "The sway and the crowd's step begin together. Below a critical crowd, neither does.",
            )
            .see("Read the paper", "https://www.nature.com/articles/438043a"),
            Exhibit::place(
                "The Millennium Bridge, London",
                "Bankside to the City, below St Paul's",
                "Closed two days after it opened. Reopened in February 2002, with 37 dampers fitted.",
            )
            .see(
                "Read about it",
                "https://en.wikipedia.org/wiki/Millennium_Bridge,_London",
            ),
        ]
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&crowd::RULES, &self.crowd.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.crowd.on.get_mut(i) {
            *o = on;
        }
        if i == 2 {
            // the dampers' cards in blue-black; fitted while the deck sways, a clean card for their spiral
            self.table.next_ink = usize::from(!on);
            if !on && self.crowd.amplitude() > 0.15 * table::X_FULL {
                self.table.change_quick();
            }
        }
    }
}

toy_kit::ios_shell!(Bridge);
