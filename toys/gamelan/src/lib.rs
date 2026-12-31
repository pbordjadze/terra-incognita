//! The Gamelan (a working title): a Javanese village gamelan in Yogyakarta playing a lancaran in slendro,
//! the colotomic cycle going round (kethuk, kenong, kempul, and the gong ageng at the end of each sixteen
//! beats) while the sarons carry the balungan and the kendhang leads, slowing the piece to irama tanggung
//! and back (`cycle.rs`). Up to four people sit round the phone, each at an edge with an instrument drawn
//! upright for them: the saron, the gongs, the kenong and kethuk, the kendhang (`play.rs`). A tap plays your
//! instrument's next stroke, its note chosen by the cycle, so only your timing is yours; the toy plays every
//! seat no one is playing. A match is one performance, its three passages each held or lost by the table.
//!
//! It is painted the way Central Java's gambar kaca was: on the back of a pane of glass, the outlines and
//! finishing touches first and the flat colours behind them, seen from the front through the glass
//! (`pane.rs`, `scene.rs`, `glass.wgsl`). Every instrument's sound is its struck body's modes rung by its
//! beater (`modes.rs`, `sound.rs`).

pub mod cycle;
pub mod instruments;
pub mod modes;
pub mod pane;
pub mod play;
pub mod scene;
pub mod sound;

use cycle::{Cycle, Inst, Part, Stroke, PARTS};
use pane::{Brush, Pane};
use play::{Pieces, Table};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::rounds::{Event, Outcome, Stage};
use toy_kit::seats::Seats;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Yogyakarta, Java (lon, lat).
pub const PLACE: (f64, f64) = (110.3695, -7.7956);

/// The switches: the rules of the instruments and the music.
pub const RULES: [&str; 3] = [
    "Damp each note",
    "Gongs shimmer",
    "The drum can halve the tempo",
];

const GLASS: &str = include_str!("glass.wgsl");
/// How far ahead the sound is told of a stroke (s).
const AHEAD: f64 = 0.12;
/// How long before its stroke a piece's rays begin (s).
const CUE: f64 = 0.6;

pub struct Gamelan {
    cycle: Cycle,
    table: Table,
    seats: Seats,
    pieces: Pieces,
    sound: sound::Sound,
    pane: Pane,
    brush: Brush,
    glass: Backdrop,
    told: Vec<Stroke>,
    /// the toy's own strokes told to the sound but not yet shown
    coming: Vec<(f64, Inst)>,
    scratch: Vec<Stroke>,
    bloom: [f32; 16],
    /// where fingers came down lately (points), how long ago, whether they struck dead, and their seat
    touches: [([f32; 2], f32, bool, usize); 8],
    /// dead strokes lately, for the wheel: where round the gongan, how long ago, whose seat
    misses: [(f32, f32, usize); 4],
    /// the pace last frame, and how long since the drum last changed it (s): the musicians glance at it
    irama: cycle::Irama,
    call: f32,
    lotus: f32,
    on: [bool; 3],
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

impl Gamelan {
    fn points(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ]
    }

    /// The beat position of a moment `at` on the toy's clock: a touch comes before the frame's update, so
    /// one after the last update is that far ahead of the beat it shows (judged by its own time).
    fn pos_at(&self, at: f64) -> f64 {
        let back = (self.t - at).clamp(-0.1, 0.25);
        self.cycle.beat - back / self.cycle.dur
    }

    /// The saron's key under a finger (`xy`, points), as the stroke a dead touch lands on: the mallet comes
    /// down on the key the finger is on, still held by the damping hand.
    fn key_under(&self, xy: [f64; 2]) -> Inst {
        let s = self.seats.seat(Part::Saron.index());
        let u = s.to_local(xy)[0] / s.size()[0].max(1.0);
        // seven keys across 84% of the width from 8% (instruments.rs); the five notes on keys 1 to 5
        let k = (((u - 0.08) / 0.12).floor() as i64).clamp(1, 5) as usize;
        Inst::Saron([1, 2, 3, 5, 6][k - 1], 0)
    }

