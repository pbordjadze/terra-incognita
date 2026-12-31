//! How a toy was played, measured by the kit for every toy a host holds (Dec 28 2026: "lots of data
//! collection ... because that will help us make this better"), so no toy does anything for it: how soon the
//! first finger came and how many, whether the sheet, the museum and the demo were opened (and the demo cut
//! short), how many switches were flipped and how many were left off, and the frame rate the reader really
//! saw. A game says what only it knows with one call: `Ctx::round_over` (a round ended, its score and how
//! many played) and `Ctx::linked` (a friend's link was opened, joined or failed).
//!
//! It all rides on the host's `Visit` (`chrome.rs`): counts and durations, never what was touched where, no
//! time of day, no id of anyone or any device. The Earth's own frame rate rides on Terra's `Note::Session`.

use serde::{Deserialize, Serialize};

/// A frame gap longer than this is a stutter the reader saw (under 20 frames a second).
const SLOW: f64 = 0.05;
/// A gap longer than this is the app away or the clock jumping, not a frame.
const AWAY: f64 = 5.0;
/// The most a count goes to (a monkey or a stuck finger can't send a number worth reading), and the most of a
/// score, of players and of frames a second: what the visits endpoint keeps (tools/visits/worker.js).
const MOST: u32 = 9_999;
const BEST: i64 = 1_000_000_000_000;
const PLAYERS: u32 = 64;
const FPS: u32 = 240;
/// The GPU's time for a frame is kept in whole milliseconds up to this (a longer one counts as this).
const GPU_MS: usize = 250;

/// What only a game knows (`Ctx::round_over`, `Ctx::linked`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Moment {
    /// A round ended: its score (the toy's own scale; None for a game without one) and the players in it.
    Round { score: Option<i64>, players: u8 },
    /// A step of play by link with a friend.
    Link(Link),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    /// This phone opened a game for a friend to join.
    Hosted,
    /// A friend's game was joined.
    Joined,
    /// Opening or joining failed, or the line was lost.
    Failed,
}

/// How the demo ended, if it played.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DemoEnd {
    /// It ran to its end.
    Watched,
    /// A tap closed it early.
    Cut,
}

fn zero(n: &u32) -> bool {
    *n == 0
}

/// One time in a toy, as played (zeros and nones are left out of what is sent).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Play {
    /// Milliseconds from the toy settling to the first real finger on it (None: never touched).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_touch_ms: Option<u32>,
    /// Real fingers that came down on the toy (the demo's ghost not counted).
    #[serde(skip_serializing_if = "zero")]
    pub touches: u32,
    /// Times the sheet (the rules and switches) was opened.
    #[serde(skip_serializing_if = "zero")]
    pub sheet: u32,
    /// Times the museum ("Where this comes from") was opened.
    #[serde(skip_serializing_if = "zero")]
    pub museum: u32,
    /// Times "Show me" was pressed.
    #[serde(skip_serializing_if = "zero")]
    pub show_me: u32,
    /// How the last demo ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub demo: Option<DemoEnd>,
    /// Switches flipped, and how many were off when the reader left.
    #[serde(skip_serializing_if = "zero")]
    pub flips: u32,
    #[serde(skip_serializing_if = "zero")]
    pub off: u32,
    /// Frames a second the reader saw (the platform's clock between frames), and the share of frames, in
    /// percent, that took longer than a twentieth of a second.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slow: Option<u32>,
    /// A frame's time on the GPU's clock, in whole milliseconds: the median, and the one frame in twenty that
    /// took longest (the frame core's timestamps, where the GPU has them, first work to last: `gpu/timer.rs`).
    /// Unlike `fps`, not held to the screen's rate, so it says how much room a toy has left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu_ms: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu_slow_ms: Option<u32>,
    /// The hottest the phone got: 0 as usual, 1 warm, 2 hot enough to slow itself, 3 critical (the frame's
    /// `In::Heat`, from the system's thermal state; None where the platform doesn't say).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hot: Option<u8>,
    /// Rounds ended, the best score among them, and the most players in one.
    #[serde(skip_serializing_if = "zero")]
    pub rounds: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub best: Option<i64>,
    #[serde(skip_serializing_if = "zero")]
    pub players: u32,
    /// Play by link: games opened for a friend, joined, failed.
    #[serde(skip_serializing_if = "zero")]
    pub hosted: u32,
    #[serde(skip_serializing_if = "zero")]
    pub joined: u32,
    #[serde(skip_serializing_if = "zero")]
    pub failed: u32,
}

