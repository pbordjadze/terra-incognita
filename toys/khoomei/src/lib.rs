//! Khoomei (a working title): Tuvan throat singing on the steppe by Kyzyl. One voice makes two sounds,
//! a drone from the folds and a whistle the mouth picks out of the drone's own overtones, by merging two
//! of its resonances until only one harmonic gets through (`tract.rs`, after Bergevin et al. 2020). It
//! opens with a singer singing his phrases (`singer.rs`): sygyt, khoomei, kargyraa, a breath between. A
//! finger held in the sky takes his mouth, its height the overtone; held on the ground, kargyraa's vowel,
//! an octave down; a second finger is the second singer.
//!
//! It is shot as Nikolai Voinov made his paper sound at the Moscow Film Factory's cartoon studio (1931–34):
//! the wave cut from paper as combs of teeth, the louder the taller, photographed a frame at a time on an
//! animation stand. Here each harmonic the singers make is a paper comb in the sky, its teeth as tall as
//! that harmonic is loud, and the steppe and the singers are cut paper on the same stand
//! (`stand.wgsl`). The sound is printed as a variable-area track down the frame's edge and read back
//! (`track.rs`), and the picture shows that very track.

pub mod singer;
pub mod sound;
pub mod track;
pub mod tract;

use singer::{Choir, Finger};
use sound::Ears;
use std::sync::Arc;
use toy_kit::backdrop::BackdropParams;
use toy_kit::field::Field;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use track::Scope;
use tract::F0;

/// Where it is: the steppe by Kyzyl, Tuva, where the Biy-Khem and Kaa-Khem meet as the Yenisei (lon, lat).
pub const PLACE: (f64, f64) = (94.45, 51.72);

/// The film's frames a second.
const FPS: f64 = 24.0;
/// The track's cells a frame, and the field's width.
const CELLS: u32 = 512;
/// The horizon and the top rung (fractions of the height).
const HORIZON: f64 = 0.71;
const SKY_TOP: f64 = 0.075;
/// The rungs: half-harmonics from 2.5 (just above the hills) to 15.5 (the top).
const RUNG_LO: f64 = 2.5;
const RUNG_HI: f64 = 15.5;

const STAND: &str = include_str!("stand.wgsl");

/// The rules as switches.
const RULES: [&str; 3] = [
    "The tongue picks out a whistle",
    "The throat hums",
    "A low growl joins in",
];

pub struct Khoomei {
    choir: Choir,
    ears: Arc<Ears>,
    scope: Arc<Scope>,
    field: Field,
    cells: Vec<[f32; 4]>,
    widths: Vec<f32>,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    t: f64,
    /// the film's frame now, when the next is due, and whether a touch asked for one at once
    frame: u64,
    next: f64,
    now_frame: bool,
    frame_t: f64,
    /// each finger's last event (its slot's, as `touch`), so a move's speed is measured from that finger's own
    /// last event, not the other singer's
    last_move: [f64; 2],
    /// each singer's last finger: its id, where it is (points), and whether it is on the ground
    touch: [(u64, [f64; 2], bool); 2],
}

impl Khoomei {
    /// The bottom rung's height on the screen (fraction): kept clear of the hills.
    fn rung_bottom() -> f64 {
        HORIZON - 0.07
    }

    /// A finger's height (points) as the mouth's frequency, and whether it is on the ground.
    fn hz_at(&self, y_pt: f64) -> (f32, bool) {
        let h = self.size[1] as f64 / self.ppp;
        let y = y_pt / h.max(1.0);
        if y > HORIZON {
            // the ground: kargyraa's vowel, 820 Hz just under the horizon to 300 at the foot
            let u = ((y - HORIZON) / (1.0 - HORIZON)).clamp(0.0, 1.0);
            return ((820.0 - 520.0 * u) as f32, true);
        }
        let bottom = Self::rung_bottom();
        let n = RUNG_LO + (bottom - y) / (bottom - SKY_TOP) * (RUNG_HI - RUNG_LO);
        ((n.clamp(2.2, 16.0) * F0 as f64) as f32, false)
    }

    /// Where on the screen (points) harmonic `n` of the drone sits.
    fn y_of(&self, n: f64) -> f64 {
        let h = self.size[1] as f64 / self.ppp;
        let bottom = Self::rung_bottom();
        let span = (bottom - SKY_TOP) / 13.0;
        (bottom - (n - RUNG_LO) * span) * h
    }

    fn x_mid(&self) -> f64 {
        self.size[0] as f64 / self.ppp * 0.55
    }

