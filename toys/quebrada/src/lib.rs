//! La Quebrada (a working title): the cliff divers of Acapulco. The gulch under the cliff is only deep
//! when a swell pours into it, and a dive from the platform at 35 m takes near three seconds, so a diver
//! must go while the wave he wants is still out at sea (`sea.rs`, `show.rs`). A touch sends the diver;
//! the deeper the water when he arrives, the better the dive, and a dive into the white water of a big
//! set's surge is the swan dive the crowd's band plays the diana for. Left alone it plays itself.
//!
//! It is drawn as the Mexico City studios of the 1930s drew, and photographed and printed as AVA's
//! *Los cinco cabritos* (Bismarck Mier, 1936), the first Mexican cartoon in colour, was, in two-colour
//! Cinecolor: a background painted once in gouache (`bg.wgsl`), a foreground overlay cel (`cliff.wgsl`),
//! the moving things inked and painted on cels twelve times a second (`cel.rs`, `scene.rs`), and the
//! camera's bipack and the duplitized print's two toned sides (`print.wgsl`). The sound is the period's
//! band on an optical track (`sound.rs`).

pub mod cel;
pub mod cove;
pub mod marks;
pub mod scene;
pub mod sea;
pub mod show;
pub mod sound;
pub mod vox;

use cel::{Ink, Layout};
use sea::{Rng, Sea};
use show::{Event, Grade, Phase, Show};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::chrome::Haptic;
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, PointerEvent, Synth, Toy};

/// Where it is: La Quebrada, Acapulco, Guerrero (lon, lat).
pub const PLACE: (f64, f64) = (-99.9165, 16.8459);

/// Drawings a second (on twos), and the projector's frames.
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;

const BG: &str = include_str!("bg.wgsl");
const CLIFF: &str = include_str!("cliff.wgsl");
const PRINT: &str = include_str!("print.wgsl");

pub struct Quebrada {
    sea: Sea,
    show: Show,
    sound: sound::Sound,
    painter: Painter,
    /// the painted background and the overlay, made once for the screen
    board: Layer,
    overlay: Layer,
    painted: bool,
    bg: Backdrop,
    cliff: Backdrop,
    /// the drawing the camera photographs: board, cels, overlay, cels
    sheet: Layer,
    print: Backdrop,
    drawn: Option<i64>,
    drawing: i64,
    /// the moment the drawing shows (s)
    at: f64,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    entered: f64,
    entry: Grade,
    cheer: f64,
    /// the fisherman's boat: how far out it is moored (m), and how hard he is rowing to a new mooring
    boat: f64,
    rowing: f64,
}

impl Quebrada {
    fn layout(&self) -> Layout {
        Layout::new(self.size, self.ppp)
    }

    fn make_layers(ctx: &Ctx, size: [u32; 2]) -> (Layer, Layer, Layer) {
        (
            Layer::new(&ctx.gpu, size),
            Layer::new(&ctx.gpu, size),
            Layer::new(&ctx.gpu, size),
        )
    }

    fn params(&self) -> [f32; 8] {
        let l = self.layout();
        [
            l.x0 as f32,
            l.y0 as f32,
            l.k as f32,
            self.ppp as f32,
            0.0,
            0.0,
            0.0,
            0.0,
        ]
    }