impl Play {
    pub fn moment(&mut self, m: Moment) {
        let up = |n: &mut u32| *n = (*n + 1).min(MOST);
        match m {
            Moment::Round { score, players } => {
                up(&mut self.rounds);
                if let Some(s) = score {
                    let s = s.clamp(-BEST, BEST);
                    self.best = Some(self.best.map_or(s, |b| b.max(s)));
                }
                self.players = self.players.max((players as u32).min(PLAYERS));
            }
            Moment::Link(Link::Hosted) => up(&mut self.hosted),
            Moment::Link(Link::Joined) => up(&mut self.joined),
            Moment::Link(Link::Failed) => up(&mut self.failed),
        }
    }
}

/// Frame times and the rest, over one stretch (a time in a toy, or on the host's own screen).
#[derive(Clone, Debug, Default)]
pub struct Stretch {
    pub play: Play,
    /// When it began (the frame's seconds), from its first frame.
    start: Option<f64>,
    last: Option<f64>,
    frames: u32,
    seconds: f64,
    slow: u32,
    /// Frames timed on the GPU, by whole milliseconds (empty until the first).
    gpu: Vec<u32>,
    hot: Option<u8>,
}

impl Stretch {
    /// A frame at `t` (the frame's seconds, unclamped).
    pub fn frame(&mut self, t: f64) {
        if !t.is_finite() {
            return;
        }
        self.start.get_or_insert(t);
        if let Some(l) = self.last {
            let d = t - l;
            if d > 0.0 && d < AWAY {
                self.frames += 1;
                self.seconds += d;
                self.slow += u32::from(d > SLOW);
            }
        }
        self.last = Some(t);
    }

    /// A real finger came down at `t`.
    pub fn touch(&mut self, t: f64) {
        let p = &mut self.play;
        p.touches = (p.touches + 1).min(MOST);
        if p.first_touch_ms.is_none() {
            if let Some(s) = self.start.filter(|_| t.is_finite()) {
                p.first_touch_ms = Some(((t - s).max(0.0) * 1000.0).min(3.6e6).round() as u32);
            }
        }
    }

    /// A frame's GPU time, in milliseconds.
    pub fn gpu(&mut self, ms: f64) {
        if !ms.is_finite() || ms < 0.0 {
            return;
        }
        if self.gpu.is_empty() {
            self.gpu = vec![0; GPU_MS + 1];
        }
        self.gpu[(ms.round() as usize).min(GPU_MS)] += 1;
    }

    /// The app went away: the next frame is no gap.
    pub fn pause(&mut self) {
        self.last = None;
    }

    /// The stretch so far, ended; the next begins at the next frame.
    pub fn finish(&mut self) -> Play {
        let mut p = std::mem::take(&mut self.play);
        if self.frames >= 10 && self.seconds > 0.0 {
            p.fps = Some(((self.frames as f64 / self.seconds).round() as u32).min(FPS));
            p.slow = Some((self.slow as u64 * 100 / self.frames as u64) as u32);
        }
        let timed: u32 = self.gpu.iter().sum();
        if timed >= 10 {
            p.gpu_ms = self.gpu_at(timed, 0.5);
            p.gpu_slow_ms = self.gpu_at(timed, 0.95);
        }
        p.hot = self.hot;
        *self = Stretch {
            last: self.last,
            ..Default::default()
        };
        p
    }
}

impl Stretch {
    /// The whole milliseconds that `share` of the timed frames took no longer than.
    fn gpu_at(&self, timed: u32, share: f64) -> Option<u32> {
        let want = (timed as f64 * share).ceil().max(1.0) as u32;
        let mut seen = 0;
        self.gpu
            .iter()
            .position(|n| {
                seen += n;
                seen >= want
            })
            .map(|ms| ms as u32)
    }
}

