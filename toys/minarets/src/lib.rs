//! The Shaking Minarets (a working title): Monar Jonban in Isfahan, the tomb of Amu Abdollah with two
//! minarets on its iwan. Rock one and the other starts to sway: two near-twin towers coupled through the
//! roof between them (`towers.rs`, after the engineers who measured them). The caretaker is up in the left
//! one shaking it for the visitors when it opens, and the bell in the right one rings as it answers. A
//! finger pushes a minaret: tapped in time with its swing it builds up, out of time it calms; held, it
//! rocks it by hand.
//!
//! It is drawn as Esfandiar Ahmadieh made Iran's first animated film, *Molla Nasreddin* (Tehran, 1957): a
//! pencil drawing on white paper for every picture, each laid on the floor and shot a frame at a time with
//! a 16 mm Cine-Kodak Special. Here every sheet is drawn anew in pencil strokes (`pencil.rs`, `scene.rs`,
//! `people.rs`) twelve times a second, each held for two frames, and the camera photographs it
//! (`camera.wgsl`). The sound is a santur the towers play themselves (`music.rs`, `sound.rs`).

pub mod birds;
pub mod music;
pub mod pencil;
pub mod people;
pub mod scene;
pub mod sound;
pub mod towers;

use pencil::{Pencil, Rng, Sheet};
use scene::{Figure, Frame, Pose, AXIS, ROOF, SWAY_DRAWN, TALL};
use towers::Towers;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Monar Jonban, west of Isfahan (lon, lat).
pub const PLACE: (f64, f64) = (51.5961, 32.6563);

/// Drawings a second (on twos: each photographed for two frames of 24).
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;

/// A finger on a tower: which, where it came down (world m), and when.
struct Hold {
    id: u64,
    tower: usize,
    from: [f64; 2],
    at: f64,
    moved: bool,
    /// the tower's top when the finger took hold of it (m), once it has
    base: Option<f64>,
}

pub struct Minarets {
    towers: Towers,
    birds: birds::Birds,
    /// the birds as the sheet now shows them
    flock: Vec<birds::Bird>,
    music: music::Music,
    sound: sound::Sound,
    painter: Painter,
    sheet: Layer,
    camera: Backdrop,
    /// the drawing on the sheet now, and the pose it shows
    drawn: Option<i64>,
    drawing: i64,
    pose: Pose,
    hold: Option<Hold>,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// when the bell last struck (s)
    rang: f64,
}

const CAMERA: &str = include_str!("camera.wgsl");

impl Minarets {
    /// Where the world sits on the sheet for this screen.
    fn layout(&self) -> Sheet {
        let (w, h) = (self.size[0] as f64, self.size[1] as f64);
        // the towers are the picture: the lanterns, a sway's room either side, and the building their
        // footing, the roof at the middle of the screen and the courtyard's edge at the bottom
        let s = (w / 11.0).min(h / 23.4);
        Sheet {
            s,
            origin: [w * 0.5, h * 0.5 + ROOF * s],
            ppp: self.ppp,
            size: [w, h],
            k: scene::VIEW,
        }
    }

    /// The pose of the moving things now, for the next drawing.
    fn pose_now(&self) -> Pose {
        let k = &self.towers.keeper;
        Pose {
            x: [self.towers.t[0].x, self.towers.t[1].x],
            keeper: true,
            effort: k.effort,
            lean: k.lean,
            bell: self.towers.bell.angle,
            ring: (1.0 - (self.t - self.rang) / 0.4).clamp(0.0, 1.0),
        }
    }

