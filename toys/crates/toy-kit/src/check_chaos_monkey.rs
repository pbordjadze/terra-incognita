//! The monkey itself (check_chaos.rs): what it does to a toy, frame by frame, and what it holds the toy to.

use super::*;
use std::collections::HashSet;

/// splitmix64: small, seeded, the same everywhere.
pub(super) struct Rng(pub(super) u64);

/// The named place a draw of `which` lands on: the one whose name, mixed with the draw, scores highest
/// (rendezvous hashing). A place joining or leaving the list moves only the draws it wins or held, so
/// adding a toy to Terra's Earth leaves almost every seed opening the toys it opened before (picking by
/// index into the list shifted every draw after the new one).
pub(super) fn pick_named(named: &[(String, [f64; 2])], which: u64) -> &(String, [f64; 2]) {
    let score = |name: &str| {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325; // FNV-1a, then splitmix's finish with the draw
        for b in name.bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3);
        }
        Rng(h ^ which).next()
    };
    named
        .iter()
        .max_by_key(|(n, _)| score(n))
        .expect("pick_named takes a list with a place in it")
}

impl Rng {
    pub(super) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// In [0, 1).
    pub(super) fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub(super) fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.f()
    }
    pub(super) fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    /// True about `per_second` times a second at `dt` a frame.
    pub(super) fn every(&mut self, per_second: f64, dt: f64) -> bool {
        self.f() < per_second * dt
    }
}

/// A finger the monkey has down: from `from` to `to` over its life, wandering a little.
struct Finger {
    id: u64,
    from: [f64; 2],
    to: [f64; 2],
    start: f64,
    end: f64,
    wobble: f64,
}

impl Finger {
    fn at(&self, t: f64) -> [f64; 2] {
        let u = ((t - self.start) / (self.end - self.start).max(1e-6)).clamp(0.0, 1.0);
        let w = self.wobble * (t * 13.0).sin();
        [
            self.from[0] + (self.to[0] - self.from[0]) * u + w,
            self.from[1] + (self.to[1] - self.from[1]) * u - w,
        ]
    }
}

/// The phone's shapes the monkey turns to: a phone upright and on its side, a small phone, an iPad.
const SIZES: [([u32; 2], f64); 4] = [
    ([1179, 2556], 3.0),
    ([2556, 1179], 3.0),
    ([750, 1334], 2.0),
    ([2048, 2732], 2.0),
];

/// A toy, its target and the monkey's state for one seed.
pub(super) struct Monkey<T: Toy> {
    pub(super) host: Host<T>,
    pub(super) target: Offscreen,
    pub(super) size: ([u32; 2], f64),
    pub(super) first: ([u32; 2], f64),
    pub(super) rng: Rng,
    pub(super) t: f64,
    fingers: Vec<Finger>,
    next_id: u64,
    pub(super) actions: Vec<String>,
    pub(super) failures: Vec<String>,
    /// Where what the toy saves held a number (JSON paths, arrays' indices as `[]`): a `null` there later
    /// is a NaN or infinity that serde_json wrote as null.
    numbers: HashSet<String>,
    /// The frame's side (`listen`, `chrome`): its own stream, so the stream above plays as it always did.
    frame_rng: Rng,
    /// Friends' links (`gifts`): their own stream too.
    gift_rng: Rng,
    /// The sound as the audio thread pulls it, and the loudest sample heard.
    sound: Vec<f32>,
    pub(super) loudest: f32,
    /// `--deep`: the extras (`extras`), on a stream of their own so the stream above plays as it always did.
    pub(super) deep: Option<Rng>,
}