/// The host's two stretches: in what the toy says is open to a reaction (Terra: a toy, settled), and the rest.
#[derive(Default)]
pub struct Measure {
    pub inside: Stretch,
    pub outside: Stretch,
    was_inside: bool,
    /// The app went away since the last frame: a time inside goes on afresh (what came before was its visit,
    /// or too short to be one).
    paused: bool,
    /// The phone's thermal state now, if the frame says (`In::Heat`): each stretch keeps its hottest.
    heat: Option<u8>,
}

impl Measure {
    /// The stretch going now.
    pub fn now(&mut self) -> &mut Stretch {
        if self.was_inside {
            &mut self.inside
        } else {
            &mut self.outside
        }
    }

    /// A frame at `t`, `inside` or not: a time inside that just began starts afresh (anything from before it,
    /// a demo on the host's own screen, is not its).
    pub fn frame(&mut self, t: f64, inside: bool) {
        if inside && (!self.was_inside || self.paused) {
            self.inside = Stretch::default();
        }
        self.paused = false;
        // (a stretch's frames are timed from its own last: the gap at the change is neither's)
        if !inside && self.was_inside {
            self.outside.last = None;
        }
        self.was_inside = inside;
        let heat = self.heat;
        let now = self.now();
        now.hot = now.hot.max(heat);
        now.frame(t);
    }

    /// The phone's thermal state changed (0 to 3).
    pub fn heat(&mut self, level: u8) {
        let level = level.min(3);
        self.heat = Some(level);
        for s in [&mut self.inside, &mut self.outside] {
            s.hot = s.hot.max(Some(level));
        }
    }

    pub fn pause(&mut self) {
        self.inside.pause();
        self.outside.pause();
        self.paused = true;
    }
}

/// How a time in a toy ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Left {
    /// The way back (the back button, the system's gesture, the Earth mark).
    Back,
    /// A pinch out past the whole Earth.
    Pinch,
    /// The app was put away (or the page hidden) with the toy open.
    Away,
}

/// How a toy's card came up on a host's screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Found {
    /// A touch on its light.
    #[default]
    Light,
    /// A screen reader's button.
    Reader,
    /// A link that names the toy (the web's `#<toy id>`).
    Link,
}

/// What a host notes besides its visits (`Toy::take_notes`), sent the same way, with no id of anyone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Note {
    /// A toy's card was up: how it was found, for how long, whether the reader went in, and the milliseconds
    /// the toy took to make (None: it was put away before it was ready).
    Card {
        toy: String,
        how: Found,
        seconds: u32,
        opened: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        warm_ms: Option<u32>,
    },
    /// One time the app was in front, ended (put away): its seconds, the cards raised, the toys opened,
    /// and whether it was before the reader's first touch ever (a first launch). The host's own screen's
    /// touches and frame rate (and nothing else of `Play`) ride in `play`, the screen's kind in `screen`.
    Session {
        seconds: u32,
        cards: u32,
        opened: u32,
        new: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        screen: Option<String>,
        #[serde(flatten)]
        play: Play,
    },
    /// A toy that could not open: `gpu` (this GPU can't make it) or `gpu-late` (found while it warmed).
    Trouble { toy: String, what: String },
}

// what a game says (`Moment`), kept for the host
impl crate::Ctx {
    /// A round of a game ended: its score on the toy's own scale (None: no score), and how many played.
    pub fn round_over(&mut self, score: Option<i64>, players: u8) {
        self.moment(Moment::Round { score, players });
    }

    /// A step of play by link with a friend.
    pub fn linked(&mut self, l: Link) {
        self.moment(Moment::Link(l));
    }

    pub fn moment(&mut self, m: Moment) {
        self.moments.push(m);
        if self.moments.len() > 64 {
            self.moments.remove(0);
        }
    }

    /// The moments since the last call (a host holding toys passes its toy's on: Terra's rooms).
    pub fn take_moments(&mut self) -> Vec<Moment> {
        std::mem::take(&mut self.moments)
    }
}

