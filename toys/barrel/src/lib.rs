//! The Barrel Post (a working title): the whalers' post at Post Office Bay, Floreana, in the Galápagos. Ships
//! left letters there, and a homeward-bound ship took the ones she could carry on, by hand; visitors still
//! leave cards in the barrel and take ones addressed near home.
//!
//! The screen is a page of a whaler's log, kept as the mates kept theirs: no words, only carved stamps
//! inked and pressed, a whale for one taken, flukes for one seen, a ship for one spoken. The bay is at the
//! top (Floreana's profile, the barrel on its post, a ship at anchor when one lies there); each row below is
//! a real day at the barrel, from the date alone (`log.rs`), the same for everyone. A reader takes a stamp
//! from the box, dips it, presses it on the card, and taps the barrel to leave the card for a friend: the
//! card and when it was left ride in the link (`card.rs`). The friend finds the card as the real days since
//! have carried it: still in the barrel, aboard a homeward ship for so many days, or home, its way written
//! in the log's rows; and the card's stamps are pressed again, one by one.
//!
//! The stamps are carved as height fields (`carve.rs`), dipped and pressed on laid paper (`press.rs`); the
//! keeper makes the presses (`keeper.rs`); `scene.rs` lays them out; `page.wgsl` shows the paper, the ink,
//! the card and the box; `sound.rs` is the wood, the ink, the cask, the bell and the surf.

pub mod card;
pub mod carve;
pub mod designs;
pub mod keeper;
pub mod layout;
pub mod log;
pub mod noise;
pub mod press;
pub mod render;
mod scene;
pub mod sound;

