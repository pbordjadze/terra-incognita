//! toy-kit: what every toy stands on (toys/README.md). A toy is one type implementing [`Toy`]; the kit runs
//! it on the device (`ios_shell!`, the C ABI the generic Swift shell in `toys/ios` calls), headless on
//! Linux (`check::main`, plans played to PNG and WAV on Mesa's software Vulkan), in a browser (`web::run`,
//! WebGPU; the `web` feature, wasm32), and gives it the GPU, the data, the real globe by day or night
//! (`globe`; the `globe` feature, on by default), a painter of soft 2D shapes (`paint`), a full-screen
//! backdrop (`backdrop`), persistent layers (`layer`) and a sound out (`Synth`, `sound::Bells`).
//!
//! The GPU, the geometry and the ground were copied from adrift-core (Nov 2, 2026) so that Adrift's
//! rounds never break a toy, and a toy's never break Adrift: change them here freely, for every toy.
//! `paint`, `backdrop`, `layer`, `sound`, `web` and `check::main_with` came from pbordjadze/busquets'
//! copy of the kit (Nov 3, 2026; same author, MIT). Other repositories take the kit as a git
//! dependency pinned to a `toy-kit-v*` tag (CHANGES.md).

pub mod above;
pub mod assets;
mod audio_file;
pub mod backdrop;
pub mod budget;
#[cfg(not(target_arch = "wasm32"))]
pub mod check;
pub mod chrome;
mod clock;
mod device_log;
pub mod field;
pub mod film;
mod first;
pub mod frame;
#[cfg(feature = "globe")]
pub mod globe;
pub mod gpu;
pub mod heap;
pub mod info;
#[cfg(test)]
mod invariants;
#[doc(hidden)]
pub mod ios;
pub mod later;
pub mod layer;
pub mod model;
pub mod museum;
pub mod paint;
pub mod rounds;
pub mod seats;
pub mod shake;
#[cfg(target_os = "ios")]
pub mod shell;
pub mod sound;
pub mod switches;
pub mod together;
pub mod voice;
pub mod watch;
#[cfg(all(feature = "web", target_arch = "wasm32"))]
pub mod web;

pub use above::{Above, Sheet};
pub use assets::{not_yet, Arriving, Assets, DirAssets, MemoryAssets, NotYet};
pub use audio_file::AudioFile;
pub use chrome::{About, Feel, Haptic, Reaction, Senses};
#[cfg(target_arch = "wasm32")]
pub use clock::{set_wall_clock, set_work_clock};
pub use clock::{wall_clock, work_clock};
pub use frame::Frame;
#[cfg(feature = "globe")]
pub use globe::Globe;
pub use gpu::{Gpu, Offscreen};
pub use model::*;

use std::sync::{Arc, Mutex};

pub use device_log::{log, set_log, set_log_sink, step};

/// A platform's scale in pixels a point, or `fallback`: one of 0 or NaN would make every size in points
/// infinite; a real one is 1 to 4, a browser zoomed far in or out a little past.
pub(crate) fn scale_or(ppp: f64, fallback: f64) -> f64 {
    if ppp.is_finite() && ppp > 0.0 {
        ppp.clamp(0.1, 32.0)
    } else {
        fallback
    }
}

/// What the phone feels, in the device's own frame held upright (portrait): x to the screen's right, y
/// to its top, z out of the glass toward the reader (iOS's Core Motion frame). Each is None where the
/// device or the shell has no such sense (a desktop browser, the headless check unless a plan gives it), so
/// a toy that reads one has a way to work without it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sensors {
    /// Which way is down, in g (a unit vector at rest): flat on a table face up, [0, 0, -1].
    pub gravity: Option<[f64; 3]>,
    /// The magnetic field through the phone, in microtesla, the phone's own magnetism calibrated out
    /// (the Earth's is 25 to 65 µT; a fridge magnet held near is hundreds or thousands).
    pub field: Option<[f64; 3]>,
    /// Where the top of the phone points, in degrees clockwise from magnetic north (the browser's compass,
    /// where it gives no field).
    pub heading: Option<f64>,
}