// the host's side: everything above, measured without the toy
impl<T: crate::Toy> crate::Host<T> {
    /// What the reader did in the frame's controls, measured: the sheet and the museum opened, "Show me",
    /// a switch flipped.
    pub fn send(&mut self, e: crate::chrome::In) {
        use crate::chrome::In;
        let (rules, origins, demo) = (
            self.info.rules().is_some(),
            self.info.origins().is_some(),
            self.info.demo_playing().is_some(),
        );
        let (show_me, flip) = (matches!(e, In::Demo { .. }), matches!(e, In::Switch { .. }));
        self.apply(e);
        let off = flip.then(|| self.toy.switches().iter().filter(|s| !s.on).count() as u32);
        let opened_demo = show_me && !demo && self.info.demo_playing().is_some();
        let p = &mut self.play.now().play;
        let up = |n: &mut u32, by: bool| *n = (*n + u32::from(by)).min(MOST);
        up(&mut p.sheet, !rules && self.info.rules().is_some());
        up(&mut p.museum, !origins && self.info.origins().is_some());
        up(&mut p.show_me, opened_demo);
        up(&mut p.flips, flip);
        if let Some(off) = off {
            p.off = off;
        }
    }

    /// Each frame (before the demo's ghost moves): the frame's time, and the game's moments.
    pub(crate) fn play_frame(&mut self, t: f64) {
        // (the moments since the last frame are the stretch's that was going then; what the demo's ghost
        // played is no reader's)
        let ghost = self.demo_was.is_some();
        for m in self.ctx.take_moments() {
            if !ghost {
                self.play.now().play.moment(m);
            }
        }
        let inside = self.toy.reaction().is_some();
        self.play.frame(t, inside);
        self.demo_was = self.info.demo_playing();
    }

    /// After the demo's ghost moved: a demo that ended, watched or cut short.
    pub(crate) fn play_demo(&mut self) {
        if let (Some(cut), None) = (self.demo_was, self.info.demo_playing()) {
            self.play.now().play.demo = Some(if cut { DemoEnd::Cut } else { DemoEnd::Watched });
        }
    }

    /// A frame's GPU time (the frame core's timer), in milliseconds.
    pub fn gpu_time(&mut self, ms: f64) {
        self.play.now().gpu(ms);
    }

    /// A visit the toy ended, with how it was played and the screen.
    pub(crate) fn measured(&mut self, mut v: crate::chrome::Visit) -> crate::chrome::Visit {
        v.play = self.play.inside.finish();
        v.screen = Some(screen(self.ctx.points()).into());
        v
    }

    /// A note the toy made, with the host's own screen's play on a session's.
    pub(crate) fn noted(&mut self, mut n: Note) -> Note {
        if let Note::Session {
            play, screen: s, ..
        } = &mut n
        {
            // (the Earth's own: its touches and its frame rate, nothing else of its stretch)
            let earth = self.play.outside.finish();
            *play = Play {
                touches: earth.touches,
                fps: earth.fps,
                slow: earth.slow,
                gpu_ms: earth.gpu_ms,
                gpu_slow_ms: earth.gpu_slow_ms,
                hot: earth.hot,
                ..Default::default()
            };
            *s = Some(screen(self.ctx.points()).into());
        }
        n
    }
}

