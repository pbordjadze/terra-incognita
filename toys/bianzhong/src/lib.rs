//! Bianzhong (a working title): the bronze bells of Marquis Yi of Zeng, cast about 433 BCE and found in his
//! tomb at Leigudun, Suizhou, Hubei, in 1978. Each bell is almond-shaped in section, so it rings two notes:
//! struck at the centre of its striking face one, at the side another a third above (`bells.rs`). Two tiers
//! of the rack: the middle tier's melody bells, the bottom tier's big bass bells. Strike a bell where you
//! touch it: the centre or the side; a drag runs the mallet along the bells. Two painted players call a
//! phrase and the next bar is the answer's (`game.rs`): whoever plays a tier answers its part, and a tier no
//! one holds answers itself, so one person or two can play.
//!
//! Painted as the lacquer of the same tomb (`picture.rs`, `gloss.wgsl`): red and yellow lacquer laid in
//! brush strokes on a polished black lacquer ground, as on the mandarin-duck box whose painted players
//! strike bells. The bells' sound is their measured modes, rung by the mallet where it lands (`sound.rs`).

pub mod bell_paint;
pub mod bells;
pub mod game;
pub mod museum;
pub mod picture;
pub mod players;
pub mod sound;

use bells::{Cast, Rack, COUNT};
use game::{Ask, Round};
use picture::{Curl, Frame, Landing, Mallet, Ring, Spark};
use sound::{Sound, What};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// The Hubei Provincial Museum, Wuhan, where the bells stand (lon, lat); the tomb was at Leigudun, Suizhou.
pub const PLACE: (f64, f64) = (114.3647, 30.5612);

/// The rules as switches: the almond section, the bosses, the founders' filing.
pub const RULES: [&str; 3] = ["Almond-shaped", "Bosses damp it", "Filed in tune"];

/// How far ahead the painted players' strikes are sent to the sound (seconds).
const AHEAD: f64 = 0.15;
const CURLS: usize = 48;
const MALLETS: usize = 16;
const SPARKS: usize = 24;

/// Something sent ahead to be drawn at its time.
#[derive(Clone, Copy, Debug)]
enum Due {
    /// a painted player's strike
    Strike(game::Note),
    /// the drum's beat, this hard
    Drum(f32),
    /// a bell rung by the run that greets a held answer (no pole swings for it)
    Run(usize),
}

struct Finger {
    id: u64,
    bell: Option<usize>,
}

pub struct Bianzhong {
    rack: Rack,
    rings: [Ring; COUNT],
    curls: Vec<Curl>,
    mallets: Vec<Mallet>,
    /// the painted players' strikes and the drum's beats, waiting for their time to be drawn
    due: Vec<(f64, Due)>,
    /// where a finger's strikes landed, and how the round took them
    sparks: Vec<Spark>,
    round: Round,
    sound: Sound,
    cast: Cast,
    painter: Painter,
    scene: wgpu::TextureView,
    gloss: Backdrop,
    fingers: Vec<Finger>,
    hints: Vec<picture::Hint>,
    /// each painted player's last strike (time, point)
    last: [Option<(f64, [f64; 2])>; 2],
    drum: f32,
    /// the answer whose first wrong strike was choked
    choked: f64,
    wiped: f32,
    wiped_score: u32,
    t: f64,
    motion: bool,
    size: [u32; 2],
    ppp: f64,
}