impl<T: Toy> Monkey<T> {
    pub(super) fn new(
        host: Host<T>,
        target: Offscreen,
        size: ([u32; 2], f64),
        seed: u64,
    ) -> Monkey<T> {
        crate::gift::forget_shares();
        Monkey {
            host,
            target,
            size,
            first: size,
            rng: Rng(seed.wrapping_mul(0x2545_F491_4F6C_DD1D) ^ 0x5EED),
            t: 0.0,
            fingers: Vec::new(),
            next_id: 100,
            actions: Vec::new(),
            failures: Vec::new(),
            numbers: HashSet::new(),
            frame_rng: Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xF4A3E),
            gift_rng: Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) ^ 0x61F7),
            sound: Vec::new(),
            loudest: 0.0,
            deep: None,
        }
    }

    fn act(&mut self, what: String) {
        let line = format!("t={:.2} {what}", self.t);
        note(line.clone());
        self.actions.push(line);
    }

    pub(super) fn fail(&mut self, what: String) {
        if self.failures.len() < 20 && !self.failures.contains(&what) {
            self.failures.push(what);
        }
    }

    fn points(&self) -> [f64; 2] {
        self.host.ctx.points()
    }

    /// A place: one the toy names (about half the time, when it names any), or anywhere on the screen.
    fn place(&mut self) -> ([f64; 2], String) {
        // (every number drawn whatever the toy names now, so a seed's stream stays the same when a host's
        // warming, which follows the machine's clock, changes what it names)
        let (pick, which, u, v) = (self.rng.f(), self.rng.next(), self.rng.f(), self.rng.f());
        let named = self.host.anchors();
        if !named.is_empty() && pick < 0.5 {
            let (n, p) = pick_named(&named, which).clone();
            return (p, n);
        }
        let [w, h] = self.points();
        let p = [u * w, v * h];
        (p, format!("[{:.0}, {:.0}]", p[0], p[1]))
    }

    fn down(&mut self, from: [f64; 2], to: [f64; 2], seconds: f64, wobble: f64) -> u64 {
        self.next_id += 1;
        let f = Finger {
            id: self.next_id,
            from,
            to,
            start: self.t,
            end: self.t + seconds,
            wobble,
        };
        self.pointer(f.id, Phase::Down, from);
        self.fingers.push(f);
        self.next_id
    }

    fn pointer(&mut self, id: u64, phase: Phase, [x, y]: [f64; 2]) {
        let t = self.t;
        self.host.pointer(PointerEvent { id, phase, x, y, t });
    }

    /// New fingers: a tap, a burst, a hold, a drag, a pinch.
    pub(super) fn touch(&mut self, dt: f64) {
        let r = &mut self.rng;
        let (tap, burst, hold, drag, pinch) = (
            r.every(1.2, dt),
            r.every(0.08, dt),
            r.every(0.25, dt),
            r.every(0.6, dt),
            r.every(0.15, dt),
        );
        if tap {
            let (p, n) = self.place();
            self.down(p, p, 0.06, 0.0);
            self.act(format!("tap {n}"));
        }
        if burst {
            let (p, n) = self.place();
            for k in 0..5 {
                self.next_id += 1;
                let id = self.next_id;
                self.pointer(id, Phase::Down, p);
                self.pointer(id, Phase::Up, [p[0] + k as f64, p[1]]);
            }
            self.act(format!("five taps at once on {n}"));
        }
        if hold {
            let (p, n) = self.place();
            let s = self.rng.range(0.3, 3.0);
            self.down(p, p, s, 2.0);
            self.act(format!("hold {n} for {s:.1}s"));
        }
        if drag {
            let (a, n) = self.place();
            let (b, m) = self.place();
            let s = self.rng.range(0.05, 1.2);
            self.down(a, b, s, 6.0);
            self.act(format!("drag {n} to {m} in {s:.2}s"));
        }
        if pinch {
            self.pinch();
        }
    }

    fn pinch(&mut self) {
        let [w, h] = self.points();
        let c = [self.rng.range(0.2, 0.8) * w, self.rng.range(0.2, 0.8) * h];
        let (a, b) = (self.rng.range(10.0, 80.0), self.rng.range(10.0, 160.0));
        let s = self.rng.range(0.2, 1.0);
        self.down([c[0] - a, c[1]], [c[0] - b, c[1]], s, 0.0);
        self.down([c[0] + a, c[1]], [c[0] + b, c[1]], s, 0.0);
        self.act(format!(
            "pinch at [{:.0}, {:.0}] {a:.0} to {b:.0}",
            c[0], c[1]
        ));
    }

    /// The fingers down move; those whose time is up lift (one in twenty is cancelled by the system).
    pub(super) fn move_fingers(&mut self) {
        let t = self.t;
        let mut lifted = Vec::new();
        for (i, f) in self.fingers.iter().enumerate() {
            let p = f.at(t);
            let phase = if t >= f.end { Phase::Up } else { Phase::Move };
            self.host.pointer(PointerEvent {
                id: f.id,
                phase: if phase == Phase::Up && f.id % 20 == 7 {
                    Phase::Cancel
                } else {
                    phase
                },
                x: p[0],
                y: p[1],
                t,
            });
            if phase == Phase::Up {
                lifted.push(i);
            }
        }
        for i in lifted.into_iter().rev() {
            self.fingers.remove(i);
        }
    }

    pub(super) fn lift_all(&mut self) {
        let t = self.t;
        for f in std::mem::take(&mut self.fingers) {
            let [x, y] = f.at(t);
            self.host.pointer(PointerEvent {
                id: f.id,
                phase: Phase::Up,
                x,
                y,
                t,
            });
        }
    }

    /// What the phone feels: a shake, a tilt, a magnet, a heading, coming and going.
    pub(super) fn feel(&mut self, dt: f64) {
        if self.rng.every(0.08, dt) {
            self.host.shaken(self.t);
            self.act("shake".into());
        }
        if self.rng.every(0.05, dt) {
            let a = [self.rng.range(-3.0, 3.0), self.rng.range(-3.0, 3.0), 0.5];
            for k in 0..8 {
                let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                self.host
                    .motion([a[0] * s, a[1] * s, a[2]], self.t + k as f64 / 60.0);
            }
            self.act("shaken hard (the accelerometer)".into());
        }
        if self.rng.every(0.2, dt) {
            let mut s = self.host.ctx.sensors;
            match self.rng.below(4) {
                0 => {
                    let g = [self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0), -0.6];
                    let n = (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt();
                    s.gravity = Some([g[0] / n, g[1] / n, g[2] / n]);
                }
                1 => {
                    let m = if self.rng.f() < 0.3 { 2000.0 } else { 50.0 };
                    s.field = Some([0.0, 0.0, 0.0].map(|_: f64| self.rng.range(-m, m)));
                }
                2 => s.heading = Some(self.rng.range(0.0, 360.0)),
                _ => s = Sensors::default(),
            }
            self.host.sense(s);
            self.act(format!("senses {s:?}"));
        }
    }

    /// Friends' links (`gift.rs`), now and then: the last gift the toy shared, whole, with its bytes changed or cut
    /// (packed again, so the toy itself must refuse them), cut on the way, or junk; and the day moving on.
    pub(super) fn gifts(&mut self, dt: f64) {
        if crate::gift::last_share().is_none() {
            return;
        }
        if self.gift_rng.every(0.02, dt) {
            let days = self.gift_rng.range(0.0, 400.0);
            crate::gift::set_days_later(days);
            self.act(format!("{days:.0} days later"));
        }
        if !self.gift_rng.every(0.06, dt) {
            return;
        }
        // (only a toy that has shared a gift: the others take none, and play as they always did)
        let Some(last) = crate::gift::last_share().and_then(|l| crate::gift::open(&l)) else {
            return;
        };
        let toy = last.toy;
        let mut bytes = last.bytes;
        let how = self.gift_rng.below(5);
        match how {
            0 => {}
            1 if !bytes.is_empty() => {
                for _ in 0..1 + self.gift_rng.below(4) {
                    let i = self.gift_rng.below(bytes.len());
                    bytes[i] = self.gift_rng.next() as u8;
                }
            }
            2 => bytes.truncate(self.gift_rng.below(bytes.len() + 1)),
            _ => {
                bytes = (0..self.gift_rng.below(300))
                    .map(|_| self.gift_rng.next() as u8)
                    .collect()
            }
        }
        let mut link = format!("{toy}/~{}", crate::gift::pack(&bytes));
        if how == 4 {
            // (cut on the way: the kit refuses it before the toy sees it)
            link.truncate(self.gift_rng.below(link.len() + 1));
        }
        self.host.gift(&link);
        self.act(format!("a friend's link ({} bytes, {how})", bytes.len()));
    }

    /// The sheet and its switches, the demo, the origins, the toy's buttons and its way back.
    pub(super) fn sheet(&mut self, dt: f64) {
        let (go, which, on, close) = (
            self.rng.every(0.15, dt),
            self.rng.next(),
            self.rng.f() < 0.5,
            self.rng.f() < 0.5,
        );
        let n = self.host.toy.switches().len();
        if n > 0 && go {
            if !self.host.info.sheet_open() {
                self.host.open_rules();
            }
            let i = (which % n as u64) as usize;
            self.host.set_switch(i, on);
            if close {
                self.host.info.close();
            }
            self.act(format!("switch {i} {}", if on { "on" } else { "off" }));
        }
        if self.rng.every(0.1, dt) {
            self.host.open_mark(self.t);
            self.act("the mark".into());
        }
        if self.rng.every(0.05, dt) {
            self.host.open_info(self.t);
            self.act("show me (the demo)".into());
        }
        if self.rng.every(0.03, dt) {
            self.host.open_origins();
            self.act("where this comes from".into());
        }
        let (go, which) = (self.rng.every(0.05, dt), self.rng.next());
        let buttons = self.host.toy.buttons(&self.host.ctx).len();
        if buttons > 0 && go {
            let i = (which % buttons as u64) as usize;
            self.host.press(i, self.t);
            self.act(format!("press button {i}"));
        }
        if self.rng.every(0.05, dt) && self.host.toy.back(&self.host.ctx).is_some() {
            self.host.toy.go_back(&mut self.host.ctx, self.t);
            self.act("back".into());
        }
    }

    /// The sound for this frame's `dt`, pulled from the toy's synth as the audio thread pulls it (48 kHz,
    /// stereo, straight from `Synth::render`, before the host's guard): a NaN or infinity fails the toy (on a
    /// phone it silences the app's sound or clicks), and the loudest sample is kept for `finish` (past 1, the
    /// speaker clips it).
    pub(super) fn listen(&mut self, dt: f64) {
        let Some(synth) = self.host.synth.clone() else {
            return;
        };
        self.sound.clear();
        self.sound
            .resize(((dt * 48_000.0) as usize).clamp(1, 96_000) * 2, 0.0);
        if let Ok(mut s) = synth.try_lock() {
            s.render(&mut self.sound, 2, 48_000.0);
        }
        let bad = self.sound.iter().find(|x| !x.is_finite()).copied();
        if let Some(x) = bad {
            self.fail(format!("its sound gave {x} (Synth::render)"));
        }
        let peak = self.sound.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        self.loudest = self.loudest.max(peak);
    }

    /// The frame's controls, as a frame sends them (`chrome::In`, through `Host::send`): the sheet, its switches
    /// (now and then one past the end), the toy's buttons by an index that may have gone since the frame read
    /// them, back, close, a screen reader on or off, the reader's text size.
    pub(super) fn frame_controls(&mut self, dt: f64) {
        use crate::chrome::In;
        let r = &mut self.frame_rng;
        if !r.every(0.12, dt) {
            return;
        }
        let (t, k, on) = (self.t, r.below(12), r.f() < 0.5);
        let n = self.host.toy.switches().len() + 1;
        let b = self.host.toy.buttons(&self.host.ctx).len() + 2;
        let e = match k {
            0 => In::Mark { t },
            1 => In::Rules,
            2 => In::Origins,
            3 => In::Demo { t },
            4 => In::Close,
            5 => In::Switch { i: r.below(n), on },
            6 => In::Press { i: r.below(b), t },
            7 => In::Back { t },
            8 => In::Reader { on },
            9 => In::Text {
                scale: r.f() * 2.0 + 0.5,
            },
            10 => In::React(crate::chrome::Reaction {
                feel: [
                    None,
                    Some(crate::chrome::Feel::Love),
                    Some(crate::chrome::Feel::Meh),
                ][r.below(3)],
                laggy: on,
            }),
            // (not `In::Frame`: a frame says it once, as it starts; the kit's own tests send it at random)
            _ => In::Wing {
                kind: crate::museum::Kind::ALL[r.below(crate::museum::Kind::ALL.len())],
            },
        };
        self.act(format!("the frame sends {e:?}"));
        self.host.send(e);
    }

    /// The toy's first second, left alone: what it buzzes the phone with before any touch (a warning, not a
    /// failure: a geyser's burst felt in the hand is a toy's choice, but Catatumbo's opening stroke buzzing at
    /// full power before anyone touched it was a bug). Every run plays it, so a seed's actions begin a second
    /// in (runs logged before December 1, 2026 replay a second earlier).
    pub(super) fn untouched(&mut self) -> Option<String> {
        let mut felt = Vec::new();
        for _ in 0..60 {
            self.t += 1.0 / 60.0;
            self.host.update(self.t);
            super::beat();
            for e in self.host.take_events() {
                if let crate::chrome::Out::Haptic { haptic } = e {
                    felt.push(haptic);
                }
            }
        }
        felt.first()
            .map(|h| format!("it buzzes the phone ({h:?}) in its first second, before any touch"))
    }

    /// `--deep`'s extras, what a phone or a browser does more rarely (found by the steam press's chaos
    /// sweeps): a window of any size down to a point (a browser dragged small, an iPad's slide-over, a 1x1
    /// first layout), junk handed to `restore` (a save from another build, cut short or with wild numbers),
    /// ten fingers at once, the app away with fingers down, a clock stepped back, and (in `run`) frames at
    /// 120 Hz.
    pub(super) fn extras(&mut self, dt: f64) {
        let Some(mut r) = self.deep.take() else {
            return;
        };
        if r.every(0.03, dt) {
            const ODD: [([u32; 2], f64); 5] = [
                ([1, 1], 1.0),
                ([640, 400], 2.0),
                ([2732, 240], 2.0),
                ([96, 2000], 3.0),
                ([1920, 1080], 1.0),
            ];
            let s = ODD[r.below(ODD.len())];
            self.resize(s);
            self.act(format!("odd size {:?} at {}", s.0, s.1));
        }
        if r.every(0.04, dt) {
            let saved = self.host.toy.save().unwrap_or_default();
            let cut = r.below(saved.len().max(1));
            let junk = match r.below(7) {
                0 => saved.chars().take(cut).collect::<String>(),
                1 => "{}".to_string(),
                2 => "null".to_string(),
                3 => "[]".to_string(),
                4 => saved.replace(|c: char| c.is_ascii_digit(), "9"),
                5 => saved.replace(|c: char| c.is_ascii_digit(), "0"),
                _ => JUNK.to_string(),
            };
            self.host.toy.restore(&mut self.host.ctx, &junk);
            self.act(format!(
                "restored junk: {}",
                junk.chars().take(80).collect::<String>()
            ));
        }
        if r.every(0.03, dt) {
            let [w, h] = self.points();
            for k in 0..10 {
                let a = [r.f() * w, r.f() * h];
                let b = [r.f() * w, r.f() * h];
                let s = r.range(0.1, 2.0);
                self.down(a, b, s, 3.0 + k as f64);
            }
            self.act("ten fingers".into());
        }
        // the app away with fingers still down (a call, the lock button, a swipe home mid-drag): the host
        // cancels them; the monkey's fingers then move and lift as a platform's late events, nobody's
        if r.every(0.03, dt) && !self.fingers.is_empty() {
            self.host.pause();
            let away = r.range(1.0, 60.0);
            self.t += away;
            self.act(format!(
                "away for {away:.0}s with {} fingers down",
                self.fingers.len()
            ));
        }
        // a clock that steps back (a frame's clock rebased, a save from a later moment: Frost's keys once
        // beat wrong under one); the host hands the toy dt 0, and its own `t` goes back. The fingers lift
        // first: a platform never times a finger's move before its own down
        if r.every(0.03, dt) {
            self.lift_all();
            let back = r.range(0.02, 3.0);
            self.t -= back;
            self.act(format!("the clock stepped back {back:.2}s"));
        }
        self.deep = Some(r);
    }

    /// The app away and back, the phone turned, night, Reduce Motion, saved and given back.
    pub(super) fn life(&mut self, dt: f64) {
        if self.rng.every(0.03, dt) {
            self.lift_all();
            self.host.pause();
            let away = if self.rng.f() < 0.2 {
                self.rng.range(600.0, 10800.0)
            } else {
                self.rng.range(1.0, 60.0)
            };
            self.t += away;
            self.act(format!("away for {away:.0}s"));
        }
        if self.rng.every(0.03, dt) {
            let s = SIZES[self.rng.below(SIZES.len())];
            self.resize(s);
            self.act(format!("size {:?} at {} pixels a point", s.0, s.1));
        }
        if self.rng.every(0.03, dt) {
            let on = !self.host.ctx.night;
            self.host.set_night(on);
            self.act(format!("night {on}"));
        }
        if self.rng.every(0.03, dt) {
            let on = !self.host.ctx.reduce_motion;
            self.host.set_reduce_motion(on);
            self.act(format!("reduce motion {on}"));
        }
        if self.rng.every(0.05, dt) {
            if let Some(s) = self.host.toy.save() {
                self.host.toy.restore(&mut self.host.ctx, &s);
                // given back what it saved, it saves the same (a field restore drops, or a number that
                // changes on its way through the text, is lost each time the app goes away)
                if let Some(again) = self.host.toy.save() {
                    if again != s {
                        let at = s
                            .bytes()
                            .zip(again.bytes())
                            .position(|(a, b)| a != b)
                            .unwrap_or(s.len().min(again.len()));
                        let clip = |x: &str| {
                            x.chars()
                                .skip(at.saturating_sub(30))
                                .take(70)
                                .collect::<String>()
                        };
                        self.fail(format!(
                            "what it saves changes once given back: …{}… became …{}…",
                            clip(&s),
                            clip(&again)
                        ));
                    }
                }
            }
            self.act("saved and restored".into());
        }
    }

    /// Back to where the toy starts, for measuring memory: fingers up, the sheet shut, the first size, and
    /// back until there is no way back (Terra: out of its toy, the card put away), then three seconds to
    /// settle (a closing card fades, a host lets its toy go) and a frame drawn. So a host's memory is
    /// compared with the same nothing open at the start and the end, whatever a seed left open.
    pub(super) fn settle(&mut self) {
        self.lift_all();
        self.host.info.close();
        let first = self.first;
        self.resize(first);
        // (each wait first: a toy still opening, or a host's leaving still under way, has no way back yet)
        for _ in 0..6 {
            for _ in 0..180 {
                self.t += 1.0 / 60.0;
                self.host.update(self.t);
                super::beat();
            }
            if self.host.toy.back(&self.host.ctx).is_none() {
                break;
            }
            self.host.toy.go_back(&mut self.host.ctx, self.t);
        }
        for _ in 0..180 {
            self.t += 1.0 / 60.0;
            self.host.update(self.t);
            super::beat();
        }
        self.host.draw(&self.target.view);
        let _ = self
            .host
            .ctx
            .gpu
            .device
            .poll(wgpu::PollType::wait_indefinitely());
    }

    pub(super) fn resize(&mut self, s: ([u32; 2], f64)) {
        if s != self.size {
            self.size = s;
            self.target = Offscreen::new(&self.host.ctx.gpu, s.0[0], s.0[1]);
            self.host.resize(s.0[0], s.0[1], s.1);
        }
    }

    /// What the toy says must be numbers: its places, its buttons, what it saves.
    pub(super) fn invariants(&mut self, deep: bool) {
        let bad = |p: &[f64; 2]| !p[0].is_finite() || !p[1].is_finite();
        for (n, p) in self.host.anchors() {
            if bad(&p) {
                self.fail(format!("place \"{n}\" is {p:?}"));
            }
        }
        if !deep {
            return;
        }
        for (n, p) in self.host.toy.buttons(&self.host.ctx) {
            if bad(&p) {
                self.fail(format!("button \"{n}\" is at {p:?}"));
            }
        }
        // the words it places (a NaN there is `null` in the chrome's JSON, which the iPhone's frame can't
        // read at all), and the chrome as a frame reads it
        if let Some(l) = self.host.toy.label(&self.host.ctx) {
            if l.at.iter().any(|x| !x.is_finite()) || !l.alpha.is_finite() {
                self.fail(format!("its label is at {:?}, alpha {}", l.at, l.alpha));
            }
        }
        match serde_json::to_value(self.host.chrome()) {
            Ok(v) => {
                let mut nulls = Vec::new();
                chrome_nulls(&v, String::new(), &mut nulls);
                if let Some(at) = nulls.first() {
                    self.fail(format!("the chrome has null at {at}"));
                }
            }
            Err(e) => self.fail(format!("the chrome isn't JSON: {e}")),
        }
        if let Some(s) = self.host.toy.save() {
            if let Some(w) = not_a_number(&s) {
                let at = s.find(w).unwrap_or(0);
                let clip: String = s.chars().skip(at.saturating_sub(40)).take(80).collect();
                self.fail(format!("what it saves has {w}: …{clip}…"));
            }
            // serde_json writes a NaN or infinity as null: a null where a number was
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) {
                let mut nulls = Vec::new();
                walk(&v, String::new(), &mut self.numbers, &mut nulls);
                if let Some(at) = nulls.first() {
                    self.fail(format!(
                        "what it saves has null where it had a number (a NaN or infinity, or a number saved as an Option that became None): {at}"
                    ));
                }
            }
        }
    }
}