    /// Paints the background board and the overlay for this screen.
    fn paint_boards(&mut self, ctx: &mut Ctx) {
        let params = BackdropParams {
            p: self.params(),
            ..Default::default()
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.bg
            .render(&ctx.gpu, &mut enc, &self.board.view, self.size, &params);
        self.cliff
            .render(&ctx.gpu, &mut enc, &self.overlay.view, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
        self.painted = true;
    }

    /// Lays a drawing together under the camera: the board, the sea's cels, the overlay, the cels over it.
    fn draw_sheet(&mut self, ctx: &mut Ctx, d: i64) {
        let l = self.layout();
        let seed = if self.still { 3 } else { d as u64 };
        let m = scene::Moment {
            t: self.at,
            sea: &self.sea,
            show: &self.show,
            entered: self.entered,
            entry: self.entry,
            hold: cove::hold(self.entry),
            cheer: self.cheer,
            boat: self.boat,
            rowing: self.rowing,
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.board.composite(&mut enc, &self.sheet.view);
        {
            let mut ink = Ink::new(&mut self.painter, l, seed);
            scene::back(&mut ink, &m);
        }
        self.painter
            .render(&ctx.gpu, &mut enc, &self.sheet.view, self.size, None);
        self.overlay.composite(&mut enc, &self.sheet.view);
        {
            let mut ink = Ink::new(&mut self.painter, l, seed ^ 0x55);
            scene::front(&mut ink, &m);
        }
        self.painter
            .render(&ctx.gpu, &mut enc, &self.sheet.view, self.size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn react(&mut self, ctx: &mut Ctx, t: f64) {
        for i in 0..self.show.events.len() {
            match self.show.events[i] {
                Event::Push { fall, .. } => {
                    self.sound.hit(sound::Hit::Push { fall: fall as f32 });
                    // the phone buzzes for the reader's own divers, never for the toy's
                    if self.show.playing {
                        ctx.feel(Haptic::Tick);
                    }
                }
                Event::Entry { grade, streak } => {
                    self.entered = t;
                    self.entry = grade;
                    // the held beat: the entry's drawing shows at once and stays a moment
                    self.at = t;
                    self.drawn = None;
                    self.sound.hit(sound::Hit::Entry {
                        grade: grade.code(),
                        streak,
                    });
                    if self.show.playing {
                        ctx.feel(match grade {
                            Grade::White => Haptic::Thud,
                            Grade::Clean => Haptic::Firm,
                            Grade::Shallow => Haptic::Soft,
                        });
                    }
                    if grade == Grade::White {
                        self.cheer = 1.0;
                    }
                }
                Event::Surface { .. } => {}
                Event::Gust => self.sound.hit(sound::Hit::Gust),
                Event::Best => self.sound.hit(sound::Hit::Best),
            }
        }
        self.show.events.clear();
    }

    /// Moves the clock to `t`: on a jump (the first frame on the host's clock, or back from the background)
    /// the sea's, the show's and the drawing's times shift with it, so it takes up where it was.
    fn rebase(&mut self, t: f64) {
        if let Some(gap) = show::jump(self.t, t) {
            self.sea.rebase(gap);
            self.show.rebase(gap);
            self.entered += gap;
            self.at += gap;
        }
        self.t = t;
    }

    /// A point to touch, in points (for the plans and the demo): the sea, well clear of the marks.
    fn sea_pt(&self) -> [f64; 2] {
        let l = self.layout();
        let p = l.px([9.0, 12.0]);
        [p[0] as f64 / self.ppp, p[1] as f64 / self.ppp]
    }
}

impl Toy for Quebrada {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.bg.ready() && self.cliff.ready() && self.print.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let (board, overlay, sheet) = Quebrada::make_layers(ctx, size);
        let bg = Backdrop::new(&ctx.gpu, "quebrada board", BG);
        let cliff = Backdrop::new(&ctx.gpu, "quebrada overlay", CLIFF);
        let print = Backdrop::textured(&ctx.gpu, "quebrada print", PRINT, &sheet.view);
        let mut sea = Sea::new(1);
        sea.run(0.0);
        Ok(Quebrada {
            sea,
            show: Show::new(),
            sound: sound::Sound::default(),
            painter: Painter::new(&ctx.gpu),
            board,
            overlay,
            painted: false,
            bg,
            cliff,
            sheet,
            print,
            drawn: None,
            drawing: 0,
            at: 0.0,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            entered: -100.0,
            entry: Grade::Clean,
            cheer: 0.0,
            boat: cove::boat_mark(show::fall_time(show::LEDGES[0])),
            rowing: 0.0,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        let (board, overlay, sheet) = Quebrada::make_layers(ctx, self.size);
        self.board = board;
        self.overlay = overlay;
        self.print = Backdrop::textured(&ctx.gpu, "quebrada print", PRINT, &sheet.view);
        self.sheet = sheet;
        self.painted = false;
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if e.phase != toy_kit::Phase::Down {
            return;
        }
        // a touch before the first frame, or the first after the background: the clock is the touch's
        self.rebase(e.t.max(self.t));
        let before = self.show.phase;
        self.show.tap(self.t, &self.sea);
        if self.show.events.is_empty() || before == self.show.phase {
            // nothing to send yet: the band answers the touch all the same
            self.sound.hit(sound::Hit::Touch);
            ctx.feel(Haptic::Tick);
        }
        let t = self.t;
        self.react(ctx, t);
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.rebase(t);
        self.sea.run(t);
        self.show.run(t, &self.sea);
        self.react(ctx, t);
        self.cheer = (self.cheer - dt * 0.25).max(0.0);
        let s = &self.sound.0;
        s.churn.set(self.sea.churn(t) as f32);
        let ready = self.show.playing && matches!(self.show.phase, Phase::Ready { .. });
        s.ready.set(if ready { 1.0 } else { 0.0 });
        s.hush.set(if ready { 1.0 } else { 0.0 });
        // the boat rows to the mooring the diver on the ledge must watch
        let want = cove::mooring(&self.show, &self.sea);
        let gap = want - self.boat;
        let step = (6.0 * dt).min(gap.abs());
        self.boat += step * gap.signum();
        self.rowing = if gap.abs() > 0.05 { 1.0 } else { 0.0 };
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        let d = (t * rate).floor() as i64;
        let held = (0.0..cove::hold(self.entry)).contains(&(t - self.entered));
        // the entry's drawing is held: no new drawing until the beat is over
        if !held && (d != self.drawing || self.drawn.is_none()) {
            self.drawing = d;
            self.at = t;
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if !self.painted {
            self.paint_boards(ctx);
        }
        if self.drawn != Some(self.drawing) {
            let d = self.drawing;
            self.draw_sheet(ctx, d);
            self.drawn = Some(d);
        }
        let e = (self.t * FRAMES).floor();
        let k = if self.still { 0.0 } else { 1.0 };
        let mut r = Rng::new(e as u64 ^ 0xCAB0);
        let weave = [
            (r.unit() - 0.5) * 1.6 * self.ppp * k,
            (r.unit() - 0.5) * 1.2 * self.ppp * k,
        ];
        let flicker = 1.0 + 0.04 * (r.unit() - 0.5) * k;
        // a dive into white water: the picture blooms for a moment, as an overexposed frame does
        let since = self.t - self.entered;
        let bloom = if self.entry == Grade::White && (0.0..0.4).contains(&since) && !self.still {
            0.14 * (1.0 - since / 0.4)
        } else {
            0.0
        };
        let flicker = flicker + bloom;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                weave[0] as f32,
                weave[1] as f32,
                flicker as f32,
                (e % 10_000.0) as f32,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
                (1.3 * self.ppp) as f32,
                0.0,
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.print
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(self.show.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.show.restore(saved);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![("sea".to_string(), self.sea_pt())]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        Some(info::Demo::new(
            "Cliff divers. Tap to dive as the big wave passes the boat.",
            // the first touch takes the show over and a diver walks out; the second sends him
            vec![
                info::Stroke::tap(0.5, self.sea_pt()),
                info::Stroke::tap(2.0, self.sea_pt()),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "At La Quebrada in Acapulco the gulch under the cliff is only deep while a swell pours into it. Rocks showing mean it has drained.",
            "From the 35 m platform a dive lasts near three seconds. So when does the diver go? While his wave is still out at sea, passing the fisherman's boat.",
            "Tap to dive. White water hangs a big flag, clean water a small one, the rocks his sandal. The best show stays on the string above.",
            "The rules are above.",
        ]))
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Los cinco cabritos",
            maker: "Bismarck Mier, AVA",
            place: "Mexico City",
            year: 1936,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&sea::RULES, &self.sea.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.sea.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Quebrada);

/// The museum card: the film the toy is drawn after, and the phenomenon's sources (Terra's
/// card reads it before the toy opens).
pub fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Los cinco cabritos",
            "Bismarck Mier, AVA studio, Mexico City, 1936",
            "The first Mexican cartoon in colour: cels over painted backgrounds, printed in two-colour Cinecolor.",
        ).at(-99.13, 19.43)
        .see("Read about Mexican animation", "https://en.wikipedia.org/wiki/Mexican_animation"),
        Exhibit::look(
            "Cinecolor",
            "William Crespinel, Hollywood, 1932",
            "Two films in the camera, one behind the other, printed on both sides of one strip: one side blue-green, the other red-orange.",
        ).at(-118.33, 34.10)
        .see("Read how it worked", "https://en.wikipedia.org/wiki/Cinecolor"),
        Exhibit::sound(
            "Allá en el Rancho Grande",
            "Fernando de Fuentes, Mexico City, 1936",
            "The film that began Mexican cinema's golden age, named for the song sung in it. The band you hear plays in its manner, on an optical track.",
        ).at(-99.13, 19.43)
        .see("Read about the film", "https://en.wikipedia.org/wiki/All%C3%A1_en_el_Rancho_Grande"),
        Exhibit::real(
            "La Quebrada Cliff Divers",
            "Acapulco, since 1934",
            "The gulch is 4.8 to 5.8 m deep as the waves come and go, and a diver goes before his wave arrives.",
        ).here()
        .see("Read about the divers", "https://en.wikipedia.org/wiki/La_Quebrada_Cliff_Divers"),
        Exhibit::place(
            "La Quebrada, Acapulco, Guerrero",
            "Acapulco, on the Pacific",
            "The crowd stands on a path and in a restaurant cut into the far wall. There are shows every day, and at night the divers carry torches.",
        )
        .see("Read about the cliffs", "https://en.wikipedia.org/wiki/La_Quebrada_(Acapulco)"),
    ]
}