impl Sensors {
    /// Which way the screen leans, in screen points' directions (x right, y down the screen), from 0 flat to
    /// 1 on edge: where water on the glass would run. None without gravity.
    pub fn downhill(&self) -> Option<[f64; 2]> {
        self.gravity.map(|g| [g[0], -g[1]])
    }

    /// The field across the glass, in µT, as screen directions (x right, y down the screen): what a compass
    /// needle lying on the screen would follow. From the field, or else the heading as the Earth's
    /// horizontal field (about 20 µT) for a phone held flat. None with neither.
    pub fn field_on_screen(&self) -> Option<[f64; 2]> {
        if let Some(b) = self.field {
            return Some([b[0], -b[1]]);
        }
        self.heading.map(|h| {
            // north is `h` degrees anticlockwise from the phone's top, seen from above
            let a = h.to_radians();
            [-20.0 * a.sin(), -20.0 * a.cos()]
        })
    }
}

/// What a toy is given: the device, its data, the screen, the reader's settings, and a way back to
/// the shell (a haptic tap).
pub struct Ctx {
    pub gpu: Gpu,
    pub assets: Box<dyn Assets>,
    /// The target's size in pixels, and pixels a point.
    pub width: u32,
    pub height: u32,
    pub ppp: f64,
    /// The system's dark appearance.
    pub night: bool,
    /// The reader's Reduce Motion.
    pub reduce_motion: bool,
    /// What the phone feels: its tilt and the magnetic field through it (`Sensors`), as the shell last said.
    pub sensors: Sensors,
    /// The frame draws the chrome in its platform's own controls (`chrome::In::Frame`): the kit draws no
    /// mark, and a host draws none of its own (Terra's Earth mark: the frame's back button is it).
    pub native_chrome: bool,
    /// The reader's text size against the platform's default (`chrome::In::Text`), 1 to 1.7: words a toy
    /// places for the frame to set (`Toy::label`) need this much more room.
    pub text_scale: f64,
    /// The line to friends playing on their own phones (`together`; `Toy::together`).
    pub together: together::Line,
    haptics: Vec<Haptic>,
    show_info: bool,
    hide_info: bool,
    first_shown: bool,
}

impl Ctx {
    pub fn new(gpu: Gpu, assets: Box<dyn Assets>, width: u32, height: u32, ppp: f64) -> Ctx {
        Ctx {
            gpu,
            assets,
            width,
            height,
            ppp,
            night: false,
            reduce_motion: false,
            sensors: Sensors::default(),
            native_chrome: false,
            text_scale: 1.0,
            together: together::Line::default(),
            haptics: Vec::new(),
            show_info: false,
            hide_info: false,
            first_shown: false,
        }
    }

    /// Asks the frame for one light haptic tap (`Haptic::Tick`).
    pub fn haptic(&mut self) {
        self.feel(Haptic::Tick);
    }

    /// Asks the frame for a haptic of this kind (an intent: each platform plays it in its own way). At most
    /// a few wait for the frame; the strongest are kept.
    pub fn feel(&mut self, h: Haptic) {
        self.haptics.push(h);
        if self.haptics.len() > 4 {
            self.haptics.sort_unstable_by(|a, b| b.cmp(a));
            self.haptics.truncate(4);
        }
    }

    /// Asks the host to open the info mark's demo now, as a first visit does (Terra, as a toy it holds
    /// opens for the first time; `Host::first_info`).
    pub fn show_info(&mut self) {
        self.show_info = true;
    }

    /// Asks the host to close the demo or sheet now (Terra, as the toy it holds goes back into its card: the
    /// toy's demo must not play on into the Earth).
    pub fn hide_info(&mut self) {
        self.hide_info = true;
    }

    /// Whether the demo's closing was asked for since the last call, forgetting it.
    pub fn take_hide_info(&mut self) -> bool {
        std::mem::take(&mut self.hide_info)
    }

    /// The haptics asked for since the last call, forgetting them (a host passes on those of a toy it
    /// holds: `toys/terra`).
    pub fn take_haptics(&mut self) -> Vec<Haptic> {
        std::mem::take(&mut self.haptics)
    }

    /// Whether a first visit's demo opened since the last call, forgetting it (Terra keeps which toys' demos
    /// have played: one asked for and lapsed, under a finger held down, asks again next time).
    pub fn take_first_shown(&mut self) -> bool {
        std::mem::take(&mut self.first_shown)
    }