/// A save no build wrote: numbers at the ends of a double, a zoom of 0, names that name nothing.
const JUNK: &str = "{\"camera\":{\"lon\":1e308,\"lat\":-1e308,\"zoom\":0,\"roll\":1e300},\"t\":1e308,\"day\":-1e308,\"minutes\":1e308,\"known\":[\"\",\"x\"]}";

/// The chrome's parts that may be `null` (absent); a `null` anywhere else is a number that wasn't one.
const NULLABLE: [&str; 12] = [
    ".about",
    ".sheet",
    ".caption",
    ".label",
    ".title",
    ".back",
    ".mark.at",
    ".sheet.style",
    ".sheet.wing",
    ".reaction",
    ".reaction.feel",
    ".halls",
];

fn chrome_nulls(v: &serde_json::Value, path: String, out: &mut Vec<String>) {
    use serde_json::Value as V;
    match v {
        V::Null if !NULLABLE.contains(&path.as_str()) => out.push(path),
        V::Array(a) => a
            .iter()
            .for_each(|x| chrome_nulls(x, format!("{path}[]"), out)),
        V::Object(o) => o
            .iter()
            .for_each(|(k, x)| chrome_nulls(x, format!("{path}.{k}"), out)),
        _ => {}
    }
}

/// "NaN" or "inf" as a word in what a toy saves (a float printed by Rust's `{}`), or None.
pub(super) fn not_a_number(s: &str) -> Option<&'static str> {
    let b = s.as_bytes();
    let word = |w: &str| {
        s.match_indices(w).any(|(i, _)| {
            let before = i == 0 || !b[i - 1].is_ascii_alphanumeric();
            let j = i + w.len();
            let after = j >= b.len() || !b[j].is_ascii_alphanumeric();
            before && after
        })
    };
    ["NaN", "inf"].into_iter().find(|w| word(w))
}

