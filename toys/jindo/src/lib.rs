//! Jindo (a working title): the sea parting between Hoedong on Jindo and the island of Modo, South Jeolla,
//! South Korea. At the lowest spring tides a ridge of sand and shells 2.8 km long comes out of the sea for about
//! an hour, and people walk out on it in rubber boots, with torches, and dig for clams, until the sea comes back
//! over its low middle (`tide.rs`, `walkers.rs`).
//!
//! It is shown as Nam June Paik and Shuya Abe's video synthesizer made a picture (WGBH, Boston, 1969–70), on a set
//! with a magnet held to it, as Paik's Magnet TV (1965) was: three black-and-white cameras on the road (the sea and
//! sky, the sand and Modo, the torches), rescanned off the Wobbulator, whose yokes the audio oscillators swing,
//! coloured by the colouriser's solarising amplifiers, a camera on the monitor feeding the picture back; the
//! broadcast then drawn as scan lines on a colour set, and the reader's finger is the magnet on its glass
//! (`tube.rs`, `tube.wgsl`). The sound is that set and studio's, and a prepared piano (`sound.rs`).
//!
//! A finger: drag down to draw the sea out (up brings it in); hold to send people out from the nearer shore,
//! a tap sends a few. Wherever it touches, the scan lines bow toward it.

pub mod crowd;
pub mod sound;
pub mod tide;
pub mod tube;
pub mod view;
pub mod walkers;

use sound::{Hit, Sound};
use tide::Tide;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use tube::{Pipes, Tube, Uniform};
use view::View;
use walkers::{Heard, Walkers};

/// Where it is: the Hoedong end of the sea road, Jindo (lon, lat).
pub const PLACE: (f64, f64) = (126.355, 34.410);

/// Pictures a second from the studio (NTSC's frames).
const PICTURES: f64 = 30.0;
/// How far a drag the height of the screen moves the sea (m).
const DRAG_RANGE: f64 = 9.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hand {
    /// down, not yet moved or held long
    Undecided,
    /// moving the tide
    Tide,
    /// held: people setting out while it stays
    Hold,
}

#[derive(Clone, Copy, Debug)]
struct Finger {
    id: u64,
    from: [f64; 2],
    last: [f64; 2],
    at: f64,
    hand: Hand,
    /// people owed to the hold (fractional)
    owed: f64,
}

/// The magnet on the set's glass: where (px), how strong now (0..1), and whether a finger holds it there.
#[derive(Clone, Copy, Debug, Default)]
struct Magnet {
    at: [f64; 2],
    s: f64,
    on: bool,
}

pub struct Jindo {
    tide: Tide,
    people: Walkers,
    view: View,
    pipes: toy_kit::later::Later<Pipes>,
    made: Option<Pipes>,
    tube: Tube,
    sound: Sound,
    finger: Option<Finger>,
    magnet: Magnet,
    size: [u32; 2],
    ppp: f64,
    t: f64,
    still: bool,
    /// the studio's last picture (its frame of NTSC's thirty a second), and the oscillators' phases (cycles)
    shot: Option<f64>,
    phase: [f64; 2],
    /// the yokes' swing now (0..1)
    wobble: f64,
}