    /// Draws the sheet: every mark in pencil, for drawing number `d`.
    fn draw_sheet(&mut self, ctx: &mut Ctx, d: i64) {
        let sheet = self.layout();
        let seed = if self.still { 7 } else { d as u64 };
        let pose = self.pose;
        let mut p = Pencil::new(&mut self.painter, sheet, seed);
        let bottom = sheet.world([0.0, sheet.size[1]])[1];
        // the setting drawn lighter, so the towers are the picture
        p.touch = 0.62;
        people::pine(&mut p, [-9.4, -0.6], 14.2, -0.3);
        people::pine(&mut p, [9.5, -1.0], 13.0, 0.3);
        // the building only carries the towers: pale, open hatching, so the darkest marks are what moves
        p.touch = 0.42;
        p.open = 2.2;
        scene::facade(&mut p);
        p.touch = 1.0;
        p.open = 1.0;
        for i in 0..2 {
            let f = Frame::new(i, pose.x[i]);
            let who = match i {
                0 if pose.keeper => Figure::Keeper(pose.lean),
                0 => Figure::Nobody,
                _ => Figure::Bell(pose.bell),
            };
            scene::minaret(&mut p, f, who);
            match who {
                Figure::Keeper(l) => people::keeper(&mut p, f, l, pose.effort),
                Figure::Bell(a) => people::bell(&mut p, f, a, pose.ring),
                Figure::Nobody => {}
            }
        }
        for b in &self.flock {
            birds::draw(&mut p, b);
        }
        people::courtyard(&mut p, bottom);
        // the visitors: nearer ones lower and larger
        for (x, y, kind) in [
            (-2.5, -0.35, 0u8),
            (-1.8, -0.6, 1),
            (2.4, -0.85, 2),
            (3.1, -0.6, 0),
        ] {
            let tall = if kind == 2 { 1.15 } else { 1.7 } * (1.0 - 0.05 * y);
            people::visitor(&mut p, [x, y], kind, tall);
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            self.sheet.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// The tower a finger at `w` (world m) means: the one it's on, or the nearer.
    fn tower_at(&self, w: [f64; 2]) -> usize {
        usize::from(w[0] > 0.0)
    }

    fn world_of(&self, e: &PointerEvent) -> [f64; 2] {
        self.layout().world([e.x * self.ppp, e.y * self.ppp])
    }

    /// A tower's top on screen, in points (for the plans and the demo).
    fn top_pt(&self, i: usize) -> [f64; 2] {
        let sheet = self.layout();
        let f = Frame::new(i, self.towers.t[i].x);
        let q = sheet.px(f.at([0.0, scene::OPEN[1]]));
        [q[0] / self.ppp, q[1] / self.ppp]
    }
}

impl Toy for Minarets {
    // (its camera's pipeline is made on a thread of its own: toy_kit::backdrop)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "minarets camera", CAMERA, &sheet.view);
        let mut towers = Towers::new();
        // it opens with the caretaker some seconds into his shake: the towers already going
        towers.run(0.0);
        for _ in 0..450 {
            towers.run(0.01);
        }
        towers.events.clear();
        Ok(Minarets {
            towers,
            birds: birds::Birds::new(),
            flock: Vec::new(),
            music: music::Music::default(),
            sound: sound::Sound::default(),
            painter: Painter::new(&ctx.gpu),
            sheet,
            camera,
            drawn: None,
            drawing: 0,
            pose: Pose::default(),
            hold: None,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            rang: -10.0,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "minarets camera", CAMERA, &self.sheet.view);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let w = self.world_of(&e);
        match e.phase {
            Phase::Down => {
                if self.hold.is_none() {
                    self.hold = Some(Hold {
                        id: e.id,
                        tower: self.tower_at(w),
                        from: w,
                        at: e.t,
                        moved: false,
                        base: None,
                    });
                }
            }
            Phase::Move => {
                if let Some(h) = self.hold.as_mut().filter(|h| h.id == e.id) {
                    let dx = w[0] - h.from[0];
                    if !h.moved && (dx.abs() > 0.12 || (w[1] - h.from[1]).abs() > 0.3) {
                        h.moved = true;
                        h.base = None;
                    }
                    if h.moved {
                        // the drawn tower follows the finger: taken where it was, it leans with the hand
                        let base = *h.base.get_or_insert(self.towers.t[h.tower].x);
                        // where the finger took it, the tower moves the cantilever's share of its top
                        let u = ((h.from[1] - ROOF) / TALL).clamp(0.3, 1.0);
                        let share = (u * u * (3.0 - u) / 2.0).max(0.3);
                        let top =
                            (base + dx * scene::VIEW / (SWAY_DRAWN * share)).clamp(-0.14, 0.14);
                        self.towers.hand = Some((h.tower, top));
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                if let Some(h) = self.hold.take() {
                    if h.id != e.id {
                        self.hold = Some(h);
                        return;
                    }
                    self.towers.hand = None;
                    if !h.moved && e.phase == Phase::Up && e.t - h.at < 0.6 {
                        // a tap pushes the tower away from the side it's tapped on
                        let axis = if h.tower == 0 { -AXIS } else { AXIS };
                        let off = h.from[0] - axis;
                        let dir = if off.abs() < 0.2 {
                            -axis.signum()
                        } else {
                            -off.signum()
                        };
                        self.towers.shove(h.tower, dir);
                        ctx.haptic();
                    }
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        // a finger held still on a tower steadies it: the hand eases it upright
        if let Some(h) = self.hold.as_mut().filter(|h| !h.moved && t - h.at > 0.3) {
            let x = self.towers.t[h.tower].x;
            let base = *h.base.get_or_insert(x);
            let k = (-(t - h.at - 0.3) / 0.35).exp();
            self.towers.hand = Some((h.tower, base * k));
        }
        self.towers.run(dt);
        let amp = [self.towers.t[0].amp, self.towers.t[1].amp];
        self.music.play(&self.sound, &self.towers.events, amp);
        if self
            .towers
            .events
            .iter()
            .any(|e| matches!(e, towers::Event::Bell { .. }))
        {
            self.rang = t;
        }
        let up = self.birds.run(dt, amp);
        if up > 0 {
            self.sound.hit(sound::Hit::Flutter { birds: up as f32 });
        }
        self.towers.events.clear();
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        let d = (t * rate).floor() as i64;
        if d != self.drawing || self.drawn.is_none() {
            self.drawing = d;
            self.pose = self.pose_now();
            self.flock.clone_from(&self.birds.b);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.drawing) {
            let d = self.drawing;
            self.draw_sheet(ctx, d);
            self.drawn = Some(d);
        }
        let e = (self.t * FRAMES).floor();
        let mut r = Rng::new(self.drawing as u64 ^ 0xA11CE);
        let k = if self.still { 0.0 } else { 1.0 };
        let reg = [
            r.signed() * 1.3 * self.ppp * k,
            r.signed() * 1.0 * self.ppp * k,
        ];
        let turn = r.signed() * 0.0012 * k;
        let mut f = Rng::new(e as u64 ^ 0xF11C);
        let flicker = 1.0 + 0.035 * f.signed() * k;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                reg[0] as f32,
                reg[1] as f32,
                turn as f32,
                (e % 100_000.0) as f32,
                (self.drawing.rem_euclid(997)) as f32 * 0.37,
                flicker as f32,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let t = &self.towers.t;
        Some(format!("{} {} {} {}", t[0].x, t[0].v, t[1].x, t[1].v))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f64> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .filter(|x: &f64| x.is_finite())
            .collect();
        if v.len() == 4 {
            for i in 0..2 {
                self.towers.t[i].x = v[2 * i].clamp(-towers::X_MAX, towers::X_MAX);
                self.towers.t[i].v = v[2 * i + 1].clamp(-towers::V_MAX, towers::V_MAX);
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = Vec::new();
        for (i, name) in ["left", "right"].iter().enumerate() {
            let q = self.top_pt(i);
            out.push((name.to_string(), q));
            // a point just to the tower's left, where a tap pushes it right
            let side = [q[0] - 14.0, q[1] + 30.0];
            out.push((format!("{name}-side"), side));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let q = self.top_pt(0);
        let at = [q[0] - 14.0, q[1] + 30.0];
        let period = 1.0 / towers::F0;
        let taps = (0..5)
            .map(|k| info::Stroke::tap(0.4 + k as f64 * period, at))
            .collect();
        Some(info::Demo::new(
            "Tap a minaret in time; the other answers.",
            taps,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "At Monar Jonban in Isfahan, shake one minaret and the other starts to sway.",
            "The towers are near twins, each swaying about twice a second, and the roof between them carries the sway across.",
            "The rules are above.",
            "Tap one in time with its swing to build it up; out of time, you calm it.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Molla Nasreddin",
            maker: "Esfandiar Ahmadieh",
            place: "Tehran",
            year: 1957,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&towers::RULES, &self.towers.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.towers.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Minarets);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Molla Nasreddin",
            "Esfandiar Ahmadieh, Tehran, 1957",
            "Iran's first animated film. Pencil drawings on white paper, shot one at a time on a 16 mm Cine-Kodak Special.",
        ).at(51.39, 35.70)
        .see(
            "Read about it at Cinema Iranica",
            "https://cinema.iranicaonline.org/article/unsuccessful-efforts-historical-assessment-of-iranian-animation-2-2/",
        ),
        Exhibit::sound(
            "Golha",
            "Davud Pirnia, Radio Tehran, 1956–79",
            "Persian classical music made for the radio. Here, a santur in Avaz-e Esfahan on a 16 mm optical track.",
        ).at(51.39, 35.70)
        .see("Visit the Golha archive", "https://www.golha.co.uk/"),
        Exhibit::real(
            "On the Vibration Mechanism of Menar-Jonban",
            "N. and M. Hosseinzadeh, IIEES, Tehran, 2012",
            "They put accelerometers on both towers: about 2 Hz, 5% damping, and a third of the sway crosses the roof.",
        ).at(51.39, 35.70)
        .see(
            "Read the paper",
            "https://www.iitk.ac.in/nicee/wcee/article/WCEE2012_2856.pdf",
        ),
        Exhibit::place(
            "Monar Jonban, Isfahan, Iran",
            "On the western side of the city, among tall pines",
            "Only the caretaker climbs the towers now. Come at one of his set times and watch him shake one.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Monar_Jonban"),
    ]
}