    /// Whether the demo was asked for since the last call, forgetting it.
    pub fn take_show_info(&mut self) -> bool {
        std::mem::take(&mut self.show_info)
    }

    /// The screen's size in points.
    pub fn points(&self) -> [f64; 2] {
        [self.width as f64 / self.ppp, self.height as f64 / self.ppp]
    }
}

/// One toy. Everything it shows it draws itself into the target, every pixel (there is no chrome
/// around it); everything it hears is a finger.
pub trait Toy: 'static {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self>
    where
        Self: Sized;
    /// The screen changed size (`ctx.width`, `height`, `ppp` are the new ones).
    fn resize(&mut self, _ctx: &mut Ctx) {}
    /// A finger, in points from the top left.
    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent);
    /// Time moves: `t` the shell's seconds, `dt` since the last frame (capped at 0.1 s). Simulation
    /// lives here (GPU compute too), never in `draw`, so a headless check that draws only some frames
    /// sees the same world.
    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64);
    /// One slice of the work `new` leaves for later: a simulation run ahead so the toy opens already
    /// going, a field solved. True once none is left (the default: nothing to do). Keep a slice to a few
    /// milliseconds on a phone: a browser's WebAssembly has one thread, so work done in one go freezes
    /// the page (a friend's trace, November 22: three seconds on a touch of Murmuration's light). The kit's
    /// shell runs every slice before the first frame (`Host::new`), so a toy on its own and its headless
    /// check see what they always did; Terra runs as many as fit in each frame while the toy's card rises
    /// (`warm_budget`), and shows the toy once they are done.
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        true
    }
    /// Draws the frame into `target` (format `ctx.gpu.format`), every pixel.
    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView);
    /// The toy's sound, once, at start: it runs on the audio thread from then on (talk to it through
    /// an `Arc` of atomics or a `Mutex` the toy keeps a clone of). None: a silent toy.
    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        None
    }
    /// The device was shaken.
    fn shaken(&mut self, _ctx: &mut Ctx) {}
    /// The appearance or Reduce Motion changed (read `ctx.night`, `ctx.reduce_motion`).
    fn settings(&mut self, _ctx: &mut Ctx) {}
    /// What to keep when the app goes to the background (any text; JSON is usual), and to take back.
    fn save(&self) -> Option<String> {
        None
    }
    fn restore(&mut self, _ctx: &mut Ctx, _saved: &str) {}
    /// The places the toy names, in points from the top left, as they are now (a plan may tap
    /// `"whale"`: check.rs). None by default.
    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        Vec::new()
    }
    /// Where a longitude and latitude are on screen now, in points, if the toy has a globe and the
    /// place faces the reader (a plan may tap `{"lonlat": [lon, lat]}`). A toy with a globe returns
    /// `self.globe.point(lonlat)`. None by default.
    fn project(&self, _lonlat: [f64; 2]) -> Option<[f64; 2]> {
        None
    }
    /// The demo (`info`): the app's one gesture as a ghost finger on the live scene, and at most one line,
    /// played on a first visit and by the sheet's "Show me". Asked as it plays, so the strokes may aim at
    /// where things are now (a city, a whale).
    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        None
    }
    /// What the sheet shows first (`info`): the rules the real thing follows, two to four short lines,
    /// the note empty. None (the default): the sheet holds only the switches and buttons, if any.
    fn rules(&self) -> Option<info::Rules> {
        None
    }
    /// The style from the history of animation the toy is drawn in ([`info::Style`]), credited in one line
    /// at the foot of its sheet. None (the default): the toy's own look.
    fn style(&self) -> Option<info::Style> {
        None
    }
    /// What the sheet's "Where this comes from" shows (`info`): where the rules came from (the real
    /// science and history behind them). None (the default) shows no such button.
    fn origins(&self) -> Option<info::Rules> {
        None
    }
    /// The toy's museum card, on the sheet's "Where this comes from" (`info::Exhibit`): a label for its look,
    /// its sound and the real thing, each with a way to see or hear the original. Every toy on Terra's globe
    /// has one (`tools/toys/museum_check.py`). Empty (the default): none.
    fn museum(&self) -> Vec<info::Exhibit> {
        Vec::new()
    }
    /// The rules the toy's crowd follows, as switches (`switches`): a short label each and whether it is
    /// on now, laid out under the rules on the sheet. Empty (the default): none. Asked every frame.
    fn switches(&self) -> Vec<switches::Switch> {
        Vec::new()
    }
    /// The reader turned rule `i` (of `switches()`) on or off. It stays so after the sheet closes, until
    /// the reader turns it back (the mark wears an amber dot meanwhile); a toy need not save them: opened
    /// afresh, every rule is on.
    fn set_switch(&mut self, _ctx: &mut Ctx, _i: usize, _on: bool) {}
    /// Whether the shell hangs the sheet from the top of the screen, not over the mark at the foot (false, the default), so it keeps clear of what matters in the scene. Asked
    /// as a card opens, so it may look at where things are now.
    fn card_at_top(&self, _ctx: &Ctx) -> bool {
        false
    }
    /// Whether the info mark's demo opens by itself a moment after the toy starts (true, the default:
    /// a first visit shows what the toy is). Terra says no for its Earth and asks for each toy it opens
    /// instead (`Ctx::show_info`).
    fn info_at_start(&self) -> bool {
        true
    }
    /// Things on screen a finger can touch that VoiceOver should offer as buttons: a label and where
    /// it is, in points (Terra's lights, each opening its toy). None by default: a toy's scene is
    /// touched, not pressed.
    fn buttons(&self, _ctx: &Ctx) -> Vec<(String, [f64; 2])> {
        Vec::new()
    }
    /// VoiceOver activated `buttons()[i]` (as it was this frame); `t` the shell's seconds.
    fn press(&mut self, _ctx: &mut Ctx, _i: usize, _t: f64) {}
    /// Whether the toy asks the reader for a sound file of their own now (Screw's sleeve was touched):
    /// asked once a frame, so return true once per ask. The shell shows the Files picker, decodes what is
    /// chosen and hands it to `opened`; it keeps the file in the app's own storage and hands it again at
    /// every launch, until another is chosen. Nothing is fetched or bundled: the file is the reader's.
    fn wants_file(&mut self) -> bool {
        false
    }
    /// A sound file the reader chose (`wants_file`), decoded: on the device by AVAudioFile (any format
    /// iOS plays), in a plan by `"open": "<file.wav>"` (check.rs).
    fn opened(&mut self, _ctx: &mut Ctx, _file: AudioFile) {}
    /// Whether the toy's sound is music the reader asked for (Screw's record), so the shell plays it in the
    /// playback category: heard with the silent switch on, other apps' audio paused. False (the default):
    /// the ambient category, which the silent switch silences and other apps' audio plays over.
    fn plays_music(&self) -> bool {
        false
    }
    /// A line shown for a moment in the caption's place when the info has none (Terra: a toy refused).
    fn notice(&self) -> Option<String> {
        None
    }
    /// One quiet line the shell sets at the top in the system's text (VoiceOver reads it): Screw's
    /// song's name, Terra's tagline on the Earth left alone. None (the default): nothing.
    fn title(&self) -> Option<String> {
        None
    }
    /// Words the toy places itself (Terra's postcard: a toy's name, its place and one line), which the
    /// shell sets in the system's text in the box the toy gives, over its frame. None (the default): none.
    /// Asked every frame.
    fn label(&self, _ctx: &Ctx) -> Option<Label> {
        None
    }
    /// What is on screen, in words: its name, its place and one line (Terra: the toy whose card is up or
    /// open). The frame's sheet, a share and the screen reader say it. None (the default): nothing.
    fn about(&self, _ctx: &Ctx) -> Option<About> {
        None
    }
    /// The way back, if there is one now: its words for the screen reader ("Back to the Earth"). The
    /// frame shows its own back button and takes the system's back gesture for it (`go_back`). None (the
    /// default): there is nowhere to go back to, and the system's back leaves the app.
    fn back(&self, _ctx: &Ctx) -> Option<String> {
        None
    }
    /// Whether the way back is a button on screen as well as the system's back gesture. False: the gesture
    /// alone (Terra's card over the Earth, which is not a screen of its own). True by default.
    fn back_shown(&self, _ctx: &Ctx) -> bool {
        true
    }
    /// The reader went back (`back`), at `t` (the frame's seconds).
    fn go_back(&mut self, _ctx: &mut Ctx, _t: f64) {}
    /// The senses the toy reads now (`chrome::Senses`); the frame keeps the others off. The default: a
    /// shake only. A toy that reads `ctx.sensors` asks for its gravity, field or heading here.
    fn senses(&self) -> Senses {
        Senses::default()
    }
    /// Whether what moves now moves slowly enough to be drawn at 60 frames a second where the screen could
    /// give 120 (a ProMotion iPhone, a fast Android or monitor): the frame asks for fewer frames while it is,
    /// for the battery and the phone's warmth (`chrome::Chrome::calm`). Every frame drawn is the same picture
    /// at its own time; only how many. The default: never (a sim, a finger's trail, a fling want every frame).
    fn calm(&self) -> bool {
        false
    }
    /// A toy whose picture is the ground seen from straight above, at a true scale, says where it lies
    /// ([`Above`]), so a globe holding it (Terra) can come down onto it under the fingers and hand over
    /// exactly: the last frame of the Earth and the toy's first are the same place at the same scale
    /// (painting-company row 258). None (the default): not a view from above.
    fn seen_from_above(&self, _ctx: &Ctx) -> Option<Above> {
        None
    }
    /// The reader's reaction to what is open, while it takes one (`chrome::Reaction`): the frame shows its
    /// small control only then. None (the default): no reactions.
    fn reaction(&self) -> Option<Reaction> {
        None
    }
    /// The reader changed it in the frame's control.
    fn react(&mut self, _r: Reaction) {}
    /// The times in a toy that ended since the last call (`chrome::Visit`), forgetting them.
    fn take_visits(&mut self) -> Vec<chrome::Visit> {
        Vec::new()
    }
    /// The app went away (its clock is forgotten: `Host::pause`).
    fn paused(&mut self) {}
    /// Whether friends can play this with you now, each on their own phone (`together`): the frame offers
    /// "Play together" only then. None (the default): alone.
    fn together(&self) -> Option<together::Together> {
        None
    }
    /// What a stranger in this toy's world (`together::Together::world`) might send now: the check's strangers
    /// (a plan's `"world"`, chaos) ask it about once a second each, so a crowd looks and sounds real. `seat` is
    /// the stranger's, `keeper` whether it keeps the world (then the toy's own world is plausible), `roll` a
    /// fresh random number. Never called on a phone. None (the default): the strangers only echo what they hear.
    fn stranger(&self, _seat: u8, _keeper: bool, _roll: u64) -> Option<String> {
        None
    }
}

