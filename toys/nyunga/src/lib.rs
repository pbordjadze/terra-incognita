//! Nyunga Nyunga (a working title): the fifteen-key mbira of Manicaland, Zimbabwe, played by two as it is
//! taught: kushaura leads on one instrument, kutsinhira answers on the other a pulse behind, in its gaps,
//! and together they make one line neither plays alone. Each half of the screen is one player's mbira in its
//! gourd, the right way up for them; left alone, a pair of puppet hands plays each part. Any key sounds at
//! once under a finger; the key the part plays next catches the lamp, and as you find the part's notes on
//! their pulses the hands give it over to you. A friend across the table takes the other part.
//!
//! It is built and shot as the junkmation of *The Legend of the Sky Kingdom* (Roger Hawkins, Sunrise
//! Productions, Harare, 2003): a set made of found things under one lamp, photographed one exposure at a
//! time, every loose thing nudged between exposures (`set.wgsl`). The sound is the two instruments
//! modelled (`lamella.rs`, `sound.rs`); the instrument and the piece are `music.rs`, the players `band.rs`.

pub mod band;
pub mod hosho;
pub mod lamella;
pub mod music;
pub mod scene;
pub mod sound;

use band::Band;
use sound::Sound;
use toy_kit::backdrop::BackdropParams;
use toy_kit::field::Field;
use toy_kit::seats::Seats;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Mutare, Manicaland, Zimbabwe (lon, lat).
pub const PLACE: (f64, f64) = (32.67, -18.97);

/// Exposures a second: a stop-motion film shot on twos.
const EXPOSURES: f64 = 12.0;

/// The rules, as switches.
pub const RULES: [&str; 3] = [
    "Bottle tops buzz",
    "Gourd resonates",
    "Answer a pulse behind",
];

/// A finger on the keys: its seat, the key under it, when it came down.
#[derive(Clone, Copy, Debug)]
struct Finger {
    id: u64,
    seat: usize,
    key: Option<usize>,
    at: f64,
}

pub struct Nyunga {
    band: Band,
    sound: Sound,
    field: Field,
    cells: Vec<[f32; 4]>,
    seats: Seats,
    fingers: Vec<Finger>,
    on: [bool; 3],
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// the exposure on screen now, and its seed (a touch takes a fresh one at once)
    exposure: i64,
    seed: f32,
    /// the shutter's count: twelve a second
    shot: i64,
    /// when the exposure on screen was taken: everything is posed as it was then
    shot_t: f64,
}

const GRID: [u32; 2] = [16, 4];

