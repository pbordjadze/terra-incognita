//! The keeper of the log: the carved blocks and their ink, the page and the card, and the presses waiting
//! to be made. A press is made a band of rows at a time, so many fit in a frame and a big one spreads over
//! a few; the keeper's own presses (writing up the log, pressing a friend's card again) come one after
//! another, each with its block coming down and lifting.

use crate::carve::{Block, Carver};
use crate::designs::{Kind, KINDS};
use crate::press::{self, Press, Sheet};
use std::collections::VecDeque;

/// Pixels worked a frame (about 3 ms on a phone).
const BUDGET: usize = 70_000;
/// How long the keeper's hand takes: down, held, up (s).
pub const DOWN: f64 = 0.11;
pub const HELD: f64 = 0.07;
pub const UP: f64 = 0.16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On {
    Page,
    Card,
}

/// A press to make.
#[derive(Clone, Copy, Debug)]
pub struct Job {
    pub on: On,
    pub kind: Kind,
    /// on the page in points; on the card across and down it (0..1)
    pub at: [f32; 2],
    pub turn: f32,
    pub weight: f32,
    pub tilt: [f32; 2],
    /// points
    pub slip: [f32; 2],
    pub age: f32,
    /// how wet the pad is when the block is dipped (0: not dipped at all)
    pub load: f32,
    pub seed: u64,
    /// the keeper's hand is seen making it
    pub shown: bool,
    /// a shown press waits this long (s) after the one before has lifted
    pub pause: f32,
}

/// A press being made: its job, its pixels, how far down them it has got.
struct Making {
    job: Job,
    p: Press,
    ext: [usize; 4],
    row: usize,
    left: f32,
}

/// What the keeper's hand is doing, for the picture and the sound.
#[derive(Clone, Copy, Debug)]
pub struct Hand {
    pub job: Job,
    pub start: f64,
}

pub struct Keeper {
    pub blocks: Vec<Block>,
    carving: Option<Carver>,
    /// which blocks' ink changed since the atlas was sent (a bit each)
    pub inked: u16,
    pub page: Sheet,
    pub card: Sheet,
    queue: VecDeque<Job>,
    making: Option<Making>,
    /// what has been pressed on each, to press again on a new screen
    page_done: Vec<Job>,
    card_done: Vec<Job>,
    /// the keeper's hand, the one still lifting from the last press, and when the next shown press may start
    pub hand: Option<Hand>,
    pub lifting: Option<Hand>,
    next: f64,
    /// presses made since asked (for the sound: kind, weight, ink left)
    pub pressed: Vec<(Kind, f32, f32, bool)>,
    /// fresh impressions, in points on the page, and when (for their shine)
    pub wet: [([f32; 4], f64); crate::render::WET],
    wet_i: usize,
    pub layout_card: ([f32; 2], [f32; 2], f32),
    pub ppp: f32,
    pub fit: f32,
}

impl Keeper {
    pub fn new(page: [usize; 2], card: [usize; 2], ppp: f32) -> Keeper {
        Keeper {
            blocks: Vec::new(),
            carving: None,
            inked: 0,
            page: Sheet::new(page[0], page[1], 1.0 / ppp, [0.0, 0.0]),
            card: Sheet::new(card[0], card[1], 1.0 / ppp, [811.0, 377.0]),
            queue: VecDeque::new(),
            making: None,
            page_done: Vec::with_capacity(64),
            card_done: Vec::with_capacity(32),
            hand: None,
            lifting: None,
            next: 0.0,
            pressed: Vec::with_capacity(16),
            wet: [([0.0; 4], -100.0); crate::render::WET],
            wet_i: 0,
            layout_card: ([0.0; 2], [1.0; 2], 0.0),
            ppp,
            fit: 1.0,
        }
    }

    /// A step of carving the next block; true when all are carved.
    pub fn carve_next(&mut self) -> bool {
        let i = self.blocks.len();
        if let Some(&k) = KINDS.get(i) {
            let c = self
                .carving
                .get_or_insert_with(|| Carver::new(k, 101 + i as u64 * 7));
            if let Some(b) = c.step() {
                self.blocks.push(b);
                self.carving = None;
                self.inked |= 1 << i;
            }
        }
        self.blocks.len() >= KINDS.len()
    }

    pub fn carved(&self) -> bool {
        self.blocks.len() >= KINDS.len()
    }