/// Words a toy places (`Toy::label`): a box in points (left, top, width, height), how shown it is (0..1),
/// and its lines: the first a heading, the second quieter, the rest plain; dark ink (on a light ground)
/// or light.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Label {
    pub at: [f64; 4],
    pub alpha: f64,
    pub dark: bool,
    pub lines: Vec<String>,
}

impl Label {
    /// As the shell takes it: the box, the alpha and the ink (1 dark) on a first line, tab-separated, then
    /// a line each.
    pub fn text(&self) -> String {
        let mut t = format!(
            "{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.3}\t{}\n",
            self.at[0],
            self.at[1],
            self.at[2],
            self.at[3],
            self.alpha.clamp(0.0, 1.0),
            self.dark as u8
        );
        for l in &self.lines {
            t.push_str(&l.replace(['\n', '\0'], " "));
            t.push('\n');
        }
        t
    }
}

/// A toy's sound: fills interleaved samples (`channels` of them a frame, at `rate` Hz), -1..1: never a NaN,
/// and nothing past 1 (`Host::audio` holds what reaches the speaker to that; the monkey fails a toy whose
/// synth breaks it: check_chaos.rs).
pub trait Synth: Send {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64);
    /// The rate the device plays at, told off the audio thread before `render` whenever it is known (Terra
    /// tells each toy's synth before handing it over, once its first block or a frame has said the rate). A
    /// sound built for one rate rebuilds for another here, so it never allocates on the audio thread. When a
    /// route change moves the rate mid-stream, Terra takes the synth back and tells it here again before it
    /// plays at the new rate (terra `mixer.rs`); `render` must still take any rate it is given (a toy alone).
    fn prepare(&mut self, _rate: f64) {}
}