    fn rules_to_sound(&mut self) {
        self.pieces.damp = self.on[0];
        self.pieces.ombak = self.on[1];
        self.sound.rules(sound::Rules {
            damp: self.on[0],
            ombak: self.on[1],
        });
    }

    /// A finger came down in seat `part`.
    fn strike(&mut self, ctx: &mut Ctx, part: Part, at: f64, xy: [f64; 2]) {
        let starting = matches!(self.table.m.stage(), Stage::Ready | Stage::Won { .. });
        let took = self.table.m.touch(at);
        if took && starting && self.table.m.playing() {
            self.cycle.play_match();
            for p in &mut self.table.players {
                *p = Default::default();
            }
            self.table.players[part.index()].joined = true;
        }
        let pos = self.pos_at(at);
        let touched = self.table.touch(&self.cycle, part, pos);
        let (inst, dead) = match touched.stroke {
            Some(s) => (s.inst, false),
            None if part == Part::Saron => (self.key_under(xy), true),
            None => (touched.dead, true),
        };
        self.sound.hit(sound::Hit {
            inst,
            delay: 0.0,
            vel: touched.vel,
            dead,
        });
        // the stroke the toy would have played with it goes with it (the saron's demung is the toy's own)
        self.pieces.of(inst, |p| {
            p.since = 0.0;
            p.dead = dead;
        });
        // the oldest mark of a finger gives way to this one
        if let Some(m) = self.touches.iter_mut().max_by(|a, b| a.1.total_cmp(&b.1)) {
            *m = ([xy[0] as f32, xy[1] as f32], 0.0, dead, part.index());
        }
        if dead {
            let round =
                ((pos + 1.0).rem_euclid(cycle::GONGAN as f64) / cycle::GONGAN as f64) as f32;
            if let Some(m) = self.misses.iter_mut().max_by(|a, b| a.1.total_cmp(&b.1)) {
                *m = (round, 0.0, part.index());
            }
        }
        if let Some(s) = touched.stroke {
            if self.table.m.playing() {
                let k = (cycle::keteg(s.pos.round() as i64) - 1) as usize;
                self.bloom[k] = 1.0;
            }
        }
        ctx.haptic();
    }

    fn cues(&mut self) {
        for part in PARTS {
            self.scratch.clear();
            let ahead = CUE / self.cycle.dur.max(0.2);
            self.cycle.part_between(
                part,
                self.cycle.beat,
                self.cycle.beat + ahead,
                &mut self.scratch,
            );
            if let Some(s) = self.scratch.first().copied() {
                let lit = (1.0 - (s.pos - self.cycle.beat) / ahead).clamp(0.0, 1.0) as f32;
                let lit = if self.hot(part) { lit } else { lit * 0.32 };
                self.pieces.cue(s.inst, |p| p.lit = p.lit.max(lit));
                if part == Part::Saron {
                    self.pieces.mallet.1 = lit;
                }
            }
        }
    }

    /// Whether a seat's cues show in its colour: a person plays it, or (before anyone has joined) it is
    /// the saron, the seat upright for one person holding the phone, inviting them.
    fn hot(&self, part: Part) -> bool {
        !self.table.toys(part) || (part == Part::Saron && PARTS.iter().all(|&p| self.table.toys(p)))
    }