    /// Dips a block on the pad.
    pub fn dip(&mut self, k: Kind, load: f32, seed: u64) {
        if let Some(b) = self.blocks.get_mut(k as usize) {
            press::ink(b, load, seed);
            self.inked |= 1 << (k as usize);
        }
    }

    /// Clears the page (or the card) and forgets what was pressed on it, and any press waiting for it.
    pub fn clear(&mut self, on: On) {
        self.queue.retain(|j| j.on != on);
        if self.making.as_ref().is_some_and(|m| m.job.on == on) {
            self.making = None;
        }
        if self.hand.is_some_and(|h| h.job.on == on) {
            self.hand = None;
        }
        if self.lifting.is_some_and(|h| h.job.on == on) {
            self.lifting = None;
        }
        match on {
            On::Page => {
                self.page.clear();
                self.page_done.clear();
            }
            On::Card => {
                self.card.clear();
                self.card_done.clear();
            }
        }
    }

    pub fn add(&mut self, j: Job) {
        // (a monkey can ask for presses faster than they are made: the queue keeps to a page's worth)
        if self.queue.len() < 96 {
            self.queue.push_back(j);
        }
    }

    /// The keeper's shown presses wait until `t` (while a card is found).
    pub fn wait_until(&mut self, t: f64) {
        self.next = self.next.max(t);
    }

    pub fn busy(&self) -> bool {
        !self.queue.is_empty() || self.making.is_some() || self.hand.is_some()
    }

    /// Whether the keeper is still writing up (shown presses waiting).
    pub fn writing(&self) -> bool {
        self.queue.iter().any(|j| j.shown) || self.hand.is_some()
    }

    /// New sheets for a new screen; everything pressed is pressed again, at once.
    pub fn resize(&mut self, page: [usize; 2], card: [usize; 2], ppp: f32) {
        self.ppp = ppp;
        self.page = Sheet::new(page[0], page[1], 1.0 / ppp, [0.0, 0.0]);
        self.card = Sheet::new(card[0], card[1], 1.0 / ppp, [811.0, 377.0]);
        self.page.dirty = Some([0, 0, page[0], page[1]]);
        self.card.dirty = Some([0, 0, card[0], card[1]]);
        let mut again: Vec<Job> = self
            .page_done
            .drain(..)
            .chain(self.card_done.drain(..))
            .collect();
        if let Some(m) = self.making.take() {
            again.push(m.job);
        }
        if let Some(h) = self.hand.take() {
            again.push(h.job);
        }
        self.lifting = None;
        for j in again.iter_mut() {
            j.shown = false;
        }
        let waiting: Vec<Job> = self.queue.drain(..).collect();
        self.queue.extend(again);
        self.queue.extend(waiting);
    }

    /// Where a job lands on its sheet, in pixels, and how.
    fn press_of(&self, j: &Job) -> Press {
        let (at, turn) = match j.on {
            On::Page => ([j.at[0] * self.ppp, j.at[1] * self.ppp], j.turn),
            On::Card => {
                let half = self.layout_card.1;
                (
                    [
                        j.at[0] * half[0] * 2.0 * self.ppp,
                        j.at[1] * half[1] * 2.0 * self.ppp,
                    ],
                    j.turn,
                )
            }
        };
        Press {
            at,
            turn,
            scale: press::scale(self.ppp) * self.fit,
            weight: j.weight,
            tilt: j.tilt,
            slip: [j.slip[0] * self.ppp, j.slip[1] * self.ppp],
            age: j.age,
        }
    }

    /// The job's footprint on the page, in points (for its shine).
    fn footprint(&self, j: &Job) -> [f32; 4] {
        let Some(b) = self.blocks.get(j.kind as usize) else {
            return [0.0; 4];
        };
        let r = 0.5 * (b.w.max(b.h) as f32) / crate::carve::TEX * self.fit + 2.0;
        let c = match j.on {
            On::Page => j.at,
            On::Card => {
                let (cc, half, turn) = self.layout_card;
                let l = [
                    (j.at[0] - 0.5) * 2.0 * half[0],
                    (j.at[1] - 0.5) * 2.0 * half[1],
                ];
                [
                    cc[0] + turn.cos() * l[0] - turn.sin() * l[1],
                    cc[1] + turn.sin() * l[0] + turn.cos() * l[1],
                ]
            }
        };
        [c[0] - r, c[1] - r, c[0] + r, c[1] + r]
    }

