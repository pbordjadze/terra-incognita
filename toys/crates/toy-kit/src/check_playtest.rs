//! The playtest: is a toy fun to touch, and is a game fun to play? Measured, not felt. Every toy's check binary
//! has it, as it has the monkey, so a new toy or game gets the same test the day it lands.
//!
//! ```text
//! <toy>-check playtest [--out <dir>] [--size WxH] [--ppp n] [--seconds 120] [--seeds 1,2] [--feel-only] [--games-only] [--runs]
//! ```
//!
//! **Feel** (every toy). Three questions a reader's thumb asks, each answered from the pixels and the sound:
//! - *Is something happening in the first seconds?* The toy opened as on a first visit (its demo opening by
//!   itself), drawn ten times a second for ten seconds: how much of the screen moves, and how loud it is. Six of
//!   those frames go to `first-seconds.png`, for a fresh reader to say what they think they're meant to do.
//! - *Does a touch answer?* Twice opened side by side, the same seed, one touched and one not: a tap in the
//!   middle, a tap low on one side, a drag, a hold. What differs between the two is the toy's answer: how soon
//!   (milliseconds to the first changed frame), how much of the screen, how near the finger, whether it lasts
//!   (still there three seconds on) and how much the sound answers. A toy that differs from itself before any
//!   touch (its own clock, its own randomness) is told by its baseline, and judged against it.
//! - *Is there a reason to stay?* Left alone for two minutes: does it still move, and does it change from one
//!   half-minute to the next, or go still?
//!
//! **Games** (a toy whose rounds are a [`crate::rounds::Match`]: seen through `rounds::watch`, nothing asked of
//! the toy): bots play its seats (check_playtest_games.rs).
//!
//! What it can't tell, and says so in its report: whether it's beautiful, whether the answer *feels* good,
//! whether a win feels earned, whether anyone would come back tomorrow. It finds what is plainly missing (no
//! answer, a dead start, a game a mashing thumb wins) so a person's thumb is spent on what can't be measured.
//!
//! `--runs`: play it as a game of runs even if no note comes in its first seconds (a go that ends
//! only after a minute: watch.rs).
//!
//! `--out` writes `playtest.json` (every measure) and `first-seconds.png` there.

use super::*;
use serde::Serialize;

#[path = "check_playtest_games.rs"]
mod games;

/// A frame's pixel counts as changed past this much in any channel (of 255).
const CHANGED: u8 = 24;
/// The answer near a finger: within this many points of it.
const NEAR_PT: f64 = 60.0;
const RATE: f64 = 48_000.0;
const DT: f64 = 1.0 / 60.0;

/// A toy opened for the playtest: its host, a target to draw it to, its clock and the sound it made.
pub(super) struct Rig<T: Toy> {
    pub(super) host: Host<T>,
    target: Offscreen,
    pub(super) t: f64,
    /// Points.
    pub(super) size: [f64; 2],
    ppp: f64,
    /// The left channel since the last `take_sound`.
    sound: Vec<f32>,
    buf: Vec<f32>,
}

impl<T: Toy> Rig<T> {
    pub(super) fn open(
        gpu: &Gpu,
        name: &str,
        s: ([u32; 2], f64),
        first: bool,
    ) -> anyhow::Result<Rig<T>> {
        let mut m = Measures::default();
        let (mut host, _data) = open::<T>(gpu, name, s, &mut m)?;
        host.first_info.on = first;
        Host::<T>::prepare_audio(host.synth.as_ref(), RATE);
        host.update(0.0);
        Ok(Rig {
            host,
            target: Offscreen::new(gpu, s.0[0], s.0[1]),
            t: 0.0,
            size: [s.0[0] as f64 / s.1, s.0[1] as f64 / s.1],
            ppp: s.1,
            sound: Vec::new(),
            buf: vec![0.0; (RATE * DT).round() as usize * 2],
        })
    }

    /// A 60th of a second on, the sound for it pulled.
    pub(super) fn step(&mut self) {
        self.t += DT;
        self.host.update(self.t);
        let _ = self.host.take_events();
        Host::<T>::audio(self.host.synth.as_ref(), &mut self.buf, 2, RATE);
        self.sound.extend(self.buf.iter().step_by(2));
        beat();
    }

    pub(super) fn finger(&mut self, id: u64, phase: Phase, [x, y]: [f64; 2]) {
        self.host.pointer(PointerEvent {
            id,
            phase,
            x,
            y,
            t: self.t,
        });
    }