impl Jindo {
    fn points(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp.max(0.1),
            self.size[1] as f64 / self.ppp.max(0.1),
        ]
    }

    /// A world point on screen, in points.
    fn on_screen(&self, p: [f64; 3]) -> Option<[f64; 2]> {
        let pts = self.points();
        self.view
            .project(p)
            .map(|(q, _)| [q[0] * pts[0], q[1] * pts[1]])
    }

    /// The shore a finger at `e` sends people from: Modo's if it is on the far half of the road.
    fn home_of(&self, x: f64, y: f64) -> u8 {
        let pts = self.points();
        let uv = [x / pts[0].max(1.0), y / pts[1].max(1.0)];
        match self.view.ground(uv, 0.0) {
            Some(g) if g[1] > tide::LENGTH * 0.5 => 1,
            Some(_) => 0,
            // the sky over Modo
            None => 1,
        }
    }

    fn send(&mut self, home: u8, n: usize) {
        self.people.send(home, n, &self.view);
        self.hear(true);
    }

    /// What the people did, to the sound.
    fn hear(&mut self, now: bool) {
        for h in self.people.heard.drain(..) {
            match h {
                Heard::SetOut { near, across } => self.sound.hit(Hit::SetOut {
                    near: near as f32,
                    across: across as f32,
                    now,
                }),
                Heard::Taken => self.sound.hit(Hit::Taken),
            }
        }
    }

    /// The studio's knobs and the set's state, as the shaders take them.
    fn uniform(&self, cam: [u32; 2]) -> Uniform {
        let v = &self.view;
        let f = |a: [f64; 3], w: f64| [a[0] as f32, a[1] as f32, a[2] as f32, w as f32];
        let t = self.t;
        let still = if self.still { 0.0 } else { 1.0 };
        let wob = self.wobble * still;
        let (fh, fv) = self.yokes();
        let srgb = self.made.is_some() && self.tube.srgb;
        let tw = (t % 3600.0) as f32;
        Uniform {
            size: [self.size[0] as f32, self.size[1] as f32],
            cam: [cam[0] as f32, cam[1] as f32],
            right: f(v.right, v.aspect),
            fwd: f(v.fwd, self.tide.level()),
            up: f(v.up, tw as f64),
            yoke: [
                (0.008 + 0.022 * wob) as f32,
                self.phase[0] as f32,
                (fh / 60.0) as f32,
                (0.0015 + 0.010 * wob) as f32,
            ],
            // the continuous wind yoke: a slow, deep bend crawling down the picture
            yoke2: [
                self.phase[1] as f32,
                (fv / 60.0) as f32,
                (0.006 * still) as f32,
                (t * 0.06).fract() as f32,
            ],
            magnet: [
                self.magnet.at[0] as f32,
                self.magnet.at[1] as f32,
                self.magnet.s as f32,
                (64.0 * self.ppp) as f32,
            ],
            knobs: [
                (0.45 + 0.15 * (t * 0.11).sin() * still) as f32,
                (0.58 + 0.12 * (t * 0.083 + 1.0).sin() * still) as f32,
                0.8,
                (0.12 * (t * 0.045).sin() * still) as f32,
            ],
            fb: [
                (0.72 * still) as f32,
                (1.0 - 0.035 * still) as f32,
                0.16,
                1.0 - still as f32,
            ],
            out: [
                if srgb { 1.0 } else { 0.0 },
                cam[1] as f32,
                v.horizon() as f32,
                0.0,
            ],
        }
    }

    /// The yokes' oscillators (Hz): near three and two times the field rate, off it by a little that grows
    /// as the tide runs, so the bends crawl slowly at slack water and quickly when the sea is moving.
    fn yokes(&self) -> (f64, f64) {
        let low = (self.tide.level() / tide::SPRING + 1.0) * 0.5;
        (
            180.0 + 0.15 + 0.35 * low + 2.2 * self.wobble,
            120.0 - 0.1 - 0.25 * low - 1.4 * self.wobble,
        )
    }

    /// Tells the sound what the scene is doing.
    fn tell_sound(&self) {
        let e = &self.sound.ears;
        let (open, _) = self.tide.open();
        let (fh, fv) = self.yokes();
        e.level.set((self.tide.level() / tide::SPRING) as f32);
        e.flow.set((self.tide.rate.abs() / 0.6).min(1.0) as f32);
        e.wobble.set(self.wobble as f32);
        e.yoke_h.set(fh as f32);
        e.yoke_v.set(fv as f32);
        e.picture
            .set((0.35 + 0.3 * open + 0.002 * self.people.w.len() as f64) as f32);
        e.surf.set((0.3 + 2.8 * open * (1.0 - open)) as f32);
    }

    fn finger_down(&mut self, e: &PointerEvent) {
        if self.finger.is_none() {
            self.finger = Some(Finger {
                id: e.id,
                from: [e.x, e.y],
                last: [e.x, e.y],
                at: e.t,
                hand: Hand::Undecided,
                owed: 0.0,
            });
            self.magnet.on = true;
            self.magnet.at = [e.x * self.ppp, e.y * self.ppp];
        }
    }

    fn finger_move(&mut self, e: &PointerEvent) {
        let pts = self.points();
        let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) else {
            return;
        };
        self.magnet.at = [e.x * self.ppp, e.y * self.ppp];
        let moved = (e.x - f.from[0]).hypot(e.y - f.from[1]);
        if f.hand == Hand::Undecided && moved > 12.0 {
            f.hand = Hand::Tide;
        }
        if f.hand == Hand::Tide {
            let dy = e.y - f.last[1];
            self.tide.held = true;
            self.tide.pull(-dy / pts[1].max(1.0) * DRAG_RANGE);
        }
        f.last = [e.x, e.y];
    }

    fn finger_up(&mut self, ctx: &mut Ctx, e: &PointerEvent) {
        let Some(f) = self.finger.filter(|f| f.id == e.id) else {
            return;
        };
        self.finger = None;
        self.magnet.on = false;
        self.tide.held = false;
        if f.hand == Hand::Undecided && e.phase == Phase::Up {
            let home = self.home_of(f.from[0], f.from[1]);
            self.send(home, 4);
            ctx.haptic();
        }
    }
}