/// The numbers' paths in a saved JSON value (into `numbers`), and the paths that are null now but held a
/// number before (into `nulls`).
fn walk(
    v: &serde_json::Value,
    path: String,
    numbers: &mut HashSet<String>,
    nulls: &mut Vec<String>,
) {
    use serde_json::Value as V;
    match v {
        V::Number(_) => {
            numbers.insert(path);
        }
        V::Null if numbers.contains(&path) => nulls.push(path),
        V::Array(a) => a
            .iter()
            .for_each(|x| walk(x, format!("{path}[]"), numbers, nulls)),
        V::Object(o) => o
            .iter()
            .for_each(|(k, x)| walk(x, format!("{path}.{k}"), numbers, nulls)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_new_place_moves_few_draws() {
        let at = |n: usize| {
            (0..n)
                .map(|i| (format!("toy{i}"), [0.0, 0.0]))
                .collect::<Vec<_>>()
        };
        let (before, mut after) = (at(60), at(60));
        after.insert(17, ("newcomer".into(), [0.0, 0.0]));
        let mut rng = Rng(7);
        let moved = (0..10_000)
            .filter(|_| {
                let w = rng.next();
                pick_named(&before, w).0 != pick_named(&after, w).0
            })
            .count();
        // about 1 in 61 draws goes to the newcomer; none moves between the others
        assert!(moved < 400, "{moved} of 10000 draws moved");
        let mut rng = Rng(7);
        for _ in 0..10_000 {
            let w = rng.next();
            let (b, a) = (&pick_named(&before, w).0, &pick_named(&after, w).0);
            assert!(a == b || a == "newcomer", "{b} became {a}");
        }
    }

    use super::*;

    #[test]
    fn a_null_where_a_number_was() {
        let mut seen = HashSet::new();
        let (a, b) = (
            serde_json::json!({"day": 3.5, "flock": [[1.0, 2.0]], "pick": null}),
            serde_json::json!({"day": null, "flock": [[1.0, null]], "pick": null}),
        );
        let mut nulls = Vec::new();
        walk(&a, String::new(), &mut seen, &mut nulls);
        assert!(nulls.is_empty());
        walk(&b, String::new(), &mut seen, &mut nulls);
        assert_eq!(nulls, vec![".day".to_string(), ".flock[][]".to_string()]);
    }
}