impl Nyunga {
    fn points(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ]
    }

    /// A seat's instrument unit and across size (points).
    fn frame_of(&self, s: usize) -> (f64, f64) {
        let size = self.seats.seat(s).size();
        (scene::unit(size), size[0])
    }

    /// A point of seat `s`'s frame (units from its middle and edge) on the screen, in points.
    fn screen(&self, s: usize, q: [f64; 2]) -> [f64; 2] {
        let (unit, across) = self.frame_of(s);
        self.seats
            .seat(s)
            .to_screen([across * 0.5 + q[0] * unit, q[1] * unit])
    }

    /// What a screen point in seat `s` touches.
    fn zone(&self, s: usize, p: [f64; 2]) -> scene::Zone {
        let (unit, across) = self.frame_of(s);
        let l = self.seats.seat(s).to_local(p);
        scene::zone([(l[0] - across * 0.5) / unit, l[1] / unit])
    }

    /// The key under a screen point in seat `s`.
    fn key_at(&self, s: usize, p: [f64; 2]) -> Option<usize> {
        match self.zone(s, p) {
            scene::Zone::Key(k) => Some(k),
            _ => None,
        }
    }

    /// The hosho nearer a screen point (0 on the screen's left or top, 1 on its right or bottom).
    fn hosho_at(&self, p: [f64; 2]) -> usize {
        let pts = self.points();
        let upright = pts[1] >= pts[0];
        usize::from(if upright {
            p[0] > pts[0] * 0.5
        } else {
            p[1] > pts[1] * 0.5
        })
    }

    /// How hard a finger at `p` plucks key `k`: nearer the tip, the longer the lever and the louder.
    fn strength(&self, s: usize, k: usize, p: [f64; 2]) -> f32 {
        let (unit, _) = self.frame_of(s);
        let y = self.seats.seat(s).to_local(p)[1] / unit;
        let a = scene::key_at(k);
        (0.95 - 0.9 * ((y - a.tip).max(0.0) / 0.3)).clamp(0.55, 0.95) as f32
    }

    fn pluck(&mut self, s: usize, k: usize, vel: f32, at: f64) {
        self.band.touch(&self.sound, s, k, vel, at);
        self.fresh_shot(at);
    }

    /// A touch is photographed at once: a fresh exposure.
    fn fresh_shot(&mut self, at: f64) {
        self.shot_t = self.shot_t.max(at);
        self.exposure = self.exposure.wrapping_add(1) % 1_000_000;
        if !self.still {
            self.seed = fresh(self.exposure);
        }
    }

    /// The field: the keys as each instrument's are now, their places, the hands.
    fn fill(&mut self) {
        let t = self.shot_t;
        let still = self.still;
        for m in 0..2 {
            let pl = self.band.players[m];
            let cue = pl.cue.filter(|_| pl.active(t));
            for k in 0..15 {
                let s = self.band.struck[m][k];
                let age = t - s.at;
                // a struck key flares as it is let go, then rings on more quietly
                // seen, a hand's note lights as clearly as a finger's: the loudness shows only a little
                let seen = if s.vel > 0.02 {
                    (0.5 + 0.55 * s.vel as f64).min(1.0)
                } else {
                    0.0
                };
                let ring = if age >= 0.0 {
                    (seen * (0.55 * (-age / 0.8).exp() + 0.45 * (-age / 0.15).exp())).min(1.0)
                } else {
                    0.0
                };
                let mut press = if (0.0..0.09).contains(&age) {
                    1.0 - age / 0.09
                } else {
                    0.0
                };
                if self.fingers.iter().any(|f| f.seat == m && f.key == Some(k)) {
                    press = press.max(0.6);
                }
                let ph = if still {
                    0.25
                } else {
                    fresh(self.exposure * 31 + (m * 15 + k) as i64) as f64
                };
                self.cells[m * 16 + k] = [ring as f32, press as f32, 0.0, ph as f32];
            }
            let rattle: f64 = (0..15)
                .map(|k| self.cells[m * 16 + k][0] as f64)
                .sum::<f64>()
                .min(1.0);
            let jolt = fall(t - self.band.knocked[m].at, 0.12);
            let rattle = (rattle + jolt).min(1.0);
            self.cells[3 * 16 + 6][m] = rattle as f32;
            self.cells[3 * 16 + 6][2 + m] = jolt as f32;
            let h = self.band.shaken[m];
            self.cells[3 * 16 + 7][m] = (h.vel as f64 * fall(t - h.at, 0.1)) as f32;
            for f in 0..3 {
                self.cells[3 * 16 + m * 3 + f] = self.hand(m, f);
            }
            // the part's next key: a chalk arrow climbing to its tip, touching it on its pulse
            self.cells[3 * 16 + 8 + m] = match cue {
                Some((ck, at)) => {
                    let a = scene::key_at(ck);
                    let near = 1.0 - ((at - t) / 0.45).clamp(0.0, 1.0);
                    [a.x as f32, a.tip as f32, near as f32, 1.0]
                }
                None => [0.0; 4],
            };
        }
        for k in 0..15 {
            let a = scene::key_at(k);
            self.cells[2 * 16 + k] = [
                a.x as f32,
                a.w as f32,
                a.tip as f32,
                if a.upper { 1.0 } else { 0.0 },
            ];
        }
    }

    /// Finger `f` of seat `m`'s puppet hands: where its tip is, how hard it presses, how much it is there.
    fn hand(&self, m: usize, f: usize) -> [f32; 4] {
        let t = self.shot_t;
        let ((k0, t0), (k1, t1)) = self.band.finger(m, f, t);
        let a = scene::key_at(k0);
        let b = scene::key_at(k1);
        let over = |a: &scene::KeyAt| [a.x, a.tip + if a.upper { 0.03 } else { 0.05 }];
        let (p0, p1) = (over(&a), over(&b));
        // it stays on the key it played, then travels to the next and lands on its pulse
        let span = (t1 - t0).max(0.05);
        let u = ((t - t0 - 0.06) / (span - 0.1).max(0.02)).clamp(0.0, 1.0);
        let u = u * u * (3.0 - 2.0 * u);
        let press = (-(t - t0).max(0.0) / 0.05).exp() + (-(t1 - t).max(0.0) / 0.04).exp() * 0.5;
        let lift = 0.04 * (u * (1.0 - u) * 4.0);
        // a hand giving the part over lifts off the keys and draws back toward its edge
        let there = self.band.players[m].hands;
        let away = (1.0 - there) / 0.3;
        let back = (away - 1.0).max(0.0) * 0.75;
        [
            (p0[0] + (p1[0] - p0[0]) * u) as f32,
            (p0[1] + (p1[1] - p0[1]) * u - lift * 0.3 - back) as f32,
            (press * (1.0 - away.min(1.0) * 0.7)).min(1.0) as f32,
            there as f32,
        ]
    }

    /// Keys held down long enough to damp them, per instrument.
    fn held(&self) -> [u16; 2] {
        let mut h = [0u16; 2];
        for f in &self.fingers {
            if let Some(k) = f.key {
                if self.t - f.at > 0.25 {
                    h[f.seat.min(1)] |= 1 << k;
                }
            }
        }
        h
    }
}