fn scene_texture(ctx: &Ctx) -> wgpu::TextureView {
    ctx.gpu
        .texture(&wgpu::TextureDescriptor {
            label: Some("bianzhong-paint"),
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

fn gloss(ctx: &Ctx, scene: &wgpu::TextureView) -> Backdrop {
    Backdrop::textured(
        &ctx.gpu,
        "bianzhong-gloss",
        include_str!("gloss.wgsl"),
        scene,
    )
}

impl Bianzhong {
    fn pan(&self, i: usize) -> f32 {
        let w = self.rack.size[0].max(1.0);
        (self.rack.places[i].cx / w * 2.0 - 1.0) as f32
    }

    /// Bell `i` struck at `x` across its face, `force` hard, at `t`: seen at once (heard by the caller's
    /// choice of now or a time).
    fn seen(&mut self, i: usize, x: f32, force: f32, t: f64, ghost: bool) {
        let i = i.min(COUNT - 1);
        let mut m = [bells::Mode::default(); bells::PARTIALS];
        let n = bells::strike_modes(i, x, force, self.cast, &mut m);
        let t60 = m[..n].iter().map(|m| m.t60).fold(0.5, f32::max);
        let r = &mut self.rings[i];
        r.energy = (r.energy * 0.4 + force).min(1.0);
        r.t60 = t60;
        r.at = t;
        r.x = x;
        let pl = self.rack.places[i];
        let p = pl.spot(x);
        let tier = bells::bell(i).tier;
        if self.curls.len() >= CURLS {
            self.curls.remove(0);
        }
        let out = if x.abs() < 0.2 {
            if pl.cx < self.rack.size[0] * 0.5 {
                -2.4
            } else {
                -0.7
            }
        } else if x < 0.0 {
            -2.6
        } else {
            -0.5
        };
        self.curls.push(Curl {
            p,
            born: t,
            dir: out,
            size: pl.w * 0.32,
            yellow: !(bells::reach(x).0 < 0.3 && bells::reach(x).1 < 0.3),
        });
        if self.mallets.len() >= MALLETS {
            self.mallets.remove(0);
        }
        if !ghost && self.motion {
            self.mallets.push(Mallet {
                p,
                born: t,
                pole: tier == 1,
                from_left: x < 0.0 || (x == 0.0 && pl.cx > self.rack.size[0] * 0.5),
            });
        }
    }

    /// Which painted player strikes bell `i`: the left one the melody (the middle tier), the right one the
    /// bass (the bottom tier), each a part.
    fn player_of(&self, i: usize) -> usize {
        bells::bell(i).tier
    }

    /// Whether painted player `k` stands aside for a person: its part is held, and the answer is theirs.
    fn waiting(&self, k: usize) -> bool {
        self.round.manned(k) && self.round.beat().0 >= 1
    }

    /// Each painted player as it stands and swings now.
    fn players(&self) -> [(players::Stance, [f64; 2], f64); 2] {
        let st = players::stances(&self.rack);
        std::array::from_fn(|k| {
            let next = self
                .due
                .iter()
                .filter_map(|&(at, d)| match d {
                    Due::Strike(n) => Some((at, n)),
                    _ => None,
                })
                .filter(|&(at, n)| at >= self.t && self.player_of(n.bell) == k)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(at, n)| (at, self.rack.places[n.bell].spot(n.x())));
            let (tip, lean) = if self.waiting(k) && next.is_none() {
                players::lowered(&st[k], self.t, self.last[k])
            } else {
                players::pose(&st[k], self.t, next, self.last[k])
            };
            (st[k], tip, lean)
        })
    }

    /// Bell `i` struck by a finger at `at` (points), `x` across its face: heard at once, its burst where the
    /// finger is.
    fn strike_now(&mut self, i: usize, x: f32, force: f32, t: f64, at: [f64; 2]) {
        // the painted player about to strike this bell leaves it to the finger
        self.due.retain(
            |&(at, d)| !matches!(d, Due::Strike(n) if n.bell == i && (at - t).abs() < sound::TAKEN_S),
        );
        self.sound.now(What::Bell {
            i,
            x,
            force,
            pan: self.pan(i),
        });
        self.seen(i, x, force, t, false);
        let took = self.round.struck(i, x, t);
        if took == Some(false) {
            // the wrong bell goes dull and shudders under the palm
            self.rings[i].dull = 1.0;
        }
        if took == Some(false) && self.choked != self.round.answer_at() {
            // the first wrong bell or point of an answer: the player's palm stops it, a dull choked clank
            // (once: later strikes in the same bar ring as struck)
            self.choked = self.round.answer_at();
            self.sound.at(t + 0.11, What::Choke { i });
        }
        let landing = match took {
            Some(true) => Landing::Hit,
            Some(false) => Landing::Wrong,
            None => Landing::Free,
        };
        if self.sparks.len() >= SPARKS {
            self.sparks.remove(0);
        }
        self.sparks.push(Spark {
            p: at,
            born: t,
            landing,
        });
    }

    fn asks(&mut self) {
        let asks = std::mem::take(&mut self.round.asks);
        for a in asks.iter() {
            match *a {
                Ask::Strike { at, note } => {
                    let i = note.bell;
                    self.sound.at(
                        at,
                        What::Bell {
                            i,
                            x: note.x(),
                            force: 0.72,
                            pan: self.pan(i),
                        },
                    );
                    self.due.push((at, Due::Strike(note)));
                }
                Ask::Drum { at, force } => {
                    self.sound.at(at, What::Drum { force });
                    self.due.push((at, Due::Drum(force)));
                }
                Ask::Held(_) => self.run(),
                Ask::Ended(score) => {
                    self.sound.now(What::Still);
                    for r in self.rings.iter_mut() {
                        r.energy *= 0.2;
                        r.dull = r.dull.max(0.5);
                    }
                    self.wiped = 1.0;
                    self.wiped_score = score;
                }
            }
        }
        // (the list is handed back so its room is kept)
        self.round.asks = asks;
        self.round.asks.clear();
    }

    /// A held answer: the parts that were played run up their tier's bells, a soft ripple, every bell lit.
    fn run(&mut self) {
        let t = self.t + 0.05;
        let mut k = 0.0;
        for i in 0..COUNT {
            if !self.round.manned(bells::bell(i).tier) {
                continue;
            }
            let at = t + k * 0.075;
            self.sound.at(
                at,
                What::Bell {
                    i,
                    x: 0.0,
                    force: 0.26,
                    pan: self.pan(i),
                },
            );
            self.due.push((at, Due::Run(i)));
            k += 1.0;
        }
    }

    fn hints(&mut self) {
        self.hints.clear();
        for r in self.rings.iter_mut() {
            r.want = 0.0;
        }
        let spb = game::beat_s();
        let call = self.round.call_at();
        let end = self.round.answer_at() + game::BAR * spb;
        let strength = self.round.hints();
        let marks: Vec<_> = self.round.marks().collect();
        for (n, hit, wrong) in marks {
            let struck = call + n.beat * spb;
            if self.t < struck || self.t > end {
                continue;
            }
            // only a tier someone holds shows where to answer
            if !self.round.manned(n.tier()) && !(hit || wrong) {
                continue;
            }
            let pl = self.rack.places[n.bell];
            let p = pl.spot(n.x());
            // before its beat in the answer, a ring as wide as the bell closes on the point (here, now),
            // and the bell warms and is outlined in gold
            let due = self.round.answer_at() + n.beat * spb - self.t;
            let ahead = 1.5 * spb;
            let closing = if self.round.manned(n.tier()) && due > -0.05 && due < ahead && !hit {
                (due / ahead).max(0.0) as f32
            } else {
                -1.0
            };
            let ring = &mut self.rings[n.bell];
            if closing >= 0.0 {
                ring.want = ring.want.max(1.0 - closing);
            }
            // a note missed (a wrong strike, or let pass): the wanted bell goes dull, a shudder once
            if wrong {
                if ring.dulled != self.round.answer_at() {
                    ring.dulled = self.round.answer_at();
                    ring.dull = 1.0;
                }
                ring.dull = ring.dull.max(0.5);
            }
            self.hints.push(picture::Hint {
                p,
                strength: strength.max(0.35),
                hit,
                wrong,
                closing,
                reach: pl.w * 0.6,
            });
        }
    }
}

impl Toy for Bianzhong {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.gloss.ready()
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum::exhibits()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let p = ctx.points();
        let scene = scene_texture(ctx);
        let gloss = gloss(ctx, &scene);
        Ok(Bianzhong {
            rack: Rack::new(p),
            rings: [Ring::default(); COUNT],
            curls: Vec::with_capacity(CURLS),
            mallets: Vec::with_capacity(MALLETS),
            due: Vec::with_capacity(48),
            sparks: Vec::with_capacity(SPARKS),
            round: Round::new(0x433),
            sound: Sound::default(),
            cast: Cast::default(),
            painter: Painter::new(&ctx.gpu),
            scene,
            gloss,
            fingers: Vec::new(),
            hints: Vec::with_capacity(16),
            last: [None; 2],
            drum: 0.0,
            choked: f64::NAN,
            wiped: 0.0,
            wiped_score: 0,
            t: 0.0,
            motion: !ctx.reduce_motion,
            size: [ctx.width, ctx.height],
            ppp: ctx.ppp,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width, ctx.height];
        self.ppp = ctx.ppp;
        self.rack = Rack::new(ctx.points());
        self.scene = scene_texture(ctx);
        self.gloss = gloss(ctx, &self.scene);
        self.fingers.clear();
        self.curls.clear();
        self.mallets.clear();
        self.sparks.clear();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        let t = if e.t.is_finite() { e.t } else { self.t };
        match e.phase {
            Phase::Down => {
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.len() >= 10 {
                    return;
                }
                let hit = self.rack.hit(p);
                if let Some((i, x)) = hit {
                    self.strike_now(i, x, 0.85, t, p);
                    ctx.haptic();
                } else if p[1] > self.rack.floor() && p[1].is_finite() {
                    // the floor: a stroke on the drum
                    self.sound.now(What::Drum { force: 0.7 });
                    self.drum = 1.0;
                    if self.sparks.len() >= SPARKS {
                        self.sparks.remove(0);
                    }
                    self.sparks.push(Spark {
                        p,
                        born: t,
                        landing: Landing::Free,
                    });
                    let [w, h] = self.rack.size;
                    let c = [w * 0.5, h - (h * 0.06).clamp(14.0, 60.0)];
                    if self.curls.len() >= CURLS {
                        self.curls.remove(0);
                    }
                    for (k, dir) in [-2.4f64, -0.7].into_iter().enumerate() {
                        self.curls.push(Curl {
                            p: [c[0] + (k as f64 - 0.5) * w * 0.08, c[1] - h * 0.02],
                            born: t,
                            dir,
                            size: w * 0.09,
                            yellow: true,
                        });
                    }
                    ctx.haptic();
                }
                self.fingers.push(Finger {
                    id: e.id,
                    bell: hit.map(|h| h.0),
                });
            }
            Phase::Move => {
                // a finger dragged across the rack runs the mallet along it: each bell it enters rings
                let hit = self.rack.hit(p);
                let Some(k) = self.fingers.iter().position(|f| f.id == e.id) else {
                    return;
                };
                let now = hit.map(|h| h.0);
                if now != self.fingers[k].bell {
                    self.fingers[k].bell = now;
                    if let Some((i, x)) = hit {
                        self.strike_now(i, x, 0.55, t, p);
                    }
                }
            }
            _ => self.fingers.retain(|f| f.id != e.id),
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t = t;
        self.sound.tick(t, self.cast);
        self.round.update(t, AHEAD);
        self.asks();
        // the painted players' strikes and the drum's beats, drawn at their time
        let mut k = 0;
        while k < self.due.len() {
            let (at, due) = self.due[k];
            if t >= at {
                self.due.swap_remove(k);
                match due {
                    Due::Strike(n) => {
                        self.seen(n.bell, n.x(), 0.72, at, true);
                        let p = self.rack.places[n.bell].spot(n.x());
                        self.last[self.player_of(n.bell)] = Some((at, p));
                    }
                    Due::Drum(force) => {
                        self.drum = self.drum.max(0.45 + 0.55 * force.min(1.0) / 0.9)
                    }
                    Due::Run(i) => self.seen(i, 0.0, 0.95, at, true),
                }
            } else {
                k += 1;
            }
        }
        // a clock that went back leaves nothing waiting forever
        self.due.retain(|d| d.0 < t + 10.0);
        for r in self.rings.iter_mut() {
            r.energy *= (-6.9 * dt as f32 / r.t60.max(0.2)).exp();
            if r.energy < 1e-3 {
                r.energy = 0.0;
            }
            r.dull = (r.dull - dt as f32 * 1.1).max(0.0);
        }
        self.drum *= (-dt as f32 * 5.0).exp();
        self.wiped = (self.wiped - dt as f32 * 0.8).max(0.0);
        let life = self.t - 2.0;
        self.curls.retain(|c| c.born > life && c.born <= t + 1.0);
        self.mallets
            .retain(|m| m.born > t - 0.5 && m.born <= t + 1.0);
        self.sparks
            .retain(|s| s.born > t - 1.0 && s.born <= t + 1.0);
        self.hints();
        // a dull bell's shudder: quick, small, gone by the time it's half dull
        for (i, r) in self.rings.iter_mut().enumerate() {
            let s = ((r.dull - 0.5) * 2.0).max(0.0) as f64;
            r.shake = if self.motion {
                s * self.rack.places[i].w * 0.05 * (t * 47.0 + i as f64).sin()
            } else {
                0.0
            };
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let players = self.players();
        let f = Frame {
            players,
            rack: &self.rack,
            rings: &self.rings,
            curls: &self.curls,
            mallets: &self.mallets,
            cast: self.cast,
            t: self.t,
            ppp: self.ppp,
            drum: self.drum,
            score: self.round.score,
            wiped: self.wiped,
            wiped_score: self.wiped_score,
            hints: &self.hints,
            sparks: &self.sparks,
            beat: self.round.beat(),
        };
        picture::paint(&mut self.painter, &f);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.scene,
            self.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (self.t % 1000.0) as f32,
                ctx.ppp as f32,
                if self.motion { 1.0 } else { 0.0 },
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        };
        self.gloss
            .render(&ctx.gpu, &mut enc, target, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{}", self.round.score))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(s) = saved.trim().parse::<u32>() {
            self.round.restore(s);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut a = Vec::with_capacity(COUNT * 2 + 1);
        for (i, pl) in self.rack.places.iter().enumerate() {
            a.push((format!("bell{i}"), pl.spot(0.0)));
            a.push((format!("side{i}"), pl.spot(bells::SIDE_AT)));
        }
        let [w, h] = self.rack.size;
        a.push(("drum".into(), [w * 0.5, h - (h * 0.06).clamp(14.0, 60.0)]));
        a
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let at = |i: usize, x: f32| {
            self.rack
                .places
                .get(i)
                .map(|p| p.spot(x))
                .unwrap_or([200.0, 400.0])
        };
        Some(info::Demo::new(
            "Bells with two notes each. Tap the centre, then the side.",
            vec![
                info::Stroke::tap(0.4, at(2, 0.0)),
                info::Stroke::tap(1.2, at(2, bells::SIDE_AT)),
                info::Stroke::tap(2.0, at(7, 0.0)),
                info::Stroke::tap(2.8, at(7, -bells::SIDE_AT)),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the mandarin-duck lacquer box",
            maker: "the lacquer painters of Zeng",
            place: "Suizhou, Hubei, 433 BCE; excavated at Leigudun",
            year: 1978,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "The bells of Marquis Yi of Zeng, cast about 433 BCE and found in his tomb at Suizhou in 1978.",
            "How does one bell ring two notes? It is almond-shaped. Struck at the centre it rings one, at the side a third above.",
            "The players strike a phrase. Tap a bell and its player lowers the pole: the next bar is yours. Then strike each bell as it glows gold.",
            "The rules are above.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(
            &RULES,
            &[self.cast.almond, self.cast.bosses, self.cast.filed],
        )
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        match i {
            0 => self.cast.almond = on,
            1 => self.cast.bosses = on,
            2 => self.cast.filed = on,
            _ => {}
        }
    }
}

toy_kit::ios_shell!(Bianzhong);