    /// The frame now, RGBA, rows top down.
    pub(super) fn frame(&mut self) -> Vec<u8> {
        self.host.draw(&self.target.view);
        let gpu = &self.host.ctx.gpu;
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        self.target.read(gpu)
    }

    fn take_sound(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.sound)
    }

    fn px(&self) -> [u32; 2] {
        [self.target.width, self.target.height]
    }
}

fn rms(s: &[f32]) -> f64 {
    if s.is_empty() {
        return 0.0;
    }
    (s.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / s.len() as f64).sqrt()
}

/// How two frames differ: the share of pixels changed, the share within `NEAR_PT` of `near` (points), and
/// the changed pixels' middle (points).
pub(super) struct Diff {
    pub(super) share: f64,
    near: f64,
    middle: Option<[f64; 2]>,
}

pub(super) fn diff(a: &[u8], b: &[u8], [w, h]: [u32; 2], ppp: f64, near: Option<[f64; 2]>) -> Diff {
    let (mut n, mut all, mut nn, mut nall, mut sx, mut sy) =
        (0usize, 0usize, 0usize, 0usize, 0.0, 0.0);
    let r2 = (NEAR_PT * ppp).powi(2);
    // (every other pixel each way: a quarter of the work, the same answer)
    for y in (0..h).step_by(2) {
        for x in (0..w).step_by(2) {
            let i = ((y * w + x) * 4) as usize;
            let ch = (0..3).any(|c| a[i + c].abs_diff(b[i + c]) > CHANGED);
            all += 1;
            if ch {
                n += 1;
                sx += x as f64;
                sy += y as f64;
            }
            if let Some([fx, fy]) = near {
                let (dx, dy) = (x as f64 - fx * ppp, y as f64 - fy * ppp);
                if dx * dx + dy * dy <= r2 {
                    nall += 1;
                    nn += ch as usize;
                }
            }
        }
    }
    Diff {
        share: n as f64 / all.max(1) as f64,
        near: nn as f64 / nall.max(1) as f64,
        middle: (n > 0).then(|| [sx / n as f64 / ppp, sy / n as f64 / ppp]),
    }
}

/// A touch the playtest makes: where the finger is `s` seconds after it came down, and when it lifts.
#[derive(Clone, Copy, Debug, Serialize)]
enum Gesture {
    Tap([f64; 2]),
    Drag([f64; 2], [f64; 2], f64),
    Hold([f64; 2], f64),
}

impl Gesture {
    fn at(&self, s: f64) -> [f64; 2] {
        match *self {
            Gesture::Tap(p) | Gesture::Hold(p, _) => p,
            Gesture::Drag(a, b, d) => {
                let k = (s / d).clamp(0.0, 1.0);
                [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
            }
        }
    }
    fn lasts(&self) -> f64 {
        match *self {
            Gesture::Tap(_) => 0.08,
            Gesture::Drag(_, _, d) | Gesture::Hold(_, d) => d,
        }
    }
    fn name(&self) -> &'static str {
        match self {
            Gesture::Tap(_) => "tap",
            Gesture::Drag(..) => "drag",
            Gesture::Hold(..) => "hold",
        }
    }
}

/// How a toy answered one touch.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Answer {
    pub gesture: String,
    pub at: [f64; 2],
    /// The share of the screen that differed between the two before the touch (each frame, the most).
    pub baseline: f64,
    /// Milliseconds from the finger's down to the first frame that differs past the baseline (None: never, in
    /// three seconds).
    pub latency_ms: Option<f64>,
    /// The most of the screen that differed, and of the circle round the finger.
    pub peak: f64,
    pub near_peak: f64,
    /// The answer's middle, its distance from the finger (points), at its peak.
    pub off_finger_pt: Option<f64>,
    /// Still differing three seconds after the finger came down (a mark left, a world changed).
    pub lasting: f64,
    /// The sound's answer: the two sounds' difference, as a share of the untouched sound's level (None: both
    /// silent), and the same before the touch.
    pub sound: Option<f64>,
    pub sound_baseline: Option<f64>,
}

/// Seconds before the touch (the two run side by side, the baseline measured in the last of them).
const BEFORE: f64 = 3.0;
const AFTER: f64 = 3.0;

