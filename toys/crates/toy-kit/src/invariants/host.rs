//! A toy on the host, played by everything a frame can send it: real fingers (on the mark, on the toy's buttons,
//! anywhere), the chrome's `In` as the JSON a frame writes (and junk), a clock that hitches, jumps, runs back or
//! says NaN, sizes down to a pixel and scales that aren't, night and Reduce Motion, a toy asking for its demo
//! and putting it away. What must hold:
//!
//! - the fingers the toy is handed are whole: each a down, moves, then one up or cancel (the demo's ghost
//!   fingers too), and none is left down once the real ones have lifted and the demo is over; every place
//!   a number, though a platform sends a NaN or an infinity; none is still down once the app has gone away;
//! - the toy's clock is a clock: every `t` and `dt` a number, `dt` in 0..0.1;
//! - the toy is asked only for the buttons and switches it has, at a size in points that is a number;
//! - the chrome is always JSON every frame can read: no `null` where a number goes.

use super::{each, Rng};
use crate::chrome::In;
use crate::info::{Demo, Rules, Stroke};
use crate::switches::Switch;
use crate::{Ctx, Gpu, Host, Label, MemoryAssets, Phase, PointerEvent, Toy};
use std::collections::HashMap;

/// What the probe was set up to be (each seed its own).
#[derive(Clone, Default)]
struct Setup {
    demo: Vec<Stroke>,
    rules: bool,
    origins: bool,
    switches: usize,
    buttons: usize,
    back: bool,
    /// The probe asks for its demo (as Terra does for a toy it holds) this often a frame, and puts it away.
    asks: f64,
    top: bool,
}

/// A toy that has every part of the chrome and checks what the host hands it.
struct Probe {
    setup: Setup,
    down: HashMap<u64, bool>,
    wrong: Vec<String>,
    on: Vec<bool>,
    frame: u64,
}

impl Probe {
    fn wrong(&mut self, what: String) {
        if self.wrong.len() < 10 {
            self.wrong.push(what);
        }
    }
    fn points_ok(&mut self, ctx: &Ctx, when: &str) {
        let p = ctx.points();
        if !(p[0].is_finite() && p[1].is_finite() && p[0] > 0.0 && p[1] > 0.0) {
            self.wrong(format!("{when}: the screen is {p:?} points"));
        }
    }
}