pub type SharedSynth = Arc<Mutex<Box<dyn Synth>>>;

/// A toy and its context, as every shell drives it.
pub struct Host<T: Toy> {
    pub ctx: Ctx,
    pub toy: T,
    pub synth: Option<SharedSynth>,
    last_t: Option<f64>,
    /// The info mark and its demo.
    pub info: info::Info,
    marks: info::Marks,
    /// The info demo's opening on a first visit (`info::First`).
    pub first_info: info::First,
    /// Whether the sheet hangs from the top (`Toy::card_at_top`, asked as it opened).
    sheet_top: bool,
    /// A screen reader runs (`chrome::In::Reader`): the chrome carries the toy's buttons.
    reader: bool,
    /// The museum's wing the origins page shows (`chrome::In::Wing`).
    wing: museum::Kind,
    /// Shakes told from the device's motion, and the rest after one (`shake`).
    shake: shake::Shake,
    /// Each real finger down: where it was last (None: its down had no place, so the rest of it is nobody's).
    fingers: std::collections::HashMap<u64, Option<[f64; 2]>>,
    /// The last finger's time (the platform's clock), for the cancels at a pause before any frame.
    touched_t: Option<f64>,
}

impl<T: Toy> Host<T> {
    pub fn new(mut ctx: Ctx) -> anyhow::Result<Host<T>> {
        step("the toy starting");
        let mut toy = T::new(&mut ctx)?;
        while !toy.warm(&mut ctx) {}
        Ok(Host::with_toy(ctx, toy))
    }