fn probe<T: Toy>(gpu: &Gpu, name: &str, s: ([u32; 2], f64), g: Gesture) -> anyhow::Result<Answer> {
    let mut a = Rig::<T>::open(gpu, name, s, false)?;
    let mut b = Rig::<T>::open(gpu, name, s, false)?;
    let mut ans = Answer {
        gesture: g.name().into(),
        at: g.at(0.0),
        ..Answer::default()
    };
    let (dims, ppp) = (a.px(), a.ppp);
    let frames = (BEFORE / DT).round() as usize;
    for i in 0..frames {
        a.step();
        b.step();
        if i + 60 >= frames && i % 6 == 0 {
            let d = diff(&a.frame(), &b.frame(), dims, ppp, None);
            ans.baseline = ans.baseline.max(d.share);
        }
    }
    let (sa, sb) = (a.take_sound(), b.take_sound());
    ans.sound_baseline = sound_diff(&sa[sa.len() / 3..], &sb[sb.len() / 3..]);
    let threshold = (ans.baseline * 3.0).max(0.002);
    b.finger(1, Phase::Down, g.at(0.0));
    let (mut up, after) = (false, (AFTER / DT).round() as usize);
    for i in 0..after {
        let s_in = (i + 1) as f64 * DT;
        a.step();
        b.step();
        if !up && s_in >= g.lasts() {
            b.finger(1, Phase::Up, g.at(s_in));
            up = true;
        } else if !up {
            b.finger(1, Phase::Move, g.at(s_in));
        }
        // (every frame for the first third of a second, for the latency; then ten a second)
        if i < 20 || i % 6 == 0 || i + 1 == after {
            let d = diff(&a.frame(), &b.frame(), dims, ppp, Some(g.at(s_in)));
            if ans.latency_ms.is_none()
                && (d.share > threshold || (d.near > 0.05 && ans.baseline < 0.002))
            {
                ans.latency_ms = Some(s_in * 1000.0);
            }
            if d.share > ans.peak {
                ans.peak = d.share;
                ans.off_finger_pt = d.middle.map(|m| {
                    let f = g.at(s_in);
                    ((m[0] - f[0]).powi(2) + (m[1] - f[1]).powi(2)).sqrt()
                });
            }
            ans.near_peak = ans.near_peak.max(d.near);
            if i + 1 == after {
                ans.lasting = d.share;
            }
        }
    }
    ans.sound = sound_diff(&a.take_sound(), &b.take_sound());
    Ok(ans)
}

fn sound_diff(a: &[f32], b: &[f32]) -> Option<f64> {
    let level = rms(a).max(rms(b));
    if level < 1e-4 {
        return None;
    }
    let d: Vec<f32> = a.iter().zip(b).map(|(x, y)| x - y).collect();
    Some(rms(&d) / level)
}

/// The first ten seconds, untouched, as on a first visit; then left alone to two minutes.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Alone {
    /// The share of the screen that moved in a tenth of a second, each second of the first ten.
    pub motion: Vec<f64>,
    /// Its sound's level (RMS, full scale 1), the first three seconds and the first ten.
    pub sound_3s: f64,
    pub sound_10s: f64,
    /// Left alone: the share moving in a tenth of a second at 30, 60, 90 and 120 s.
    pub later_motion: Vec<[f64; 2]>,
    /// How much it changed over each half-minute, from 30 to 120 s.
    pub drift: Vec<[f64; 2]>,
    pub sound_late: f64,
}

fn alone<T: Toy>(
    gpu: &Gpu,
    name: &str,
    s: ([u32; 2], f64),
    seconds: f64,
    out: Option<&Path>,
) -> anyhow::Result<Alone> {
    let mut r = Rig::<T>::open(gpu, name, s, true)?;
    let (dims, ppp) = (r.px(), r.ppp);
    let mut al = Alone::default();
    let mut sheet = Vec::new();
    let mut prev = r.frame();
    let mut moved = vec![0.0f64; 10];
    for i in 1..=600usize {
        r.step();
        if i % 6 == 0 {
            let f = r.frame();
            let sec = ((i - 1) / 60).min(9);
            moved[sec] = moved[sec].max(diff(&prev, &f, dims, ppp, None).share);
            if [30, 120, 240, 360, 480, 600].contains(&i) {
                sheet.push(f.clone());
            }
            prev = f;
        }
        if i == 180 {
            al.sound_3s = rms(&r.sound);
        }
    }
    al.motion = moved;
    al.sound_10s = rms(&r.take_sound());
    if let Some(dir) = out {
        write_sheet(&dir.join("first-seconds.png"), &sheet, dims)?;
    }
    let mut last: Option<Vec<u8>> = None;
    let mut mark = 30.0;
    while mark <= seconds + 1e-9 {
        while r.t + DT * 0.5 < mark {
            r.step();
        }
        let now = r.frame();
        for _ in 0..6 {
            r.step();
        }
        let next = r.frame();
        al.later_motion
            .push([mark, diff(&now, &next, dims, ppp, None).share]);
        if let Some(l) = &last {
            al.drift.push([mark, diff(l, &now, dims, ppp, None).share]);
        }
        last = Some(now);
        mark += 30.0;
    }
    al.sound_late = rms(&r.take_sound());
    Ok(al)
}