impl Toy for Jindo {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        Ok(Jindo {
            tide: Tide::default(),
            people: Walkers::new(),
            view: View::new(size[0] as f64 / size[1] as f64),
            pipes: tube::pipes(&ctx.gpu),
            made: None,
            tube: Tube::new(&ctx.gpu),
            sound: Sound::default(),
            finger: None,
            magnet: Magnet::default(),
            size,
            ppp: ctx.ppp,
            t: 0.0,
            still: ctx.reduce_motion,
            shot: None,
            phase: [0.0, 0.25],
            wobble: 0.0,
        })
    }

    // (the studio's pipelines are made on a thread of their own: tube.rs)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.made.is_some() || self.pipes.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.view = View::new(self.size[0] as f64 / self.size[1] as f64);
        if let Some(p) = self.made.as_ref() {
            self.tube.resize(&ctx.gpu, p, self.size);
        }
        self.shot = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => self.finger_down(&e),
            Phase::Move => self.finger_move(&e),
            Phase::Up | Phase::Cancel => self.finger_up(ctx, &e),
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.t = t;
        // a finger held still: people set out from its shore, five a second
        if let Some(mut f) = self.finger {
            if f.hand == Hand::Undecided && t - f.at > 0.35 {
                f.hand = Hand::Hold;
            }
            if f.hand == Hand::Hold {
                f.owed += dt * 5.0;
                let n = f.owed.floor();
                f.owed -= n;
                if n >= 1.0 {
                    let home = self.home_of(f.from[0], f.from[1]);
                    self.send(home, n as usize);
                }
            }
            self.finger = Some(f);
        }
        self.tide.run(dt);
        self.people.run(&self.tide, dt, &self.view);
        self.hear(false);
        // the yokes swing harder as the sea runs
        let want = (self.tide.rate.abs() / 0.5).min(1.0);
        self.wobble += (want - self.wobble) * (1.0 - (-dt / 0.4).exp());
        let (fh, fv) = self.yokes();
        self.phase[0] = (self.phase[0] + fh * dt).rem_euclid(1.0);
        self.phase[1] = (self.phase[1] + fv * dt).rem_euclid(1.0);
        // the magnet comes onto the glass quickly and is drawn off more slowly
        let (target, tau) = if self.magnet.on {
            (1.0, 0.12)
        } else {
            (0.0, 0.45)
        };
        self.magnet.s += (target - self.magnet.s) * (1.0 - (-dt / tau).exp());
        self.tell_sound();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.made.is_none() {
            self.pipes.wait();
            self.made = self.pipes.take();
        }
        let Some(pipes) = self.made.as_ref() else {
            return;
        };
        self.tube.resize(&ctx.gpu, pipes, self.size);
        self.tube.srgb = ctx.gpu.format.is_srgb();
        let cam = self.tube.cam();
        // a picture for each of NTSC's frames: what it shows depends only on the scene now
        let slot = (self.t * PICTURES).floor();
        let due = self.shot != Some(slot);
        if due {
            crowd::paint(
                &mut self.tube.painter,
                &self.people,
                &self.tide,
                &self.view,
                cam,
                self.t,
            );
            let u = self.uniform(cam);
            self.tube.shoot(&ctx.gpu, pipes, &u);
            self.shot = Some(slot);
        }
        let u = self.uniform(cam);
        self.tube.show(&ctx.gpu, pipes, &u, target);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{}", self.tide.tau))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(tau) = saved.trim().parse::<f64>() {
            self.tide.restore(tau);
            self.people.reset(&self.tide);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = Vec::new();
        let y0 = 40.0;
        let places = [
            ("shore", [tide::centre(y0), y0, tide::crest(y0)]),
            ("road", [tide::centre(700.0), 700.0, tide::crest(700.0)]),
            (
                "modo",
                [
                    tide::centre(tide::LENGTH - 60.0),
                    tide::LENGTH - 60.0,
                    tide::crest(tide::LENGTH - 60.0),
                ],
            ),
            ("sea", [tide::centre(400.0) - 150.0, 400.0, 0.0]),
        ];
        for (name, p) in places {
            if let Some(q) = self.on_screen(p) {
                out.push((name.to_string(), q));
            }
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let pts = self.points();
        let x = pts[0] * 0.3;
        Some(info::Demo::new(
            "Jindo's sea parting. Drag down to lower the tide.",
            vec![info::Stroke::drag(
                0.4,
                2.2,
                [x, pts[1] * 0.42],
                [x, pts[1] * 0.78],
            )],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Off Jindo, in South Korea, the lowest spring tides uncover a ridge of sand 2.8 km long, out to the island of Modo.",
            "What parts the sea? The Moon and the Sun, pulling in line. For about an hour people walk out with torches and dig for clams, then turn back.",
            "Drag down to lower the tide. Hold a shore to send people out.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the Paik–Abe Video Synthesizer",
            maker: "Nam June Paik and Shuya Abe",
            place: "Boston",
            year: 1970,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&tide::RULES, &self.tide.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.tide.on.get_mut(i) {
            *o = on;
        }
    }
}

/// The wall labels: the look, the sound, the real thing and the place.
fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Paik–Abe Video Synthesizer",
            "Nam June Paik and Shuya Abe, Tokyo and Boston, 1969–70",
            "Seven black-and-white cameras coloured live, the picture rescanned off a monitor whose yokes sound bends.",
        )
        .see(
            "See it at the Nam June Paik Art Center",
            "https://njpart.ggcf.kr/collections/249",
        ),
        Exhibit::look(
            "Magnet TV",
            "Nam June Paik, New York, 1965",
            "A seventeen-inch black-and-white set with a magnet resting on it; move the magnet and the picture moves.",
        )
        .see(
            "See it at the Whitney",
            "https://whitney.org/collection/works/6139",
        ),
        Exhibit::sound(
            "Klavier Intégral",
            "Nam June Paik, Wuppertal, 1958–63",
            "A piano prepared with things on its strings; here it plays in the mode of Jindo Arirang.",
        )
        .see(
            "See it at mumok",
            "https://www.mumok.at/en/online-collection/detail/klavier-integral-2637",
        ),
        Exhibit::real(
            "Why the sea parts at Jindo",
            "National Geographic, 2013",
            "The tide's many rhythms fall into step a few days a year, and the low water is lowest.",
        )
        .see(
            "Read the story",
            "https://www.nationalgeographic.com/science/article/130426-jindo-sea-parting-festival-korea-red-tides-science-moses",
        ),
        Exhibit::place(
            "Hoedong-ri, Jindo, South Jeolla",
            "The sea road to Modo-ri, each spring",
            "Jindo County holds its festival on the days of the lowest tides. Boots are sold on the shore.",
        )
        .see(
            "Read Jindo County's page",
            "https://jindo.go.kr/eng/sub.cs?m=39",
        ),
    ]
}

toy_kit::ios_shell!(Jindo);