    /// A host for a toy already made and warmed (the monkey times both: check_chaos.rs).
    pub fn with_toy(ctx: Ctx, mut toy: T) -> Host<T> {
        let synth = toy.synth().map(|s| Arc::new(Mutex::new(s)));
        let mut host = Host {
            ctx,
            toy,
            synth,
            last_t: None,
            info: Default::default(),
            first_info: Default::default(),
            marks: Default::default(),
            sheet_top: false,
            reader: false,
            wing: museum::Kind::Look,
            shake: Default::default(),
            fingers: Default::default(),
            touched_t: None,
        };
        host.marks_step();
        host
    }

    pub fn resize(&mut self, width: u32, height: u32, ppp: f64) {
        let ppp = scale_or(ppp, self.ctx.ppp);
        (self.ctx.width, self.ctx.height, self.ctx.ppp) = (width.max(1), height.max(1), ppp);
        self.toy.resize(&mut self.ctx);
    }

    /// A real finger: the info mark's (and the tap that closes its demo), or the toy's.
    pub fn pointer(&mut self, e: PointerEvent) {
        let Some(e) = self.whole(e) else { return };
        // a finger going down on one of the toy's own buttons (Terra's Earth mark, its lights) while a card
        // shows closes the card and is the button's too: one tap, not two (painting-company row 246: five
        // of six newcomers tapped Terra's Earth mark with the rules up, and it only closed them). A toy
        // without buttons keeps the rule that a closing tap is nobody's.
        self.first_info.finger(&e);
        if e.phase == Phase::Down && self.info.is_open() {
            let pts = self.toy.buttons(&self.ctx);
            let reach = info::Info::mark_scale(self.ctx.points());
            if pts
                .iter()
                .any(|(_, p)| (e.x - p[0]).hypot(e.y - p[1]) <= info::Info::REACH * reach)
            {
                self.info.close();
                self.toy.pointer(&mut self.ctx, e);
                return;
            }
        }
        match self.info.route(&e, self.ctx.points(), self.marks) {
            info::Route::Toy => self.toy.pointer(&mut self.ctx, e),
            info::Route::Taken => {}
            info::Route::Open => self.open_mark(e.t),
        }
    }