    /// The field's cells: the track, the combs and the poses.
    fn fill(&mut self) {
        self.scope.read(1.0 / FPS as f32, &mut self.widths);
        for (c, w) in self.cells.iter_mut().zip(&self.widths) {
            *c = [*w, 0.0, 0.0, 0.0];
        }
        let row = CELLS as usize;
        for c in &mut self.cells[row..] {
            *c = [0.0; 4];
        }
        for (k, db) in self.choir.combs.iter().enumerate() {
            self.cells[row + k] = [*db, 0.0, 0.0, 0.0];
        }
        // the loudest comb, laid last so its teeth stand over the strip above
        let loud = (5..=31usize)
            .filter(|&k| self.choir.combs[k] > -40.0)
            .max_by(|&a, &b| self.choir.combs[a].total_cmp(&self.choir.combs[b]))
            .map_or(-1.0, |k| k as f32);
        self.cells[row + 40] = [loud, 0.0, 0.0, 0.0];
        let voiced = if self.choir.rules.folds { 1.0 } else { 0.0 };
        self.cells[row + 44] = [voiced, 0.0, 0.0, 0.0];
        // the drone's strength, that the quiet strips tremble with
        let drone = self.choir.s[0].amp.max(self.choir.s[1].amp) * voiced;
        self.cells[row + 55] = [drone, 0.0, 0.0, 0.0];
        // a finger on the ground: where (in the stand's units, the height 1) and how loud its singer is
        let h_pt = self.size[1] as f64 / self.ppp;
        for (i, (_, at, ground)) in self.touch.iter().enumerate() {
            let s = &self.choir.s[i];
            // (only the finger's own sound and its release: not the song he takes back later)
            let fingered = s.finger.is_some() || s.since_up < singer::RELEASE;
            let a = if *ground && fingered { s.amp } else { 0.0 };
            let c = row + 56 + 3 * i;
            self.cells[c] = [(at[0] / h_pt.max(1.0)) as f32, 0.0, 0.0, 0.0];
            self.cells[c + 1] = [(at[1] / h_pt.max(1.0)) as f32, 0.0, 0.0, 0.0];
            self.cells[c + 2] = [a, 0.0, 0.0, 0.0];
        }
        // how much of each comb is the second singer's
        for (k, v) in self.choir.second.iter().enumerate() {
            self.cells[row + 64 + k] = [*v, 0.0, 0.0, 0.0];
        }
        for (i, base) in [(0usize, 45usize), (1, 50)] {
            let s = &self.choir.s[i];
            let m = s.mouth;
            let a = s.amp.max(s.breath * 1.6).min(1.0);
            let vowel = ((m.focus - 280.0) / 540.0).clamp(0.0, 1.0);
            let open =
                a * (m.karg * (0.35 + 0.65 * vowel) + (1.0 - m.karg) * (0.3 - 0.25 * m.sharp));
            // the head goes up with the note: the higher the harmonic, the higher his chin
            let pitch = ((m.focus / F0 - 5.0) / 8.0).clamp(0.0, 1.0);
            let lift = s.amp * m.sharp.max(0.3) * (1.0 - m.karg) * (0.25 + 0.75 * pitch);
            let lean = s.amp * m.karg;
            self.cells[row + base] = [open, 0.0, 0.0, 0.0];
            self.cells[row + base + 1] = [lift, 0.0, 0.0, 0.0];
            self.cells[row + base + 2] = [lean, 0.0, 0.0, 0.0];
            // the strip he is singing, for his thread: the focus as a half-harmonic of the drone
            let k = (2.0 * m.focus / F0).round().clamp(5.0, 31.0);
            self.cells[row + base + 3] = [k, 0.0, 0.0, 0.0];
            self.cells[row + base + 4] = [s.amp, 0.0, 0.0, 0.0];
        }
    }
}