use card::{Card, Imp};
use designs::{IN_BOX, KINDS};
use keeper::{Keeper, On};
use layout::Layout;
use sound::{Hit, Sound};
use toy_kit::{gift, info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Post Office Bay, Floreana (lon, lat).
pub const PLACE: (f64, f64) = (-90.445, -1.237);

/// The rules, as switches.
pub const RULES: [&str; 3] = [
    "Only homeward ships take the cards",
    "Dip the stamp before each press",
    "Press by hand",
];
pub const HOME: usize = 0;
pub const INK: usize = 1;
pub const HAND: usize = 2;

/// A friend's card, opened from a link.
pub struct Opened {
    pub left: f64,
    pub journey: log::Journey,
}

/// A stamp held on the card.
pub struct Pressing {
    id: u64,
    from: [f32; 2],
    at: [f32; 2],
    t0: f64,
}

enum Touch {
    Slot(usize),
    Barrel,
    Other,
}

pub struct Barrel {
    keeper: Keeper,
    gpu: render::Gpu2,
    layout: Layout,
    sizes: Vec<(usize, usize)>,
    atlas_at: Vec<[usize; 4]>,
    atlas_size: [u32; 2],
    t: f64,
    /// the wall clock (gift::now), read once a second
    now: f64,
    read_at: f64,
    picked: Option<usize>,
    pressing: Option<Pressing>,
    touch: Option<(u64, Touch, [f32; 2])>,
    /// the card on the page, and whether it is one of the barrel's own (shown, not the reader's)
    card: Card,
    own_shown: bool,
    own_next: u64,
    gift: Option<Opened>,
    posting: Option<f64>,
    fresh: Option<f64>,
    posted: usize,
    share: Option<gift::Share>,
    rules: [bool; 3],
    gaps: u32,
    shown_rows: Vec<log::Row>,
    sound: Sound,
    laid: bool,
    /// Reduce Motion: the keeper's hand isn't shown, the presses simply appear
    still: bool,
    thud_for: Option<f64>,
    bell_half: i64,
    size: [u32; 2],
    ppp: f64,
}

fn sizes_now(size: [u32; 2], ppp: f64) -> ([f32; 2], f32) {
    (
        [size[0] as f32 / ppp as f32, size[1] as f32 / ppp as f32],
        ppp as f32,
    )
}

impl Barrel {
    fn relayout(&mut self) {
        let (pts, ppp) = sizes_now(self.size, self.ppp);
        self.layout = Layout::new(pts, ppp, &self.sizes);
        self.keeper.fit = self.layout.fit;
        self.keeper.layout_card = (
            self.layout.card,
            self.layout.card_half,
            self.layout.card_turn,
        );
    }

    fn point(&self, e: &PointerEvent) -> [f32; 2] {
        [e.x as f32, e.y as f32]
    }

    fn slot_at(&self, p: [f32; 2]) -> Option<usize> {
        (0..IN_BOX).find(|&i| {
            let c = self.layout.slots[i];
            let h = self.size_of(KINDS[i]);
            (p[0] - c[0]).abs() < h[0] * 0.5 + 3.0 && (p[1] - c[1]).abs() < h[1] * 0.5 + 10.0
        })
    }

    fn near_barrel(&self, p: [f32; 2]) -> bool {
        let l = &self.layout;
        let d = |c: [f32; 2]| ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt();
        d(l.barrel) < 34.0 * l.fit || d(l.minis) < 24.0 * l.fit
    }

    fn pan(&self, p: [f32; 2]) -> f32 {
        (p[0] / self.layout.size[0].max(1.0) * 2.0 - 1.0) * 0.7
    }

    fn stuff(&self, i: usize) -> u8 {
        self.keeper.blocks.get(i).map_or(0, |b| b.stuff as u8)
    }

    /// A fresh card on the page (the one there kept nowhere).
    fn fresh_card(&mut self) {
        self.card = Card::default();
        self.own_shown = false;
        self.keeper.clear(On::Card);
        self.fresh = Some(self.t);
    }

    /// The finger lifted off the card: the block pressed where it came down.
    fn press_card(&mut self, p: Pressing, t: f64) {
        let Some(i) = self.picked else {
            return;
        };
        if self.own_shown {
            self.fresh_card();
        }
        let Some(q) = self.layout.on_card(p.from) else {
            return;
        };
        if self.card.imps.len() >= card::MOST || self.posting.is_some() {
            self.sound.hit(Hit::Paper {
                pan: self.pan(p.from),
            });
            return;
        }
        let held = (t - p.t0) as f32;
        let mut slip = [p.from[0] - p.at[0], p.from[1] - p.at[1]];
        let l = (slip[0] * slip[0] + slip[1] * slip[1]).sqrt();
        if l > 5.0 {
            slip = [slip[0] * 5.0 / l, slip[1] * 5.0 / l];
        }
        let seed = (t * 1000.0) as u64 ^ (self.card.imps.len() as u64) << 20;
        let mut r = noise::Rng::new(seed);
        let imp = Imp {
            kind: KINDS[i],
            at: q,
            turn: r.signed() * 0.05,
            weight: (0.15 + held * 1.3).clamp(0.15, 1.0),
            slip,
            load: 0.8 + 0.2 * r.unit(),
        }
        .kept();
        self.card.imps.push(imp);
        let left = self.gift.as_ref().map_or(0.0, |g| g.left);
        let n = self.card.imps.len() - 1;
        let seed = noise::hash3((left / 60.0) as i32, n as i32, 0xCA2D) as u64;
        let j = self.card_job(&imp, seed, false);
        self.keeper.add(j);
    }

    /// The barrel touched: the card is left in it (shared), or, with nothing on the card, one of the
    /// barrel's own is taken out to look at (and one shown goes back).
    fn barrel_touched(&mut self) {
        if self.posting.is_some() {
            return;
        }
        if !self.card.imps.is_empty() && !self.own_shown {
            let words = "A card left in the barrel post for you".to_string();
            self.share = Some(gift::Share {
                toy: "barrel".into(),
                bytes: self.card.bytes(self.now),
                words,
            });
            self.posting = Some(self.t);
            self.posted += 1;
            self.sound.hit(Hit::Post);
            return;
        }
        if self.own_shown {
            self.posting = Some(self.t);
            self.sound.hit(Hit::Post);
            return;
        }
        self.card = card::own(self.own_next);
        self.own_next += 1;
        self.own_shown = true;
        self.fresh = Some(self.t);
        self.lay_card(true);
        self.sound.hit(Hit::Knock {
            stuff: 0,
            pan: self.pan(self.layout.barrel),
        });
    }

    /// The status of a friend's card, in words.
    fn status(&self) -> Option<String> {
        let g = self.gift.as_ref()?;
        let days = |n: i64| {
            if n == 1 {
                "a day".to_string()
            } else {
                format!("{n} days")
            }
        };
        Some(match g.journey.at(self.now) {
            log::Where::Waiting { days: 0 } => {
                "Left today. In the barrel, waiting for a ship home.".into()
            }
            log::Where::Waiting { days: d } => format!(
                "Left {} ago. In the barrel, waiting for a ship home.",
                days(d)
            ),
            log::Where::Aboard {
                waited,
                aboard,
                to_go,
                homeward,
            } => {
                let ship = if homeward {
                    "a homeward ship"
                } else {
                    "a ship bound for the whaling grounds"
                };
                let go = if to_go > 0 {
                    format!(", about {} to go", days(to_go))
                } else {
                    ", nearly in".into()
                };
                format!(
                    "Left {} ago. Aboard {ship} {}{go}.",
                    days(waited + aboard),
                    days(aboard.max(1))
                )
            }
            log::Where::Home { after } => {
                format!("Carried home by hand, {} after it was left.", days(after))
            }
        })
    }

    fn down(&mut self, ctx: &mut Ctx, e: &PointerEvent, p: [f32; 2]) {
        if self.touch.is_some() || self.pressing.is_some() {
            return;
        }
        let on_card = self.layout.on_card(p).is_some() && self.posting.is_none();
        let touch = if let Some(i) = self.slot_at(p) {
            Touch::Slot(i)
        } else if on_card && self.picked.is_some() {
            let i = self.picked.unwrap_or(0);
            if self.rules[INK] {
                self.keeper.dip(KINDS[i], 0.85, (e.t * 977.0) as u64);
            }
            self.pressing = Some(Pressing {
                id: e.id,
                from: p,
                at: p,
                t0: e.t,
            });
            self.sound.hit(Hit::Thud {
                weight: 0.5,
                stuff: self.stuff(i),
                pan: self.pan(p),
            });
            ctx.haptic();
            return;
        } else if on_card {
            self.sound.hit(Hit::Paper { pan: self.pan(p) });
            Touch::Other
        } else if self.near_barrel(p) {
            Touch::Barrel
        } else {
            Touch::Other
        };
        self.touch = Some((e.id, touch, p));
    }

    fn up(&mut self, ctx: &mut Ctx, e: &PointerEvent, p: [f32; 2]) {
        if let Some(pr) = self.pressing.take() {
            if pr.id != e.id {
                self.pressing = Some(pr);
            } else if e.phase == Phase::Up {
                self.press_card(pr, e.t);
            }
            return;
        }
        let Some((id, touch, from)) = self.touch.take() else {
            return;
        };
        if id != e.id {
            self.touch = Some((id, touch, from));
            return;
        }
        let moved = (p[0] - from[0]).abs() + (p[1] - from[1]).abs() > 24.0;
        if e.phase != Phase::Up || moved {
            return;
        }
        match touch {
            Touch::Slot(i) => {
                self.picked = if self.picked == Some(i) {
                    None
                } else {
                    Some(i)
                };
                self.sound.hit(Hit::Knock {
                    stuff: self.stuff(i),
                    pan: self.pan(p),
                });
                if self.picked.is_some() && self.rules[INK] {
                    self.sound.hit(Hit::Dab {
                        pan: self.pan(self.layout.slots[i]),
                    });
                }
            }
            Touch::Barrel => {
                self.barrel_touched();
                ctx.haptic();
            }
            Touch::Other => {}
        }
    }

    /// Once a second: the wall clock, a new day or a stamp due in the log, the ship's bell.
    fn tick_clock(&mut self) {
        if self.t - self.read_at < 1.0 && self.read_at > 0.0 {
            return;
        }
        self.read_at = self.t;
        let now = gift::now();
        self.now = if now.is_finite() {
            now.clamp(log::EPOCH, log::EPOCH + 3.0e9)
        } else {
            log::EPOCH
        };
        if !self.laid || self.keeper.writing() {
            return;
        }
        if self.rows() != self.shown_rows {
            self.lay(true, false);
        }
        let half = ((self.now + -6.0 * 3600.0) / 1800.0).floor() as i64;
        if half != self.bell_half {
            if self.bell_half != 0 && log::at_anchor(self.now).is_some() {
                self.sound.hit(Hit::Bell {
                    strokes: sound::bells(log::hour_of(self.now)),
                });
            }
            self.bell_half = half;
        }
    }
}

impl Toy for Barrel {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ppp = ctx.ppp.max(0.5);
        // each block's size, known before it is carved
        let sizes: Vec<(usize, usize)> = KINDS
            .iter()
            .map(|&k| {
                let d = designs::design(k);
                let wd = d.width_pt * carve::TEX;
                (
                    (wd + 14.0).ceil() as usize + 2,
                    (wd * d.aspect + 14.0).ceil() as usize + 2,
                )
            })
            .collect();
        let (atlas_size, atlas_at) = render::pack_atlas(&sizes);
        let (pts, pf) = sizes_now(size, ppp);
        let layout = Layout::new(pts, pf, &sizes);
        let card_px = layout.card_px();
        let gpu = render::Gpu2::new(
            &ctx.gpu,
            size,
            [card_px[0] as u32, card_px[1] as u32],
            atlas_size,
        );
        let keeper = Keeper::new([size[0] as usize, size[1] as usize], card_px, pf);
        let mut b = Barrel {
            keeper,
            gpu,
            layout,
            sizes,
            atlas_at,
            atlas_size,
            t: 0.0,
            now: gift::now(),
            read_at: 0.0,
            picked: None,
            pressing: None,
            touch: None,
            card: Card::default(),
            own_shown: false,
            own_next: 0,
            gift: None,
            posting: None,
            fresh: None,
            posted: 0,
            share: None,
            rules: [true; 3],
            gaps: 0,
            shown_rows: Vec::new(),
            sound: Sound::default(),
            laid: false,
            still: ctx.reduce_motion,
            thud_for: None,
            bell_half: 0,
            size,
            ppp,
        };
        b.relayout();
        Ok(b)
    }

    // (the blocks are carved a slice at a time, the page's pipeline made on a thread of its own)
    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        if !self.keeper.carved() {
            if self.keeper.carve_next() {
                // every block starts inked, so a dry rule still prints, fainter each time
                for (k, &kind) in KINDS.iter().enumerate() {
                    self.keeper.dip(kind, 0.9, 17 + k as u64);
                }
            }
            return false;
        }
        if !self.laid {
            self.laid = true;
            self.now = gift::now();
            self.lay(true, false);
        }
        let _ = ctx;
        self.gpu.ready()
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.5);
        self.relayout();
        let c = self.layout.card_px();
        self.keeper.resize(
            [self.size[0] as usize, self.size[1] as usize],
            c,
            self.ppp as f32,
        );
        self.gpu
            .resize(&ctx.gpu, self.size, [c[0] as u32, c[1] as u32]);
        self.pressing = None;
        // the page's places moved: laid again where they are now
        if self.laid {
            self.lay(false, true);
        }
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = self.point(&e);
        match e.phase {
            Phase::Down => self.down(ctx, &e, p),
            Phase::Move => {
                if let Some(pr) = self.pressing.as_mut().filter(|pr| pr.id == e.id) {
                    pr.at = p;
                }
            }
            Phase::Up | Phase::Cancel => self.up(ctx, &e, p),
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, _dt: f64) {
        self.t = t;
        self.tick_clock();
        if let Some(t0) = self.posting {
            if t - t0 > scene::FLY {
                self.posting = None;
                self.fresh_card();
            }
        }
        if self.fresh.is_some_and(|t0| t - t0 > scene::FRESH) {
            self.fresh = None;
        }
        // the keeper's block lands: its knock
        let hand = self.keeper.hand.map(|h| h.start);
        if hand != self.thud_for {
            if let Some(h) = self.keeper.hand {
                let p = match h.job.on {
                    On::Page => h.job.at,
                    On::Card => self.layout.card_point(h.job.at),
                };
                let stuff = self.stuff(h.job.kind as usize);
                self.sound.hit(Hit::Thud {
                    weight: h.job.weight * 0.8,
                    stuff,
                    pan: self.pan(p),
                });
            }
            self.thud_for = hand;
        }
        self.keeper.work(t);
        self.keeper.date_wet(t);
        for (_, _, ink, _) in self.keeper.pressed.drain(..) {
            self.sound.hit(Hit::Lift { ink, pan: 0.0 });
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        for i in 0..self.keeper.blocks.len() {
            if self.keeper.inked & (1 << i) != 0 {
                let at = self.atlas_at[i];
                self.gpu.upload_block(&ctx.gpu, &self.keeper.blocks[i], at);
            }
        }
        self.keeper.inked = 0;
        self.gpu
            .upload_sheet(&ctx.gpu, &mut self.keeper.page, false);
        self.gpu.upload_sheet(&ctx.gpu, &mut self.keeper.card, true);
        let u = self.uniform(ctx.width, ctx.height);
        self.gpu.draw(&ctx.gpu, target, &u);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn shaken(&mut self, ctx: &mut Ctx) {
        if !self.card.imps.is_empty() && self.posting.is_none() {
            self.fresh_card();
            ctx.haptic();
        }
    }

    fn save(&self) -> Option<String> {
        let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
        let gift = self
            .gift
            .as_ref()
            .map_or(String::new(), |g| format!("{}", g.left as i64));
        let own = if self.own_shown { "own" } else { "" };
        Some(
            format!("{} {} {}", hex(&self.card.bytes(self.now)), gift, own)
                .trim_end()
                .to_string(),
        )
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let mut parts = saved.split_whitespace();
        let Some(hex) = parts.next() else {
            return;
        };
        if hex.len() % 2 != 0 || hex.len() > 2 * (6 + card::MOST * 8) {
            return;
        }
        let bytes: Option<Vec<u8>> = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok())
            .collect();
        let Some((c, _)) = bytes.and_then(|b| Card::read(&b, self.now.max(log::EPOCH))) else {
            return;
        };
        let rest: Vec<&str> = parts.collect();
        self.card = c;
        self.own_shown = rest.contains(&"own");
        self.gift = rest
            .iter()
            .filter_map(|s| s.parse::<i64>().ok())
            .map(|l| (l as f64).clamp(log::EPOCH, self.now.max(log::EPOCH)))
            .next()
            .map(|left| Opened {
                left,
                journey: log::Journey::of(left, self.rules[HOME]),
            });
        self.lay_card(false);
        if self.laid {
            self.lay(false, false);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out: Vec<(String, [f64; 2])> = Vec::new();
        let f = |p: [f32; 2]| [p[0] as f64, p[1] as f64];
        for (i, &k) in KINDS.iter().take(IN_BOX).enumerate() {
            out.push((k.name().to_string(), f(self.layout.slots[i])));
        }
        let l = &self.layout;
        for (name, q) in [
            ("card", [0.5, 0.5]),
            ("card-left", [0.25, 0.45]),
            ("card-right", [0.75, 0.55]),
            ("card-top", [0.5, 0.22]),
            ("card-low", [0.4, 0.78]),
        ] {
            out.push((name.to_string(), f(l.card_point(q))));
        }
        out.push(("post".to_string(), f(l.barrel)));
        out.push(("log".to_string(), f([l.remarks[0] + 40.0, l.row_y(3)])));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchors();
        let at = |n: &str| {
            a.iter()
                .find(|(k, _)| k == n)
                .map_or([0.0, 0.0], |(_, p)| *p)
        };
        Some(info::Demo::new(
            "Tap a stamp, then press it on the card.",
            vec![
                info::Stroke::tap(0.4, at("whale")),
                info::Stroke::hold(1.2, 0.5, at("card-left")),
                info::Stroke::tap(2.3, at("flukes")),
                info::Stroke::hold(3.0, 0.3, at("card-right")),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Whalers once left letters at Post Office Bay, on Floreana; a barrel holds them now. Who carries them? The next ship bound their way, by hand.",
            "Each row of the log is a real day: a ship for one that called, flukes for a whale seen. A card waits for a homeward ship.",
            "The rules are above.",
            "Tap a stamp, then press it on the card; hold to press harder. Tap the barrel to leave the card for a friend.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "whaling logbook stamps",
            maker: "Henry Clay Murdock, mate",
            place: "the whaleship Nassau",
            year: 1852,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "Art and Accounting in the Age of Whaling",
                "Adrienne Mason, Hakai Magazine, 2016",
                "Mates carved stamps of wood, bone or ivory, dipped them in ink and pressed them in the log: flukes for a whale seen, the whole whale for one killed.",
            )
            .see("Read the article", "https://hakaimagazine.com/article-short/art-and-accounting-age-whaling/"),
            Exhibit::sound(
                "The ship's bell",
                "struck through every watch at sea",
                "One stroke more each half hour, struck in pairs, eight at the watch's end. A ship in the bay rings the bay's real hour.",
            )
            .see("Read about it", "https://en.wikipedia.org/wiki/Ship%27s_bell"),
            Exhibit::real(
                "The Galápagos Post Office",
                "John Woram",
                "In 1813 a crew found a box nailed to a post here. Homeward-bound ships read the letters' directions and took those they could carry on.",
            )
            .see("Read the history", "https://whalesite.org/GT/TEXTS/POBARREL.htm"),
            Exhibit::place(
                "Post Office Bay, Floreana, Galápagos",
                "On the island's north shore",
                "Visitors still leave cards in the barrel without a stamp, and sort through them for ones addressed near home, to carry there by hand.",
            )
            .see("Read about the island", "https://en.wikipedia.org/wiki/Floreana_Island"),
        ]
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.rules)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.rules.get_mut(i) {
            if *r == on {
                return;
            }
            *r = on;
            if let Some(g) = self.gift.as_mut() {
                g.journey = log::Journey::of(g.left, self.rules[HOME]);
            }
            if self.laid {
                self.lay(true, i != HOME);
            }
        }
    }

    fn title(&self) -> Option<String> {
        self.status()
    }

    fn take_share(&mut self) -> Option<gift::Share> {
        self.share.take()
    }

    fn received(&mut self, _ctx: &mut Ctx, g: gift::Gift) -> bool {
        if g.toy != "barrel" {
            return false;
        }
        let now = gift::now();
        self.now = if now.is_finite() {
            now.clamp(log::EPOCH, log::EPOCH + 3.0e9)
        } else {
            log::EPOCH
        };
        let Some((card, left)) = Card::read(&g.bytes, self.now) else {
            return false;
        };
        self.gift = Some(Opened {
            left,
            journey: log::Journey::of(left, self.rules[HOME]),
        });
        self.card = card;
        self.own_shown = false;
        self.posting = None;
        self.pressing = None;
        self.fresh = Some(self.t);
        self.laid = true;
        self.lay(true, true);
        true
    }
}

toy_kit::ios_shell!(Barrel);