/// Frames side by side, three to a row, at half size.
fn write_sheet(path: &Path, frames: &[Vec<u8>], [w, h]: [u32; 2]) -> anyhow::Result<()> {
    let (hw, hh) = (w / 2, h / 2);
    let cols = 3u32;
    let rows = (frames.len() as u32).div_ceil(cols).max(1);
    let gap = 6u32;
    let (sw, sh) = (cols * hw + (cols - 1) * gap, rows * hh + (rows - 1) * gap);
    let mut img = image::RgbaImage::from_pixel(sw, sh, image::Rgba([40, 40, 40, 255]));
    for (k, f) in frames.iter().enumerate() {
        let (ox, oy) = (
            (k as u32 % cols) * (hw + gap),
            (k as u32 / cols) * (hh + gap),
        );
        for y in 0..hh {
            for x in 0..hw {
                let i = (((y * 2) * w + x * 2) * 4) as usize;
                img.put_pixel(ox + x, oy + y, image::Rgba([f[i], f[i + 1], f[i + 2], 255]));
            }
        }
    }
    img.save(path)?;
    Ok(())
}

/// Everything the playtest measured of one toy.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Report {
    pub toy: String,
    pub demo_line: Option<String>,
    pub alone: Option<Alone>,
    pub answers: Vec<Answer>,
    pub game: Option<games::Played>,
    /// What looks plainly wrong for fun, in words.
    pub flags: Vec<String>,
    /// What this check can't tell.
    pub cannot_tell: Vec<String>,
}

fn feel_flags(r: &mut Report) {
    if let Some(a) = &r.alone {
        let first: f64 = a.motion.iter().take(3).cloned().fold(0.0, f64::max);
        if first < 0.003 {
            r.flags.push(format!(
                "still at the start: at most {:.2}% of the screen moves in the first 3 s",
                first * 100.0
            ));
        }
        if a.sound_3s < 1e-3 {
            r.flags.push("silent for the first 3 s".into());
        }
        let late = a.later_motion.last().map(|m| m[1]).unwrap_or(1.0);
        let drift = a.drift.iter().map(|d| d[1]).fold(0.0, f64::max);
        if !a.later_motion.is_empty() && late < 0.001 && drift < 0.01 {
            r.flags
                .push("goes still when left alone (nothing moves or changes by 2 min)".into());
        }
    }
    let answered: Vec<&Answer> = r
        .answers
        .iter()
        .filter(|a| a.latency_ms.is_some())
        .collect();
    if answered.is_empty() && !r.answers.is_empty() {
        r.flags
            .push("no touch answered visibly in 3 s (tap, drag or hold)".into());
    }
    for a in &r.answers {
        if a.latency_ms.is_none() {
            r.flags.push(format!(
                "the {} at {:.0},{:.0} drew no visible answer",
                a.gesture, a.at[0], a.at[1]
            ));
        } else if a.latency_ms.unwrap_or(0.0) > 150.0 {
            r.flags.push(format!(
                "the {} answered only after {:.0} ms (a thumb feels past 150)",
                a.gesture,
                a.latency_ms.unwrap_or(0.0)
            ));
        }
    }
    let sounds = r
        .answers
        .iter()
        .filter(|a| a.sound.unwrap_or(0.0) > a.sound_baseline.unwrap_or(0.0) * 2.0 + 0.05);
    if !r.answers.is_empty() && sounds.count() == 0 {
        r.flags.push("the sound doesn't answer a touch".into());
    }
    if r.answers.iter().any(|a| a.baseline > 0.02) {
        r.flags.push("differs from itself untouched (its own clock or randomness): answers judged against that".into());
    }
}