    /// A finger with a place that is a number, or none: a NaN or infinite point from a platform would stay in
    /// every camera and simulation it reached. A down or move without one is dropped (a down's whole finger
    /// with it); a lift without one lifts where the finger last was, so no finger is left down.
    fn whole(&mut self, mut e: PointerEvent) -> Option<PointerEvent> {
        let real = e.x.is_finite() && e.y.is_finite();
        if !e.t.is_finite() {
            e.t = self.last_t.unwrap_or(0.0);
        }
        self.touched_t = Some(e.t);
        match e.phase {
            Phase::Down => {
                self.fingers.insert(e.id, real.then_some([e.x, e.y]));
                real.then_some(e)
            }
            Phase::Move => match self.fingers.get_mut(&e.id) {
                Some(None) => None,
                _ if !real => None,
                Some(Some(at)) => {
                    *at = [e.x, e.y];
                    Some(e)
                }
                None => Some(e),
            },
            Phase::Up | Phase::Cancel => {
                let at = self.fingers.remove(&e.id);
                if !real {
                    // (a lift with no place, of a finger never seen down, is no one's)
                    [e.x, e.y] = at.flatten()?;
                }
                (at != Some(None)).then_some(e)
            }
        }
    }

    /// VoiceOver pressed button `i` (of `Toy::buttons` now; one that has gone since the frame read them is
    /// nobody's).
    pub fn press(&mut self, i: usize, t: f64) {
        if i < self.toy.buttons(&self.ctx).len() {
            self.toy.press(&mut self.ctx, i, t);
        }
    }

    /// Whether the toy asks for a sound file now (`Toy::wants_file`).
    pub fn wants_file(&mut self) -> bool {
        self.toy.wants_file()
    }

    /// Hands the toy the sound file the reader chose (a sample that isn't a number, which a damaged file's
    /// floats can be, is silence: the toy plays it straight to the speaker).
    pub fn opened(&mut self, mut file: AudioFile) {
        if !(file.rate.is_finite() && file.rate > 0.0) {
            log(&format!(
                "{}: a sample rate of {}: not a sound",
                file.name, file.rate
            ));
            return;
        }
        for s in file.left.iter_mut().chain(file.right.iter_mut()) {
            if !s.is_finite() {
                *s = 0.0;
            }
        }
        self.toy.opened(&mut self.ctx, file);
    }