/// `exp(-age / tau)` from a time on, 0 before it.
fn fall(age: f64, tau: f64) -> f64 {
    if age < 0.0 {
        0.0
    } else {
        (-age / tau).exp()
    }
}

/// A number in 0..1 for an exposure (each exposure's own nudges).
fn fresh(n: i64) -> f32 {
    let x = ((n as f64) * 12.9898 + 78.233).sin() * 43_758.545;
    (x - x.floor()) as f32
}

impl Toy for Nyunga {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.field.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ppp = ctx.ppp.max(0.1);
        let field = Field::new(&ctx.gpu, "nyunga set", GRID, include_str!("set.wgsl"), None);
        let pts = [size[0] as f64 / ppp, size[1] as f64 / ppp];
        // the hands are already playing when it opens, some way into the cycle
        let band = Band::new(-2.4);
        Ok(Nyunga {
            band,
            sound: Sound::default(),
            field,
            cells: vec![[0.0; 4]; (GRID[0] * GRID[1]) as usize],
            seats: Seats::facing(2, pts),
            fingers: Vec::new(),
            on: [true; 3],
            t: 0.0,
            size,
            ppp,
            still: ctx.reduce_motion,
            exposure: 0,
            seed: 0.0,
            shot: 0,
            shot_t: 0.0,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.1);
        self.seats.resize(self.points());
        self.fingers.clear();
        self.seats.lift_all();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let seat = self.seats.finger(&e);
        let p = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                let Some(s) = seat else { return };
                let zone = self.zone(s, p);
                let key = match zone {
                    scene::Zone::Key(k) => Some(k),
                    _ => None,
                };
                match zone {
                    scene::Zone::Key(k) => {
                        let v = self.strength(s, k, p);
                        self.pluck(s, k, v, e.t);
                    }
                    scene::Zone::Wood => {
                        self.band.knock(&self.sound, s, e.t);
                        self.fresh_shot(e.t);
                    }
                    scene::Zone::Floor => {
                        let h = self.hosho_at(p);
                        self.band.shake(&self.sound, h, e.t);
                        self.fresh_shot(e.t);
                    }
                }
                ctx.haptic();
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.len() < 12 {
                    self.fingers.push(Finger {
                        id: e.id,
                        seat: s,
                        key,
                        at: e.t,
                    });
                }
            }
            Phase::Move => {
                let Some(i) = self.fingers.iter().position(|f| f.id == e.id) else {
                    return;
                };
                let f = self.fingers[i];
                let key = self.key_at(f.seat, p);
                // drawn across the keys, each new key it crosses is plucked
                if key != f.key {
                    if let Some(k) = key {
                        self.pluck(f.seat, k, 0.6, e.t);
                    }
                    self.fingers[i].key = key;
                    self.fingers[i].at = e.t;
                }
            }
            Phase::Up | Phase::Cancel => {
                self.fingers.retain(|f| f.id != e.id);
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.band.interlock = self.on[2];
        self.band.run(&self.sound, t, dt.clamp(0.0, 0.5));
        self.sound.tell(t, self.on[0], self.on[1], self.held());
        let rate = if self.still {
            EXPOSURES / 4.0
        } else {
            EXPOSURES
        };
        let shot = (t * rate).floor() as i64;
        // a key struck since the last exposure is photographed at once, so picture and sound agree
        let struck = self
            .band
            .struck
            .iter()
            .flatten()
            .chain(&self.band.shaken)
            .any(|s| s.at > self.shot_t && s.at <= t);
        if shot != self.shot || struck || self.shot_t > t || self.shot_t.is_nan() {
            self.shot = shot;
            self.shot_t = t;
            self.exposure = self.exposure.wrapping_add(1) % 1_000_000;
            self.seed = if self.still {
                0.5
            } else {
                fresh(self.exposure)
            };
        }
        self.fill();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        self.field.upload(&ctx.gpu, &self.cells);
        let flick = if self.still {
            1.0
        } else {
            1.0 + 0.04 * (self.seed - 0.5)
        };
        let upright = self.size[1] >= self.size[0];
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [self.size[0] as f32 * 0.5, self.size[1] as f32 * 0.5],
            p: [
                self.ppp as f32,
                if upright { 1.0 } else { 0.0 },
                self.seed * 97.0,
                flick,
                if self.still { 1.0 } else { 0.0 },
                if self.on[1] { 1.0 } else { 0.0 },
                if self.on[0] { 1.0 } else { 0.0 },
                0.0,
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.field
            .render(&ctx.gpu, &mut enc, target, self.size, &params, true);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let e = self.band.players.map(|p| p.engage);
        Some(format!("{} {}", e[0], e[1]))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f64> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .filter(|x: &f64| x.is_finite())
            .collect();
        if v.len() == 2 {
            for (p, e) in self.band.players.iter_mut().zip(v) {
                p.engage = e.clamp(0.0, 1.0);
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = Vec::new();
        for (s, side) in ["near", "far"].iter().enumerate() {
            for k in 0..15 {
                let a = scene::key_at(k);
                let y = if a.upper { a.tip + 0.04 } else { a.tip - 0.03 };
                out.push((
                    format!("{side}-{}", k + 1),
                    self.screen(s, [a.x, y.max(0.05)]),
                ));
            }
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        // the ghost finger plays the start of the lead part on the near mbira
        let notes = [11u8, 5, 8, 15, 1, 14];
        let taps = notes
            .iter()
            .enumerate()
            .map(|(i, &n)| {
                let a = scene::key_at(music::key(n));
                let y = if a.upper { a.tip + 0.04 } else { a.tip - 0.03 };
                info::Stroke::tap(0.5 + i as f64 * 0.3, self.screen(0, [a.x, y.max(0.05)]))
            })
            .collect();
        Some(info::Demo::new(
            "Two mbira, two parts. Touch a key; follow the chalk arrow.",
            taps,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "The nyunga nyunga mbira of Manicaland, Zimbabwe: fifteen steel keys on a board in a gourd, with bottle tops that buzz.",
            "Two play it. The kushaura leads; the kutsinhira answers a pulse behind, in its gaps.",
            "Touch any key. Play the key the chalk arrow points to, as it gets there, and the hands let the part go to you. A friend can take the far one.",
            "The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "The Legend of the Sky Kingdom",
            maker: "Roger Hawkins",
            place: "Harare",
            year: 2003,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        museum()
    }
}

/// The museum card's labels.
/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "The Legend of the Sky Kingdom",
            "Roger Hawkins, Sunrise Productions, Harare, 2003",
            "Puppets and sets made of junk from a vacant lot, shot a frame at a time on a camera rig built from bicycle parts.",
        ).at(31.05, -17.83)
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/The_Legend_of_the_Sky_Kingdom",
        ),
        Exhibit::sound(
            "The nyunga nyunga mbira",
            "Kwanongoma College, Bulawayo, 1960s, after Jege Tapera",
            "Fifteen keys, numbered 1 to 15 by Dumisani Maraire. Here two instruments are modelled, keys, gourd and bottle tops.",
        ).at(28.58, -20.15)
        .see("Read about it", "https://en.wikipedia.org/wiki/Mbira"),
        Exhibit::real(
            "Teaching the nyunga nyunga mbira",
            "Richard Muranda, University of Pretoria, 2010",
            "Its keyboard note by note, the parts as call and answer, and Kukayiwa's basic chords in Maraire's numbers.",
        ).at(28.23, -25.75)
        .see(
            "Read the thesis",
            "https://repository.up.ac.za/handle/2263/23993",
        ),
        Exhibit::place(
            "Mutare, Manicaland, Zimbabwe",
            "Dumisani Maraire's home town, in the eastern highlands",
            "The nyunga nyunga comes from Manicaland, where it was played for entertainment at social gatherings.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Mutare"),
    ]
}

toy_kit::ios_shell!(Nyunga);