/// The screen's size, as a kind of device: a phone, or bigger (a tablet, a computer's window).
pub fn screen(points: [f64; 2]) -> &'static str {
    if points[0].min(points[1]) < 600.0 {
        "small"
    } else {
        "large"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stretch_counts_its_frames_its_stutters_and_its_first_touch() {
        let mut s = Stretch::default();
        for i in 0..60 {
            s.frame(10.0 + i as f64 / 60.0);
        }
        // one stutter of a fifth of a second, then the app away for a minute (no frame)
        s.frame(10.0 + 59.0 / 60.0 + 0.2);
        s.frame(80.0);
        s.touch(10.5);
        s.touch(11.0);
        let p = s.finish();
        assert_eq!(p.first_touch_ms, Some(500));
        assert_eq!(p.touches, 2);
        assert_eq!(p.fps, Some(51));
        assert_eq!(p.slow, Some(1));
        // the next stretch starts clean
        assert_eq!(s.finish(), Play::default());
    }

    #[test]
    fn a_stretch_keeps_its_gpu_time_and_its_hottest() {
        let mut m = Measure::default();
        m.heat(1);
        m.frame(1.0, true);
        for i in 0..20 {
            m.now()
                .gpu(if i == 19 { 30.4 } else { 4.0 + (i % 3) as f64 });
        }
        m.heat(2);
        m.heat(0);
        let p = m.inside.finish();
        assert_eq!(
            (p.gpu_ms, p.gpu_slow_ms, p.hot),
            (Some(5), Some(6), Some(2))
        );
        // the next time inside starts at the phone's heat now; nine frames are too few to read
        m.frame(2.0, true);
        for _ in 0..9 {
            m.now().gpu(500.0);
        }
        let p = m.inside.finish();
        assert_eq!((p.gpu_ms, p.hot), (None, Some(0)));
    }

    #[test]
    fn rounds_keep_the_best_score_and_the_most_players() {
        let mut p = Play::default();
        p.moment(Moment::Round {
            score: Some(3),
            players: 2,
        });
        p.moment(Moment::Round {
            score: Some(-1),
            players: 4,
        });
        p.moment(Moment::Link(Link::Joined));
        assert_eq!((p.rounds, p.best, p.players, p.joined), (2, Some(3), 4, 1));
    }

    /// What the kit sends never passes what the visits endpoint keeps, and the two say the same limits (d116fa4:
    /// a score, players or a frame rate past them was a row the worker refused).
    #[test]
    fn what_is_sent_stays_within_what_the_endpoint_keeps() {
        let worker = include_str!("../../../../tools/visits/worker.js");
        let field = |name: &str| {
            let at = worker
                .find(&format!(" {name}: int("))
                .unwrap_or_else(|| panic!("worker.js keeps {name}"));
            let rest = &worker[at + name.len() + 7..];
            rest[..rest.find(')').unwrap()].to_string()
        };
        assert_eq!(field("best"), "1e12, -1e12");
        assert_eq!(BEST, 1e12 as i64);
        assert_eq!(field("players"), PLAYERS.to_string());
        assert_eq!(field("fps"), FPS.to_string());
        for count in ["touches", "rounds", "hosted", "joined", "failed"] {
            assert_eq!(field(count), MOST.to_string(), "{count}");
        }
        let mut p = Play::default();
        for score in [i64::MAX, i64::MIN] {
            p.moment(Moment::Round {
                score: Some(score),
                players: u8::MAX,
            });
        }
        assert_eq!((p.best, p.players), (Some(BEST), PLAYERS));
        let mut low = Play::default();
        low.moment(Moment::Round {
            score: Some(i64::MIN),
            players: 1,
        });
        assert_eq!(low.best, Some(-BEST));
        // a frame rate past any screen's (frames 1 ms apart)
        let mut s = Stretch::default();
        for i in 0..1000 {
            s.frame(i as f64 / 1000.0);
        }
        assert_eq!(s.finish().fps, Some(FPS));
    }

    #[test]
    fn what_is_sent_leaves_out_the_zeros() {
        let p = Play {
            touches: 3,
            demo: Some(DemoEnd::Cut),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_string(&p).unwrap(),
            r#"{"touches":3,"demo":"cut"}"#
        );
    }

    #[test]
    fn a_time_inside_goes_on_afresh_after_the_app_was_away() {
        let mut m = Measure::default();
        m.frame(1.0, true);
        m.now().touch(1.5);
        // (too short a time to be a visit: nothing took it before the app went away)
        m.pause();
        m.frame(90.0, true);
        m.now().touch(91.0);
        let p = m.inside.finish();
        assert_eq!((p.touches, p.first_touch_ms), (1, Some(1000)));
    }

    #[test]
    fn a_time_inside_starts_afresh() {
        let mut m = Measure::default();
        m.frame(1.0, false);
        m.now().touch(1.0);
        m.frame(2.0, true);
        m.now().touch(2.5);
        let p = m.inside.finish();
        assert_eq!((p.touches, p.first_touch_ms), (1, Some(500)));
    }
}

#[cfg(test)]
#[path = "play_tests.rs"]
mod host_tests;