    /// The toy's named places, and the mark's as `"info"` (and `"rules"`, `"switches"`: one place now).
    pub fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut a = self.toy.anchors();
        if let Some(s) = self.info_spot() {
            for name in ["info", "rules", "switches"] {
                a.push((name.into(), s));
            }
        }
        a
    }

    /// Time to `t`; the first call only sets the clock.
    pub fn update(&mut self, t: f64) {
        // (a clock that says NaN or infinity is no time at all: the frame keeps the last one, so dt never is)
        let t = if t.is_finite() {
            t
        } else {
            self.last_t.unwrap_or(0.0)
        };
        let dt = match self.last_t {
            Some(l) => (t - l).clamp(0.0, 0.1),
            None => 0.0,
        };
        self.last_t = Some(t);
        self.ctx.together.tick(t, self.toy.together().as_ref());
        // what the mark holds may come and go with what a host holds (Terra: a held toy's, while it is open)
        self.marks_step();
        // the demo's ghost finger: real touches, before the toy's step
        for g in self.info.advance(t, self.ctx.reduce_motion) {
            self.toy.pointer(&mut self.ctx, g);
        }
        self.toy.update(&mut self.ctx, t, dt);
        self.first_info_step(t);
    }

    pub fn draw(&mut self, target: &wgpu::TextureView) {
        self.toy.draw(&mut self.ctx, target);
        self.info.draw(
            &self.ctx.gpu,
            target,
            [self.ctx.width, self.ctx.height],
            self.ctx.ppp,
            self.marks,
            self.ctx.reduce_motion,
        );
    }

    /// The system said the device was shaken at `t` (seconds): the toy's, unless a shake just landed.
    pub fn shaken(&mut self, t: f64) {
        if self.shake.cooled(t) {
            self.toy.shaken(&mut self.ctx);
        }
    }

    /// The device's own acceleration `a` (g, gravity out) at `t` (seconds); a shake is the toy's.
    pub fn motion(&mut self, a: [f64; 3], t: f64) {
        if self.shake.sample(a, t) {
            self.toy.shaken(&mut self.ctx);
        }
    }

    /// What the phone feels now (the shells call it at 60 Hz while a sense is on): the open toy reads
    /// `ctx.sensors`.
    pub fn sense(&mut self, s: Sensors) {
        self.ctx.sensors = s;
    }

    /// Forgets the clock (after the app was away: the next frame's dt is 0, not the time away), and cancels
    /// every finger still down: a lift the platform lost as the app went away would otherwise leave the toy
    /// holding that finger for good (Throats: every touch after it a pinch). The platform's own late lift
    /// or cancel of such a finger, if it comes, is then nobody's.
    pub fn pause(&mut self) {
        self.cancel_fingers();
        self.last_t = None;
        self.toy.paused();
    }

    fn cancel_fingers(&mut self) {
        let mut held: Vec<(u64, [f64; 2])> = self
            .fingers
            .iter()
            .filter_map(|(id, at)| at.map(|a| (*id, a)))
            .collect();
        held.sort_by_key(|(id, _)| *id);
        let t = self.last_t.or(self.touched_t).unwrap_or(0.0);
        for (id, [x, y]) in held {
            self.pointer(PointerEvent {
                id,
                phase: Phase::Cancel,
                x,
                y,
                t,
            });
            // the rest of it, should the platform still send it, is nobody's
            self.fingers.insert(id, None);
        }
    }

    pub fn set_night(&mut self, on: bool) {
        self.ctx.night = on;
        self.toy.settings(&mut self.ctx);
    }

    pub fn set_reduce_motion(&mut self, on: bool) {
        self.ctx.reduce_motion = on;
        self.toy.settings(&mut self.ctx);
    }

    /// Tells the synth the device's rate before the stream starts (`Synth::prepare`), on the caller's thread.
    pub fn prepare_audio(synth: Option<&SharedSynth>, rate: f64) {
        if !(rate.is_finite() && rate >= 1000.0) {
            return;
        }
        if let Some(s) = synth {
            s.lock().unwrap_or_else(|e| e.into_inner()).prepare(rate);
        }
    }

    /// Sound for the next `out.len() / channels` frames (silence without a synth or while locked). What
    /// reaches the speaker is held to -1..1, and a sample that is not a number is silence: a NaN handed to
    /// Core Audio or AAudio can silence the stream, or click, until the app is restarted (`Synth`).
    pub fn audio(synth: Option<&SharedSynth>, out: &mut [f32], channels: usize, rate: f64) {
        out.fill(0.0);
        if channels == 0 || !(rate.is_finite() && rate >= 1000.0) {
            return;
        }
        if let Some(s) = synth {
            if let Ok(mut s) = s.try_lock() {
                s.render(out, channels, rate);
            }
        }
        for x in out.iter_mut() {
            // (NaN.clamp is NaN: caught first)
            *x = if x.is_nan() { 0.0 } else { x.clamp(-1.0, 1.0) };
        }
    }
}

/// A small executor for wgpu's futures (they are ready at once, or nearly).
pub fn block_on<F: std::future::Future>(f: F) -> F::Output {
    use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
    fn noop(_: *const ()) {}
    fn clone(p: *const ()) -> RawWaker {
        RawWaker::new(p, &VTABLE)
    }
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    let mut cx = Context::from_waker(&waker);
    let mut f = std::pin::pin!(f);
    loop {
        if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
        std::thread::yield_now();
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// The frame's chrome at a shot (`chrome::Chrome`: the demo's line, the sheet, the postcard, the title), which a
/// frame sets in its platform's own controls and the toy's pixels lack: tools/kit/shell_text.py draws it on the
/// shot as the iPhone's frame lays it out.
pub(crate) fn shell_json<T: Toy>(
    host: &Host<T>,
    path: &std::path::Path,
    size: [u32; 2],
    ppp: f64,
) -> anyhow::Result<()> {
    let c = host.chrome();
    // (with native chrome the frame's buttons show too: always written)
    let native = host.ctx.native_chrome;
    if !native
        && c.caption.is_none()
        && c.sheet.is_none()
        && c.title.is_none()
        && c.label.is_none()
        && c.world.is_none()
    {
        return Ok(());
    }
    let j = serde_json::json!({ "size": size, "ppp": ppp, "native": native, "chrome": c });
    std::fs::write(path, j.to_string())?;
    Ok(())
}