    /// The work of a frame at `t`: the keeper's hand moves on, and presses are made within the budget.
    pub fn work(&mut self, t: f64) {
        if !self.carved() {
            return;
        }
        if self.lifting.is_some_and(|h| t - h.start > DOWN + HELD + UP) {
            self.lifting = None;
        }
        if let Some(h) = self.hand {
            if t - h.start > DOWN + HELD + UP {
                self.hand = None;
            }
        }
        let mut budget = BUDGET;
        loop {
            if self.making.is_none() {
                let Some(j) = self.queue.front().copied() else {
                    break;
                };
                if j.shown {
                    // one shown press at a time: the next block comes down as the last one lifts
                    let lifting = self.hand.is_some_and(|h| t - h.start > DOWN + HELD);
                    if (self.hand.is_some() && !lifting) || self.lifting.is_some() || t < self.next
                    {
                        break;
                    }
                    self.lifting = self.hand.take();
                    self.hand = Some(Hand { job: j, start: t });
                    if let Some(after) = self.queue.get(1).filter(|a| a.shown && a.pause > 0.0) {
                        self.next = t + DOWN + HELD + UP + after.pause as f64;
                    }
                }
                self.queue.pop_front();
                // (a shown press is made as its block comes down, under it; it is seen as the block lifts)
                self.begin(j);
            }
            let Some(m) = self.making.as_mut() else {
                break;
            };
            let sheet = match m.job.on {
                On::Page => &mut self.page,
                On::Card => &mut self.card,
            };
            let width = (m.ext[2] - m.ext[0]).max(1);
            let rows = (budget / width).max(4);
            let end = (m.row + rows).min(m.ext[3]);
            let b = &self.blocks[m.job.kind as usize];
            m.left += press::press_rows(sheet, b, &m.p, m.ext, m.row, end);
            budget = budget.saturating_sub((end - m.row) * width);
            m.row = end;
            if m.row >= m.ext[3] {
                self.finish();
            }
            if budget == 0 {
                break;
            }
        }
    }

    fn begin(&mut self, j: Job) {
        if j.load > 0.0 {
            self.dip(j.kind, j.load, j.seed);
        }
        let p = self.press_of(&j);
        let sheet = match j.on {
            On::Page => &self.page,
            On::Card => &self.card,
        };
        let Some(b) = self.blocks.get(j.kind as usize) else {
            return;
        };
        match press::extent(sheet, b, &p) {
            Some(ext) => {
                self.making = Some(Making {
                    job: j,
                    p,
                    ext,
                    row: ext[1],
                    left: 0.0,
                })
            }
            None => self.done(j),
        }
    }

    fn finish(&mut self) {
        let Some(m) = self.making.take() else {
            return;
        };
        if let Some(b) = self.blocks.get_mut(m.job.kind as usize) {
            press::deplete(b, &m.p);
            self.inked |= 1 << (m.job.kind as usize);
        }
        let px = (m.ext[2] - m.ext[0]) * (m.ext[3] - m.ext[1]);
        let share = (m.left / px.max(1) as f32 * 2.5).min(1.0);
        if self.pressed.len() < 16 {
            self.pressed
                .push((m.job.kind, m.job.weight, share, m.job.shown));
        }
        self.done(m.job);
    }

    fn done(&mut self, j: Job) {
        let fp = self.footprint(&j);
        self.wet[self.wet_i] = (fp, f64::NAN);
        self.wet_i = (self.wet_i + 1) % self.wet.len();
        let list = match j.on {
            On::Page => &mut self.page_done,
            On::Card => &mut self.card_done,
        };
        if list.len() < 128 {
            list.push(j);
        }
    }

    /// Stamps the shine's start on what was just pressed (its time is the frame's).
    pub fn date_wet(&mut self, t: f64) {
        for w in self.wet.iter_mut() {
            if w.1.is_nan() {
                w.1 = t;
            }
        }
    }

    /// How many are pressed on the card.
    pub fn on_card(&self) -> usize {
        self.card_done.len()
            + self.queue.iter().filter(|j| j.on == On::Card).count()
            + usize::from(self.making.as_ref().is_some_and(|m| m.job.on == On::Card))
    }
}