impl Toy for Probe {
    fn new(_: &mut Ctx) -> anyhow::Result<Self> {
        Ok(Probe {
            setup: Setup::default(),
            down: HashMap::new(),
            wrong: Vec::new(),
            on: Vec::new(),
            frame: 0,
        })
    }
    fn resize(&mut self, ctx: &mut Ctx) {
        self.points_ok(ctx, "resize");
    }
    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let was = self.down.get(&e.id).copied().unwrap_or(false);
        match e.phase {
            Phase::Down if was => self.wrong(format!("finger {} down twice", e.id)),
            Phase::Move | Phase::Up | Phase::Cancel if !was => {
                self.wrong(format!("finger {} {:?} without a down", e.id, e.phase))
            }
            _ => {}
        }
        self.down.insert(
            e.id,
            e.phase == Phase::Down || (was && e.phase == Phase::Move),
        );
        if !(e.x.is_finite() && e.y.is_finite() && e.t.is_finite()) {
            self.wrong(format!("finger {:?}", e));
        }
        self.points_ok(ctx, "pointer");
    }
    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.frame += 1;
        if !t.is_finite() || !dt.is_finite() || !(0.0..=0.1).contains(&dt) {
            self.wrong(format!("update at t {t}, dt {dt}"));
        }
        // a host's asks, as Terra makes them for a toy it holds (seeded by the frame, so a seed is a seed)
        let k = self.frame.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 11;
        let u = k as f64 / (1u64 << 53) as f64;
        if u < self.setup.asks {
            ctx.show_info();
        } else if u < 2.0 * self.setup.asks {
            ctx.hide_info();
        }
        if u > 0.97 {
            ctx.feel(crate::Haptic::Firm);
        }
    }
    fn draw(&mut self, _: &mut Ctx, _: &wgpu::TextureView) {}
    fn demo(&self, _: &Ctx) -> Option<Demo> {
        (!self.setup.demo.is_empty()).then(|| Demo::new("Try this.", self.setup.demo.clone()))
    }
    fn rules(&self) -> Option<Rules> {
        self.setup.rules.then(|| Rules::lines(&["One.", "Two."]))
    }
    fn origins(&self) -> Option<Rules> {
        self.setup.origins.then(|| Rules::lines(&["Where."]))
    }
    fn switches(&self) -> Vec<Switch> {
        (0..self.setup.switches)
            .map(|i| Switch::new("Rule", self.on.get(i).copied().unwrap_or(true)))
            .collect()
    }
    fn set_switch(&mut self, _: &mut Ctx, i: usize, on: bool) {
        if i >= self.setup.switches {
            self.wrong(format!("switch {i} of {}", self.setup.switches));
        }
        self.on.resize(self.setup.switches.max(i + 1), true);
        self.on[i] = on;
    }
    fn buttons(&self, ctx: &Ctx) -> Vec<(String, [f64; 2])> {
        // as many as the setup says, moving every frame as Terra's lights do
        let p = ctx.points();
        (0..self.setup.buttons)
            .map(|i| {
                let a = self.frame as f64 * 0.01 + i as f64;
                (
                    format!("light {i}"),
                    [p[0] * (0.5 + 0.4 * a.cos()), p[1] * (0.5 + 0.4 * a.sin())],
                )
            })
            .collect()
    }
    fn press(&mut self, ctx: &mut Ctx, i: usize, t: f64) {
        if i >= self.buttons(ctx).len() || !t.is_finite() {
            self.wrong(format!(
                "pressed button {i} of {} at {t}",
                self.setup.buttons
            ));
        }
    }
    fn back(&self, _: &Ctx) -> Option<String> {
        self.setup.back.then(|| "Back".into())
    }
    fn go_back(&mut self, _: &mut Ctx, t: f64) {
        if !t.is_finite() {
            self.wrong(format!("back at {t}"));
        }
    }
    fn label(&self, ctx: &Ctx) -> Option<Label> {
        let p = ctx.points();
        Some(Label {
            at: [10.0, 10.0, p[0] - 20.0, 80.0],
            alpha: (self.frame as f64 * 0.02).sin().abs(),
            dark: true,
            lines: vec!["Name".into(), "Place".into(), "Line".into()],
        })
    }
    fn card_at_top(&self, _: &Ctx) -> bool {
        self.setup.top
    }
}

/// The one device the cases share (and the kit's other GPU tests: `gpu::shared`).
fn gpu() -> Option<Gpu> {
    crate::gpu::shared()
}

fn setup(r: &mut Rng) -> Setup {
    let mut demo = Vec::new();
    for _ in 0..r.below(4) {
        let (a, b) = (
            [r.range(0.0, 400.0), r.range(0.0, 800.0)],
            [r.range(0.0, 400.0), r.range(0.0, 800.0)],
        );
        let start = r.range(0.0, 2.0);
        demo.push(match r.below(4) {
            0 => Stroke::tap(start, a),
            1 => Stroke::drag(start, r.tame(0.0, 2.0), a, b),
            2 => Stroke::hold(start, r.range(0.0, 2.0), a),
            _ => Stroke {
                start,
                seconds: r.range(0.0, 1.0),
                path: Vec::new(),
            },
        });
    }
    Setup {
        demo,
        rules: r.chance(0.6),
        origins: r.chance(0.5),
        switches: r.below(4),
        buttons: r.below(4),
        back: r.chance(0.5),
        asks: if r.chance(0.5) {
            r.range(0.0, 0.02)
        } else {
            0.0
        },
        top: r.chance(0.3),
    }
}