const CANNOT_TELL: [&str; 5] = [
    "whether it is beautiful, or its sound pleasant",
    "whether the answer to a touch feels good in the hand (only that it comes, how soon and how much)",
    "whether a reader understands what they are doing (fresh readers of first-seconds.png are for that)",
    "whether a win feels earned or a loss fair",
    "whether anyone comes back tomorrow",
];

fn playtest<T: Toy>(name: &'static str, args: &[String]) -> anyhow::Result<Report> {
    let flag = |k: &str| {
        args.iter()
            .position(|a| a == k)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let has = |k: &str| args.iter().any(|a| a == k);
    let size = flag("--size")
        .and_then(|s| {
            let (a, b) = s.split_once('x')?;
            Some([a.parse().ok()?, b.parse().ok()?])
        })
        .unwrap_or([390u32, 844]);
    let ppp: f64 = flag("--ppp").and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let seconds: f64 = flag("--seconds")
        .and_then(|s| s.parse().ok())
        .unwrap_or(120.0);
    let seeds: Vec<u64> = flag("--seeds")
        .map(|s| s.split(',').filter_map(|x| x.trim().parse().ok()).collect())
        .unwrap_or_else(|| vec![1, 2]);
    let out = flag("--out").map(PathBuf::from);
    if let Some(d) = &out {
        std::fs::create_dir_all(d)?;
    }
    let s = (size, ppp);
    let gpu = gpu()?;
    let mut r = Report {
        toy: name.into(),
        cannot_tell: CANNOT_TELL.iter().map(|c| c.to_string()).collect(),
        ..Report::default()
    };
    {
        let rig = Rig::<T>::open(&gpu, name, s, false)?;
        r.demo_line = rig.host.toy.demo(&rig.host.ctx).map(|d| d.line.clone());
    }
    if !has("--games-only") {
        r.alone = Some(alone::<T>(&gpu, name, s, seconds, out.as_deref())?);
        let [w, h] = [size[0] as f64 / ppp, size[1] as f64 / ppp];
        for g in [
            Gesture::Tap([w * 0.5, h * 0.5]),
            Gesture::Tap([w * 0.28, h * 0.72]),
            Gesture::Drag([w * 0.3, h * 0.62], [w * 0.7, h * 0.4], 0.8),
            Gesture::Hold([w * 0.62, h * 0.32], 1.5),
        ] {
            r.answers.push(probe::<T>(&gpu, name, s, g)?);
        }
        feel_flags(&mut r);
    }
    if !has("--feel-only") {
        r.game = games::play::<T>(&gpu, name, s, &seeds, seconds, has("--runs"))?;
        if let Some(g) = &r.game {
            r.flags.extend(g.flags.iter().cloned());
        }
    }
    if let Some(d) = &out {
        std::fs::write(d.join("playtest.json"), serde_json::to_string_pretty(&r)?)?;
    }
    Ok(r)
}

fn say(r: &Report) {
    println!("playtest {}", r.toy);
    if let Some(a) = &r.alone {
        let m: Vec<String> = a
            .motion
            .iter()
            .map(|x| format!("{:.1}", x * 100.0))
            .collect();
        println!("  first 10 s, % moving each second: {}", m.join(" "));
        println!(
            "  sound: first 3 s {:.4}, first 10 s {:.4}, later {:.4}",
            a.sound_3s, a.sound_10s, a.sound_late
        );
        let l: Vec<String> = a
            .later_motion
            .iter()
            .map(|x| format!("{:.0}s {:.2}%", x[0], x[1] * 100.0))
            .collect();
        println!("  alone, moving: {}", l.join(", "));
    }
    for a in &r.answers {
        println!(
            "  {:5} latency {:>6} peak {:5.1}% near {:5.1}% lasting {:5.1}% sound {} (baseline {:.2}%)",
            a.gesture,
            a.latency_ms.map(|l| format!("{l:.0}ms")).unwrap_or("never".into()),
            a.peak * 100.0,
            a.near_peak * 100.0,
            a.lasting * 100.0,
            a.sound.map(|s| format!("{s:.2}")).unwrap_or("silent".into()),
            a.baseline * 100.0
        );
    }
    if let Some(g) = &r.game {
        games::say(g);
    }
    for f in &r.flags {
        println!("  FLAG {f}");
    }
}

pub fn playtest_main<T: Toy>(name: &'static str, args: &[String]) {
    match playtest::<T>(name, args) {
        Ok(r) => say(&r),
        Err(e) => {
            eprintln!("playtest: {e:#}");
            std::process::exit(1);
        }
    }
}