    /// How a seat's instrument is painted this frame.
    fn look(&self, i: usize) -> scene::Look {
        // the musicians bow on each beat, through its first third
        let ph = self.cycle.beat.rem_euclid(1.0) as f32;
        // and deeper as the gong ageng sounds, ending the gongan
        let gong = (1.0 - self.pieces.gong.since / 0.8).clamp(0.0, 1.0) * 1.8;
        let nod = if self.still {
            0.0
        } else {
            (std::f32::consts::PI * (ph / 0.34).min(1.0))
                .sin()
                .max(gong)
        };
        // when the drum changes the pace, the others glance at it (the drummer at the gong) for a while
        let glance = if self.call < 2.5 && !self.still {
            let at = if PARTS[i] == Part::Kendhang {
                self.spot(Part::Gong)
            } else {
                self.spot(Part::Kendhang)
            };
            let s = self.seats.seat(i);
            let u = s.to_local(at)[0] / s.size()[0].max(1.0);
            ((u - 0.5) * 3.0).clamp(-1.0, 1.0) as f32
        } else {
            0.0
        };
        scene::Look {
            col: scene::SEAT[i],
            coat: scene::COAT[i],
            toy: !self.hot(PARTS[i]),
            nod,
            glance,
        }
    }

    fn passages(&mut self) {
        let ended: Vec<usize> = std::mem::take(&mut self.cycle.ended);
        for section in ended {
            if self.table.m.playing() {
                let held = self.table.passage();
                self.table.point(held);
                if !held {
                    self.cycle.alone();
                } else if section == 1 {
                    self.cycle.suwuk();
                }
            } else {
                self.table.passage();
            }
        }
        for e in self.table.m.take_events() {
            if let Event::Won(Outcome::Table { held: true }) = e {
                self.lotus = 1.0;
            }
        }
    }

    fn seat_frame(&self, i: usize) -> ([f64; 2], [f64; 2], [f64; 2]) {
        let s = self.seats.seat(i);
        let k = self.ppp;
        let o = s.to_screen([0.0, 0.0]);
        let x = s.to_screen([1.0, 0.0]);
        let y = s.to_screen([0.0, 1.0]);
        (
            [o[0] * k, o[1] * k],
            [(x[0] - o[0]) * k, (x[1] - o[1]) * k],
            [(y[0] - o[0]) * k, (y[1] - o[1]) * k],
        )
    }

    /// Where each instrument sits (points), for plans and the demo.
    fn spot(&self, part: Part) -> [f64; 2] {
        let s = self.seats.seat(part.index());
        let [w, d] = s.size();
        let q = match part {
            Part::Saron => [w * 0.5, d * 0.55],
            Part::Gong => [w * 0.5, d * 0.47],
            Part::Kenong => [w * 0.4, d * 0.3],
            Part::Kendhang => [w * 0.45, d * 0.3],
        };
        s.to_screen(q)
    }

    fn wheel_r(&self) -> f32 {
        let [w, h] = self.points();
        (w.min(h) * 0.21) as f32
    }

    fn paint(&mut self) {
        let wheel_r = self.wheel_r();
        let looks = [0, 1, 2, 3].map(|i| self.look(i));
        let toy = PARTS.map(|p| self.table.toys(p));
        let b = &mut self.brush;
        b.clear();
        let [w, h] = [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ];
        let k = self.ppp;
        // the middle first (its wheel lies over the seats' inner edges), and before it the fingers' marks
        b.frame([0.0, 0.0], [k, 0.0], [0.0, k]);
        for &(q, since, dead, seat) in &self.touches {
            scene::finger(b, q, since, dead, scene::SEAT[seat.min(3)]);
        }
        let held = self.table.m.held().0;
        let density = if self.cycle.irama == cycle::Irama::Tanggung {
            2
        } else {
            1
        };
        scene::wheel(
            b,
            &scene::Wheel {
                c: [(w * 0.5) as f32, (h * 0.5) as f32],
                r: wheel_r,
                at: self.cycle.round() as f32,
                bloom: &self.bloom,
                held,
                density,
                lotus_open: self.lotus,
                toy,
                misses: &self.misses,
            },
        );
        // each seat's buds (the table's passages held), then its instrument
        for i in 0..4 {
            let seat = *self.seats.seat(i);
            for m in toy_kit::rounds::tally(&seat, held, 3, 14.0, 16.0) {
                let q = m.at;
                self.brush.frame([0.0, 0.0], [k, 0.0], [0.0, k]);
                scene::bud(&mut self.brush, [q[0] as f32, q[1] as f32], m.won);
            }
            let (o, ex, ey) = self.seat_frame(i);
            let b = &mut self.brush;
            b.frame(o, ex, ey);
            let size = seat.size();
            let size = [size[0] as f32, size[1] as f32];
            let p = &self.pieces;
            let look = &looks[i];
            match PARTS[i] {
                Part::Saron => instruments::saron(b, size, &p.keys, p.mallet, look),
                Part::Gong => instruments::gongs(b, size, &p.gong, &p.kempul, p.ombak, look),
                Part::Kenong => instruments::kenongs(b, size, &p.kenong, &p.kethuk, p.ombak, look),
                Part::Kendhang => instruments::kendhang(b, size, &p.heads, look),
            }
        }
        let b = &mut self.brush;
        b.frame([0.0, 0.0], [k, 0.0], [0.0, k]);
        scene::night(
            b,
            [w as f32, h as f32],
            [(w * 0.5) as f32, (h * 0.5) as f32],
            7.0,
        );
    }
}