impl Toy for Khoomei {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let field = Field::new(&ctx.gpu, "khoomei stand", [CELLS, 2], STAND, None);
        let mut choir = Choir::new();
        let ears = Arc::new(Ears::default());
        choir.tell(&ears);
        Ok(Khoomei {
            choir,
            ears,
            scope: Scope::new(),
            field,
            cells: vec![[0.0; 4]; (CELLS * 2) as usize],
            widths: vec![0.5; CELLS as usize],
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            t: 0.0,
            frame: 0,
            next: 0.0,
            now_frame: true,
            frame_t: 0.0,
            last_move: [0.0; 2],
            touch: [(u64::MAX, [0.0; 2], false); 2],
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.field.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.now_frame = true;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        let (hz, ground) = self.hz_at(e.y);
        match e.phase {
            Phase::Down => {
                let f = Finger {
                    id: e.id,
                    hz,
                    ground,
                    speed: 0.0,
                    still: 0.0,
                };
                if let Some(i) = self.choir.down(f) {
                    self.touch[i] = (e.id, [e.x, e.y], ground);
                    self.last_move[i] = e.t;
                    // heard in the next block, seen in the next frame
                    self.choir.tell(&self.ears);
                    self.now_frame = true;
                }
            }
            Phase::Move => {
                let Some(i) = self.touch.iter().position(|t| t.0 == e.id) else {
                    return;
                };
                let dt = (e.t - self.last_move[i]).clamp(1e-3, 0.1) as f32;
                self.last_move[i] = e.t;
                // (told to the sound with the frame's update: a storm of moves costs nothing more)
                self.choir.moved(e.id, hz, ground, dt);
                self.touch[i] = (e.id, [e.x, e.y], ground);
            }
            Phase::Up | Phase::Cancel => {
                self.choir.up(e.id);
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.choir.run(dt.clamp(0.0, 0.25));
        self.choir.tell(&self.ears);
        let wind = 0.5 + 0.5 * (t * 0.11).sin() * (t * 0.037).cos();
        self.ears.wind.set(wind as f32);
        if self.now_frame || t >= self.next || t + 1.0 < self.frame_t {
            self.now_frame = false;
            self.frame = self.frame.wrapping_add(1);
            self.next = t + 1.0 / FPS;
            self.frame_t = t;
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        self.fill();
        self.field.upload(&ctx.gpu, &self.cells);
        let still = if self.still { 1.0 } else { 0.0 };
        let shown = if self.still { 0.0 } else { self.frame_t };
        let params = BackdropParams {
            time: (shown % 10_000.0) as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (self.frame % 100_000) as f32,
                still,
                HORIZON as f32,
                SKY_TOP as f32,
                self.choir.s[0].lungs,
                self.choir.s[1].lungs,
                self.choir.heard[0],
                self.choir.heard[1],
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.field.render(
            &ctx.gpu,
            &mut enc,
            target,
            [ctx.width, ctx.height],
            &params,
            true,
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(Box::new(sound::Sound::new(
            self.ears.clone(),
            self.scope.clone(),
        )))
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let x = self.x_mid();
        let mut out: Vec<(String, [f64; 2])> = [6.0, 8.0, 9.0, 10.0, 12.0, 13.0]
            .iter()
            .map(|&n| (format!("h{n}"), [x, self.y_of(n)]))
            .collect();
        let h = self.size[1] as f64 / self.ppp;
        out.push(("ground".into(), [x * 0.6, h * 0.8]));
        out.push(("ground-low".into(), [x * 0.6, h * 0.93]));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let x = self.x_mid();
        let a = [x, self.y_of(8.0)];
        let b = [x, self.y_of(12.0)];
        Some(info::Demo::new(
            "Throat singers in Tuva. Hold the sky and slide to sing.",
            vec![info::Stroke {
                start: 0.4,
                seconds: 3.2,
                path: vec![a, a, b, b, a],
            }],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "One singer, two notes at once, on the steppe by Kyzyl in Tuva. How?",
            "The throat holds a drone. The tongue narrows the mouth until one of the drone's own overtones rings out, so the tune is never out of tune.",
            "Hold the sky and slide to sing. Hold the ground for kargyraa, an octave down. Two fingers, two singers.",
            "The rules are above.",
        ]))
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "paper sound",
            maker: "Nikolai Voinov",
            place: "Moscow Film Factory",
            year: 1932,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        let r = self.choir.rules;
        toy_kit::switches::Switch::all(&RULES, &[r.merge, r.folds, r.false_folds])
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        let r = &mut self.choir.rules;
        match i {
            0 => r.merge = on,
            1 => r.folds = on,
            2 => r.false_folds = on,
            _ => {}
        }
        self.choir.tell(&self.ears);
    }
}

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Paper sound",
            "Nikolai Voinov, Moscow Film Factory, 1931–34",
            "He cut sound waves from paper as combs of teeth, the louder the taller, and shot them a frame at a time.",
        ).at(37.62, 55.75)
        .see("Read about him", "https://archiv.ima.or.at/en/nikolai-voinov/"),
        Exhibit::sound(
            "Tuva: Voices from the Center of Asia",
            "Eduard Alekseev, Zoya Kirgiz and Ted Levin, 1990",
            "Khoomei, sygyt and kargyraa recorded in Tuva, the first Tuvan album issued in the West.",
        ).here()
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/Theodore_Levin_(ethnomusicologist)",
        ),
        Exhibit::real(
            "Overtone focusing in biphonic Tuvan throat singing",
            "Bergevin and colleagues, eLife, 2020",
            "MRI of a singer's mouth: the tongue merges two resonances into one sharp peak, and one overtone sings.",
        ).at(-79.50, 43.77)
        .see("Read the paper", "https://pmc.ncbi.nlm.nih.gov/articles/PMC7064340/"),
        Exhibit::place(
            "Kyzyl, Tuva, Russia",
            "Where the Great and Little Yenisei meet",
            "Every two years throat singers come to Kyzyl's khoomei festival to compete. Go and listen.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Kyzyl"),
    ]
}

toy_kit::ios_shell!(Khoomei);