/// What a frame could send: the `In` messages as JSON, with indices that are stale or past the end, and junk.
fn message(r: &mut Rng, t: f64) -> String {
    let i = r.below(8);
    match r.below(15) {
        0 => format!(r#"{{"frame": {{"native_chrome": {}}}}}"#, r.chance(0.5)),
        1 => format!(r#"{{"mark": {{"t": {t}}}}}"#),
        2 => r#""rules""#.into(),
        3 => r#""origins""#.into(),
        4 => format!(r#"{{"demo": {{"t": {t}}}}}"#),
        5 => r#""close""#.into(),
        6 => format!(r#"{{"switch": {{"i": {i}, "on": {}}}}}"#, r.chance(0.5)),
        7 => format!(r#"{{"press": {{"i": {i}, "t": {t}}}}}"#),
        8 => format!(r#"{{"back": {{"t": {t}}}}}"#),
        9 => format!(r#"{{"reader": {{"on": {}}}}}"#, r.chance(0.5)),
        11 if r.chance(0.5) => {
            let k = ["look", "sound", "real", "place", "nowhere"][r.below(5)];
            format!(r#"{{"wing": {{"kind": "{k}"}}}}"#)
        }
        10 => {
            let junk = [
                "",
                "null",
                "{}",
                r#"{"switch": {"i": -1, "on": true}}"#,
                r#"{"press": {"i": 1e30, "t": 0}}"#,
                r#"{"mark": {"t": "soon"}}"#,
                r#"{"back": {}}"#,
                r#""warp""#,
                "[1, 2",
                r#"{"frame": {"native_chrome": true}, "x": 1}"#,
            ];
            junk[r.below(junk.len())].into()
        }
        12 => {
            let scale = [r.range(0.0, 3.0), -1.0, 0.0, 1e300, -1e300][r.below(5)];
            format!(r#"{{"text": {{"scale": {scale:e}}}}}"#)
        }
        11 => {
            let k = ["look", "sound", "real", "place", "nowhere"][r.below(5)];
            format!(r#"{{"hall": {{"kind": "{k}"}}}}"#)
        }
        13 => {
            let feel = ["\"love\"", "\"meh\"", "null", "\"adore\""][r.below(4)];
            format!(
                r#"{{"react": {{"feel": {feel}, "laggy": {}}}}}"#,
                r.chance(0.5)
            )
        }
        14 => {
            let ask = [
                r#""start""#,
                r#"{"join": "BKTW"}"#,
                r#"{"join": "AEIOU"}"#,
                r#""leave""#,
                r#""opened""#,
                r#""closed""#,
                r#"{"got": "{\"you\":1,\"here\":[0,1]}"}"#,
                r#"{"got": "{\"from\":0,\"m\":\"x\"}"}"#,
                r#"{"got": "{\"full\":true}"}"#,
                r#"{"got": "]["}"#,
            ];
            format!(r#"{{"together": {}}}"#, ask[r.below(ask.len())])
        }
        _ => format!(r#"{{"switch": {{"i": {}, "on": false}}}}"#, 1usize << 60),
    }
}

/// Where a `null` may stand in the chrome's JSON (an absent optional part); anywhere else is a number lost.
const NULLABLE: [&str; 16] = [
    ".about",
    ".sheet",
    ".caption",
    ".label",
    ".title",
    ".back",
    ".mark.at",
    ".sheet.style",
    ".sheet.wing",
    ".events",
    ".reaction",
    ".reaction.feel",
    ".together",
    ".together.code",
    ".together.join",
    ".halls",
];

fn nulls(v: &serde_json::Value, path: String, out: &mut Vec<String>) {
    use serde_json::Value as V;
    match v {
        V::Null if !NULLABLE.contains(&path.as_str()) => out.push(path),
        V::Array(a) => a.iter().for_each(|x| nulls(x, format!("{path}[]"), out)),
        V::Object(o) => o
            .iter()
            .for_each(|(k, x)| nulls(x, format!("{path}.{k}"), out)),
        _ => {}
    }
}

/// One case's play: the host, its clock, the real fingers down, and what was done (the last of it is printed
/// with a failure).
struct Drive {
    host: Host<Probe>,
    t: f64,
    fingers: Vec<u64>,
    next: u64,
    log: Vec<String>,
    step: usize,
}

impl Drive {
    /// Real fingers: on the mark, on a button, anywhere; moving; lifting or cancelled.
    fn fingers(&mut self, r: &mut Rng) {
        let (pts, t) = (self.host.ctx.points(), self.t);
        if r.chance(0.08) {
            self.next += 1;
            let at = match r.below(3) {
                0 => crate::info::Info::spot(pts),
                1 => self
                    .host
                    .toy
                    .buttons(&self.host.ctx)
                    .first()
                    .map_or([pts[0] / 2.0, pts[1] / 2.0], |b| b.1),
                _ => [r.range(0.0, pts[0]), r.range(0.0, pts[1])],
            };
            let (id, [x, y]) = (self.next, at);
            let (x, y) = Self::now_and_then_nowhere(r, x, y);
            self.host.pointer(PointerEvent {
                id,
                phase: Phase::Down,
                x,
                y,
                t,
            });
            self.fingers.push(id);
            self.log.push(format!("{}: down {id}", self.step));
        }
        if !self.fingers.is_empty() && r.chance(0.3) {
            let id = self.fingers[r.below(self.fingers.len())];
            let phase = match r.below(10) {
                0..=5 => Phase::Move,
                6..=8 => Phase::Up,
                _ => Phase::Cancel,
            };
            let (x, y) = (r.range(0.0, pts[0]), r.range(0.0, pts[1]));
            let (x, y) = Self::now_and_then_nowhere(r, x, y);
            self.host.pointer(PointerEvent { id, phase, x, y, t });
            if phase != Phase::Move {
                self.fingers.retain(|f| *f != id);
            }
        }
    }

    /// A finger's place, or now and then one a platform should never send (NaN, an infinity, huge).
    fn now_and_then_nowhere(r: &mut Rng, x: f64, y: f64) -> (f64, f64) {
        if r.chance(0.2) {
            (r.wild(x, x), r.wild(y, y))
        } else {
            (x, y)
        }
    }

    /// The chrome's messages, as JSON (the frame core reads them so: frame.rs).
    fn message(&mut self, r: &mut Rng) {
        if r.chance(0.1) {
            let m = message(r, self.t);
            self.log.push(format!("{}: {m}", self.step));
            if let Ok(e) = serde_json::from_str::<In>(&m) {
                self.host.send(e);
            }
        }
    }

    /// Life: Reduce Motion, night, a size, a scale that isn't one, the app away.
    fn life(&mut self, r: &mut Rng) {
        if r.chance(0.01) {
            let on = !self.host.ctx.reduce_motion;
            self.host.set_reduce_motion(on);
            self.log.push(format!("{}: reduce motion {on}", self.step));
        }
        if r.chance(0.005) {
            self.host.set_night(r.chance(0.5));
        }
        if r.chance(0.005) {
            let (w, h) = (
                [1, 2, 750, 1179, 2048][r.below(5)],
                [1, 3, 1334, 2556, 2732][r.below(5)],
            );
            self.host.resize(w, h, r.wild(1.0, 3.0));
        }
        if r.chance(0.005) {
            // the app away with fingers still down: the host cancels them, so a lift the platform lost then
            // can't leave the toy holding a finger for good; the driver's fingers keep sending their moves
            // and lifts, as a platform's late ones, which are nobody's
            self.host.pause();
            self.log.push(format!("{}: away", self.step));
            let held: Vec<u64> = (self.host.toy.down.iter())
                .filter(|&(&id, &d)| d && id < 1 << 48)
                .map(|(&id, _)| id)
                .collect();
            assert!(
                held.is_empty(),
                "fingers {held:?} still down in the toy after the app went away, step {}",
                self.step
            );
        }
    }

    /// The clock: a frame, a hitch, a jump, a step back, or a time that isn't one; then the chrome as a frame
    /// reads it.
    fn tick(&mut self, r: &mut Rng) {
        self.t += match r.below(200) {
            0 => r.range(1.0, 3600.0),
            1 => -r.range(0.0, 1.0),
            2..=5 => r.range(0.1, 0.5),
            _ => 1.0 / 60.0,
        };
        let at = if r.chance(0.003) {
            r.wild(self.t, self.t)
        } else {
            self.t
        };
        self.host.update(at);
        let c = self.host.chrome();
        let j = serde_json::to_value(&c).unwrap();
        let mut bad = Vec::new();
        nulls(&j, String::new(), &mut bad);
        assert!(bad.is_empty(), "the chrome has null at {bad:?}: {j}");
        assert!(serde_json::to_string(&self.host.take_events()).is_ok());
        assert_eq!(
            c.sheet.is_some(),
            self.host.info.sheet_open(),
            "the chrome's sheet and the host's disagree at step {}",
            self.step
        );
    }

    /// Every real finger lifts, the demo and the sheet close, a few seconds pass: nothing is left down, and
    /// the probe found nothing wrong.
    fn end(&mut self) {
        for (k, id) in self.fingers.drain(..).enumerate() {
            let t = self.t;
            // (every other lift says nowhere: it still lifts)
            let x = if k % 2 == 0 { 1.0 } else { f64::NAN };
            self.host.pointer(PointerEvent {
                id,
                phase: Phase::Up,
                x,
                y: 1.0,
                t,
            });
        }
        // (closed again: an ask still waiting when the first closes opens the demo once more, as it should)
        self.host.toy.setup.asks = 0.0;
        for k in 0..1200 {
            if k % 300 == 0 {
                self.host.info.close();
            }
            self.t += 1.0 / 60.0;
            self.host.update(self.t);
        }
        let toy = &self.host.toy;
        let stuck: Vec<_> = toy
            .down
            .iter()
            .filter(|(_, d)| **d)
            .map(|(i, _)| *i)
            .collect();
        let tail = &self.log[self.log.len().saturating_sub(12)..];
        assert!(toy.wrong.is_empty(), "{:?}; last: {tail:?}", toy.wrong);
        assert!(
            stuck.is_empty(),
            "fingers left down {stuck:?}; last: {tail:?}"
        );
    }
}

#[test]
fn a_toy_on_the_host_played_by_any_frame() {
    let Some(g) = gpu() else {
        eprintln!("no GPU here: the host's invariants were not run");
        return;
    };
    each("host", 300, |r| {
        let ctx = Ctx::new(
            g.clone(),
            Box::new(MemoryAssets(HashMap::new())),
            1179,
            2556,
            3.0,
        );
        let mut host = Host::<Probe>::new(ctx).unwrap();
        host.toy.setup = setup(r);
        host.first_info.on = r.chance(0.7);
        let t = r.range(0.0, 1e6);
        let mut d = Drive {
            host,
            t,
            fingers: Vec::new(),
            next: 1,
            log: Vec::new(),
            step: 0,
        };
        for step in 0..1_500 {
            d.step = step;
            d.fingers(r);
            d.message(r);
            d.life(r);
            d.tick(r);
        }
        d.end();
    });
}

#[test]
fn a_phone_up_for_a_month_gives_its_toys_the_seconds_the_checks_do() {
    let mut o = crate::frame::Origin::default();
    // a month of standby: CACurrentMediaTime is 2.6 million seconds
    let boot = 2.6e6 + 0.123_456_7;
    assert_eq!(o.at(boot), crate::frame::Origin::START);
    let mut last = 1.0f32;
    for i in 1..=600 {
        let t = o.at(boot + i as f64 / 60.0);
        assert!((t - 1.0 - i as f64 / 60.0).abs() < 1e-9);
        // what a toy hands its shader moves every frame, by a frame
        let s = t as f32;
        assert!(
            s > last && ((s - last) * 60.0 - 1.0).abs() < 0.01,
            "{last} to {s}"
        );
        last = s;
    }
    // unrebased, the same frames stand still or jump by a quarter of a second
    let steps: Vec<f32> = (0..4).map(|i| (boot + i as f64 / 60.0) as f32).collect();
    assert!(steps.windows(2).any(|w| w[1] == w[0]));
    // a time that isn't one passes through (the host keeps its last)
    assert!(o.at(f64::NAN).is_nan());
    // and the chrome's times come back the same way
    let mut e: In = serde_json::from_str(r#"{"back": {"t": 2600010.5}}"#).unwrap();
    *e.time().unwrap() = o.at(*e.time().unwrap());
    assert!(matches!(e, In::Back { t } if (t - (1.0 + 10.5 - 0.123_456_7)).abs() < 1e-6));
}