impl Toy for Gamelan {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.glass.ready()
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let pane = Pane::new(&ctx.gpu, size);
        let glass = Backdrop::textured(&ctx.gpu, "gamelan glass", GLASS, &pane.layer.view);
        let pts = [size[0] as f64 / ctx.ppp, size[1] as f64 / ctx.ppp];
        let mut g = Gamelan {
            cycle: Cycle::new(),
            table: Table::new(),
            seats: Seats::facing(4, pts),
            pieces: Pieces::default(),
            sound: sound::Sound::default(),
            pane,
            brush: Brush::new(),
            glass,
            told: Vec::with_capacity(128),
            coming: Vec::with_capacity(256),
            scratch: Vec::with_capacity(64),
            bloom: [0.0; 16],
            touches: [([0.0; 2], 99.0, false, 0); 8],
            misses: [(0.0, 99.0, 0); 4],
            irama: cycle::Irama::Lancar,
            call: 99.0,
            lotus: 0.0,
            on: [true; 3],
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
        };
        // it opens a few beats into a gongan, the gong just behind it
        g.cycle.beat = 0.6;
        g.rules_to_sound();
        Ok(g)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.pane.resize(&ctx.gpu, self.size);
        self.glass = Backdrop::textured(&ctx.gpu, "gamelan glass", GLASS, &self.pane.layer.view);
        let pts = self.points();
        self.seats.resize(pts);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let seat = self.seats.finger(&e);
        if e.phase != Phase::Down {
            return;
        }
        if let Some(i) = seat {
            self.strike(ctx, PARTS[i.min(3)], e.t, [e.x, e.y]);
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = dt.clamp(0.0, 0.1);
        let mut told = std::mem::take(&mut self.told);
        self.cycle.run(dt, AHEAD, &mut told);
        for s in told.drain(..) {
            if let Some(p) = s.part {
                if !self.table.toys(p) {
                    continue;
                }
            }
            let delay = self.cycle.when(s.pos).clamp(0.0, 1.0) as f32;
            self.sound.hit(sound::Hit {
                inst: s.inst,
                delay,
                vel: 0.85,
                dead: false,
            });
            if self.coming.len() < 256 {
                self.coming.push((s.pos, s.inst));
            }
        }
        self.told = told;
        self.pieces.age(dt as f32);
        let beat = self.cycle.beat;
        let pieces = &mut self.pieces;
        self.coming.retain(|&(pos, inst)| {
            if pos <= beat {
                pieces.of(inst, |p| {
                    p.since = ((beat - pos) * 0.5) as f32;
                    p.dead = false;
                });
                false
            } else {
                true
            }
        });
        self.cues();
        self.table.judge(&self.cycle);
        self.passages();
        self.table.m.update(t);
        for m in &mut self.touches {
            m.1 = (m.1 + dt as f32).min(99.0);
        }
        if self.cycle.irama != self.irama {
            self.irama = self.cycle.irama;
            self.call = 0.0;
        }
        self.call = (self.call + dt as f32).min(99.0);
        for m in &mut self.misses {
            m.1 = (m.1 + dt as f32).min(99.0);
        }
        for b in &mut self.bloom {
            *b = (*b - dt as f32 * 0.25).max(0.0);
        }
        if !self.table.m.playing() && !matches!(self.table.m.stage(), Stage::Won { .. }) {
            self.lotus = (self.lotus - dt as f32 * 0.2).max(0.0);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        self.paint();
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.pane
            .paint(&ctx.gpu, &mut enc, &self.brush, scene::NIGHT[3]);
        let sway = if self.still {
            0.0
        } else {
            (self.t * 0.21).sin() * 0.05
        };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
                sway as f32,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        };
        self.glass
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(self.table.m.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Some(m) = toy_kit::rounds::Match::restored(saved) {
            // a match restored mid-piece starts again at Ready: the music's place isn't kept
            let _ = m;
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        [
            ("saron", Part::Saron),
            ("gong", Part::Gong),
            ("kenong", Part::Kenong),
            ("kendhang", Part::Kendhang),
        ]
        .iter()
        .map(|(n, p)| (n.to_string(), self.spot(*p)))
        .collect()
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let at = self.spot(Part::Saron);
        let taps = (0..5)
            .map(|k| info::Stroke::tap(0.5 + k as f64, at))
            .collect();
        Some(info::Demo::new(
            "A gamelan round the phone. Tap your instrument on its beat.",
            taps,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "A village gamelan in Yogyakarta goes round in sixteen beats, and the great gong ends each round.",
            "The small gongs keep the time, each on its own beats. The drum can slow it all to half.",
            "Up to four of you, one instrument each, in its colour; the toy plays the rest, quietly.",
            "Tap as the rays in your colour reach their longest. The note is chosen for you: only the timing is yours.",
            "The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Gambar kaca, painting on the back of glass",
            maker: "Sastro Gambar and Java's village glass painters",
            place: "Muntilan, Central Java",
            year: 1982,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
        self.cycle.irama_on = self.on[2];
        self.rules_to_sound();
    }
}

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Gambar kaca",
            "Java's glass painters; Sastro Gambar of Muntilan, shown in Yogyakarta, 1982",
            "Painted on the back of the glass, so the first colour laid is the one at the front: outlines first, the background last.",
        ).at(110.29, -7.58)
        .see(
            "Read the study (ISI Yogyakarta)",
            "https://journal.isi.ac.id/index.php/corak/article/download/2355/837",
        ),
        Exhibit::sound(
            "The gong ageng",
            "A Javanese gamelan's great gong",
            "One in Delft sounds at 44.5 Hz, with about a dozen partials. Here each instrument is its struck body's modes.",
        ).here()
        .see("Read about it", "https://en.wikipedia.org/wiki/Gong_ageng"),
        Exhibit::real(
            "The lancaran",
            "A gamelan form of sixteen beats",
            "Kethuk, kenong, kempul and gong divide the cycle in halves and halves again; the gong ends it.",
        ).here()
        .see("Read about it", "https://en.wikipedia.org/wiki/Lancaran"),
        Exhibit::place(
            "Yogyakarta, Java",
            "Gamelan, on UNESCO's list since 2021",
            "It is learnt in school and after school, and played at festivals and concerts, by men, women and children.",
        )
        .see(
            "Read about it at UNESCO",
            "https://ich.unesco.org/en/RL/gamelan-01607",
        ),
    ]
}

toy_kit::ios_shell!(Gamelan);
