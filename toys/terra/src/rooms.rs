//! The toys Terra holds, each behind one face (`Room`): a toy and its own `Ctx` on Terra's device and
//! data, driven by Terra as a shell drives a toy. Its info and rules become Terra's while it is open;
//! its haptic taps pass through; its sound goes to Terra's mixer.

use std::sync::Arc;
use toy_kit::info::{Demo, Rules};
use toy_kit::switches::Switch;
use toy_kit::{Assets, Camera, Ctx, PointerEvent, Synth, Toy};

/// Terra's data, shared by every toy it opens (the toys' manifests merged: `manifest.json`).
pub struct Shared(pub Arc<dyn Assets>);

impl Assets for Shared {
    fn read(&self, name: &str) -> anyhow::Result<Vec<u8>> {
        self.0.read(name)
    }
}

/// A toy as Terra drives it.
pub trait Room {
    /// One slice of what the toy left to do before it shows (`Toy::warm`); true once it is ready. Until
    /// then it hears no finger and its time does not run.
    fn warm(&mut self) -> bool;
    fn ready(&self) -> bool;
    fn pointer(&mut self, e: PointerEvent);
    fn update(&mut self, t: f64);
    fn draw(&mut self, target: &wgpu::TextureView);
    fn resize(&mut self, width: u32, height: u32, ppp: f64);
    fn settings(&mut self, night: bool, reduce_motion: bool);
    fn demo(&self) -> Option<Demo>;
    fn rules(&self) -> Option<Rules>;
    fn origins(&self) -> Option<Rules>;
    fn museum(&self) -> Vec<toy_kit::info::Exhibit>;
    fn style(&self) -> Option<toy_kit::info::Style>;
    /// The toy's quiet line at the top (`Toy::title`).
    fn title(&self) -> Option<String>;
    fn card_at_top(&self) -> bool;
    fn switches(&self) -> Vec<Switch>;
    fn set_switch(&mut self, i: usize, on: bool);
    fn synth(&mut self) -> Option<Box<dyn Synth>>;
    fn take_haptics(&mut self) -> Vec<toy_kit::Haptic>;
    /// What a game said (a round over, a friend's link: `toy_kit::play::Moment`), for Terra's host to measure.
    fn take_moments(&mut self) -> Vec<toy_kit::play::Moment>;
    /// The senses the toy reads (`Toy::senses`): Terra asks the frame for them while it is open.
    fn senses(&self) -> toy_kit::Senses;
    /// The device was shaken (Frost sweeps its window clear).
    fn shaken(&mut self);
    /// What the phone feels now (its tilt, the magnetic field: `Ctx::sensors`).
    fn sense(&mut self, s: toy_kit::Sensors);
    /// The toy's globe camera now, if it has a globe (read from what it saves: every globe toy keeps
    /// its camera, as `camera` or last in a list).
    fn camera(&self) -> Option<Camera>;
    /// Puts the toy's globe camera at `cam` (a globe toy takes back what it saved with the camera in it
    /// changed: every one keeps its camera, as `camera` or last in a list). False: no globe camera.
    fn set_camera(&mut self, cam: Camera) -> bool;
    fn project(&self, lonlat: [f64; 2]) -> Option<[f64; 2]>;
    fn anchors(&self) -> Vec<(String, [f64; 2])>;
    /// Where the toy lies, when its picture is the ground seen from above (`Toy::seen_from_above`).
    fn seen_from_above(&self) -> Option<toy_kit::Above>;
    /// Whether friends can play the toy together now (`Toy::together`), and the line the toy sees: Terra
    /// lends it its own (`Line::lend`).
    fn together(&self) -> Option<toy_kit::together::Together>;
    fn line(&mut self) -> &mut toy_kit::together::Line;
    /// A gift the toy asks to share (`Toy::take_share`).
    fn take_share(&mut self) -> Option<toy_kit::gift::Share>;
    /// A friend's gift for the toy (`Toy::received`), once it is ready.
    fn received(&mut self, gift: toy_kit::gift::Gift) -> bool;
}

pub struct Inside<T: Toy> {
    ctx: Ctx,
    toy: T,
    last_t: Option<f64>,
    ready: bool,
}

/// A new context on the same device and data, the screen's size and settings.
pub fn context(from: &Ctx, assets: &Arc<dyn Assets>) -> Ctx {
    let g = &from.gpu;
    let gpu = g.clone();
    let mut ctx = Ctx::new(
        gpu,
        Box::new(Shared(assets.clone())),
        from.width,
        from.height,
        from.ppp,
    );
    ctx.night = from.night;
    ctx.reduce_motion = from.reduce_motion;
    ctx.sensors = from.sensors;
    ctx.text_scale = from.text_scale;
    ctx
}

pub fn open<T: Toy + 'static>(
    from: &Ctx,
    assets: &Arc<dyn Assets>,
) -> anyhow::Result<Box<dyn Room>> {
    let mut ctx = context(from, assets);
    let toy = T::new(&mut ctx)?;
    Ok(Box::new(Inside {
        ctx,
        toy,
        last_t: None,
        ready: false,
    }))
}

/// What a toy saves with its camera changed to `cam` (None: no camera in it).
pub fn with_camera(saved: &str, cam: Camera) -> Option<String> {
    let mut v: serde_json::Value = serde_json::from_str(saved).ok()?;
    let c = serde_json::to_value(cam).ok()?;
    match &mut v {
        serde_json::Value::Object(m) if m.contains_key("camera") => {
            m.insert("camera".into(), c);
        }
        serde_json::Value::Array(a)
            if a.last()
                .is_some_and(|l| serde_json::from_value::<Camera>(l.clone()).is_ok()) =>
        {
            *a.last_mut()? = c;
        }
        _ => return None,
    }
    serde_json::to_string(&v).ok()
}

/// A camera from what a toy saves: `{"camera": ..}`, or a list whose last item is one.
pub fn saved_camera(saved: &str) -> Option<Camera> {
    let v: serde_json::Value = serde_json::from_str(saved).ok()?;
    let c = match &v {
        serde_json::Value::Object(m) => m.get("camera")?.clone(),
        serde_json::Value::Array(a) => a.last()?.clone(),
        _ => return None,
    };
    serde_json::from_value(c).ok()
}

impl<T: Toy> Room for Inside<T> {
    fn seen_from_above(&self) -> Option<toy_kit::Above> {
        self.toy.seen_from_above(&self.ctx)
    }
    fn together(&self) -> Option<toy_kit::together::Together> {
        self.toy.together()
    }
    fn line(&mut self) -> &mut toy_kit::together::Line {
        &mut self.ctx.together
    }
    fn warm(&mut self) -> bool {
        if !self.ready {
            self.ready = self.toy.warm(&mut self.ctx);
        }
        self.ready
    }
    fn ready(&self) -> bool {
        self.ready
    }
    fn pointer(&mut self, e: PointerEvent) {
        if self.ready {
            self.toy.pointer(&mut self.ctx, e);
        }
    }
    fn update(&mut self, t: f64) {
        if !self.ready {
            return;
        }
        let dt = match self.last_t {
            Some(l) => (t - l).clamp(0.0, 0.1),
            None => 0.0,
        };
        self.last_t = Some(t);
        self.toy.update(&mut self.ctx, t, dt);
    }
    fn draw(&mut self, target: &wgpu::TextureView) {
        if self.ready {
            self.toy.draw(&mut self.ctx, target);
        }
    }
    fn resize(&mut self, width: u32, height: u32, ppp: f64) {
        (self.ctx.width, self.ctx.height, self.ctx.ppp) = (width.max(1), height.max(1), ppp);
        self.toy.resize(&mut self.ctx);
    }
    fn settings(&mut self, night: bool, reduce_motion: bool) {
        self.ctx.night = night;
        self.ctx.reduce_motion = reduce_motion;
        self.toy.settings(&mut self.ctx);
    }
    fn demo(&self) -> Option<Demo> {
        self.toy.demo(&self.ctx)
    }
    fn rules(&self) -> Option<Rules> {
        self.toy.rules()
    }
    fn origins(&self) -> Option<Rules> {
        self.toy.origins()
    }
    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        self.toy.museum()
    }
    fn style(&self) -> Option<toy_kit::info::Style> {
        self.toy.style()
    }
    fn title(&self) -> Option<String> {
        self.toy.title()
    }
    fn card_at_top(&self) -> bool {
        self.toy.card_at_top(&self.ctx)
    }
    fn switches(&self) -> Vec<Switch> {
        self.toy.switches()
    }
    fn set_switch(&mut self, i: usize, on: bool) {
        self.toy.set_switch(&mut self.ctx, i, on);
    }
    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        self.toy.synth()
    }
    fn take_haptics(&mut self) -> Vec<toy_kit::Haptic> {
        self.ctx.take_haptics()
    }
    fn take_share(&mut self) -> Option<toy_kit::gift::Share> {
        self.toy.take_share()
    }
    fn received(&mut self, gift: toy_kit::gift::Gift) -> bool {
        self.ready && self.toy.received(&mut self.ctx, gift)
    }
    fn take_moments(&mut self) -> Vec<toy_kit::play::Moment> {
        self.ctx.take_moments()
    }
    fn senses(&self) -> toy_kit::Senses {
        self.toy.senses()
    }
    fn shaken(&mut self) {
        self.toy.shaken(&mut self.ctx);
    }
    fn sense(&mut self, s: toy_kit::Sensors) {
        self.ctx.sensors = s;
    }
    fn camera(&self) -> Option<Camera> {
        self.toy.save().as_deref().and_then(saved_camera)
    }
    fn set_camera(&mut self, cam: Camera) -> bool {
        let Some(s) = self.toy.save().and_then(|s| with_camera(&s, cam)) else {
            return false;
        };
        self.toy.restore(&mut self.ctx, &s);
        true
    }
    fn project(&self, lonlat: [f64; 2]) -> Option<[f64; 2]> {
        self.toy.project(lonlat)
    }
    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        self.toy.anchors()
    }
}

/// Seconds of a frame the held toy's warming may take (`Toy::warm`): the Earth keeps turning, its card rising,
/// at the screen's rate, 120 a second included (10 ms here made the card's rise stutter while a toy that runs
/// ahead, Sardines or Victoria, got ready; the toy is ready a few frames later instead).
const WARM_BUDGET: f64 = 0.004;
/// The same once the card is at rest (only the Earth's slow turn and the toy in the card move), so a heavy toy
/// (Murmuration, about half a second of making on an iPhone) is ready before the reader's touch on the card
/// rather than after it; and once the reader has touched it to go in, when they are waiting on nothing else.
const WARM_BUDGET_AT_REST: f64 = 0.008;
const WARM_BUDGET_WAITING: f64 = 0.014;
/// Seconds a toy that came ready after its card rose takes to fade into the card's picture.
const FADE: f64 = 0.35;

/// The held toy's warming, as Terra shows it.
#[derive(Default)]
pub struct Warming {
    /// When it came ready, if not at once.
    late: Option<f64>,
    /// The card was touched to go in before the toy was ready.
    pub go_in: bool,
    /// Where the toy's work left to a `Later` (a pipeline compiled off the frame) says this GPU couldn't
    /// make it, as `Gpu::checked` says for the toy's own making.
    pub late_error: toy_kit::gpu::Late,
}

impl Warming {
    /// How dark the card's picture is held over the toy now (1 not ready, 0 shown).
    pub fn dark(&self, ready: bool, t: f64) -> f32 {
        match (ready, self.late) {
            (false, _) => 1.0,
            (true, Some(t0)) => 1.0 - crate::card::ease((t - t0) / FADE) as f32,
            (true, None) => 0.0,
        }
    }
}

impl crate::Terra {
    /// The held toy's warming, as much as fits in this frame (`WARM_BUDGET`; all of it in the headless
    /// check, which has no `work_clock`); `first` in the frame its card was raised, when ready at once means
    /// shown at once. Once ready, a touch that asked to go in meanwhile takes the reader in.
    pub(crate) fn warm_room(&mut self, t: f64, first: bool) {
        if self.room.as_ref().is_none_or(|r| r.ready()) {
            return;
        }
        // (more only once the card is still: while it rises the Earth's frames stay quick)
        let budget = match (self.card_at_rest(t), self.warming.go_in) {
            (true, true) => WARM_BUDGET_WAITING,
            (true, false) => WARM_BUDGET_AT_REST,
            (false, _) => WARM_BUDGET,
        };
        let Some(r) = self.room.as_mut() else { return };
        let start = toy_kit::work_clock();
        let (mut ready, mut last) = (false, start);
        while !ready {
            ready = r.warm();
            // another slice only if one as long as the last still fits
            if let (Some(a), Some(l), Some(b)) = (start, last, toy_kit::work_clock()) {
                if b - a + (b - l) >= budget {
                    break;
                }
                last = Some(b);
            }
        }
        if let Some(e) = self.warming.late_error.take() {
            self.refuse_late(&e, t);
            return;
        }
        if !ready {
            return;
        }
        self.tally.notes.ready(toy_kit::wall_clock());
        if !first {
            self.warming.late = Some(t);
        }
        if std::mem::take(&mut self.warming.go_in) {
            self.open_card(t);
        }
    }

    /// The held toy's setup, finished off the frame, raised what this GPU can't make: it is let go and its
    /// card goes with it (as one gone down does, `atlas_step`), said as a toy refused at its touch is
    /// (`atlas::refusal`), rather than opened black.
    fn refuse_late(&mut self, e: &str, t: f64) {
        let door = &self.life.doors[self.door];
        toy_kit::log(&format!(
            "terra: {} did not open: this GPU can't make it: {e}",
            door.id
        ));
        self.refused = Some((door.name, t));
        self.tally.notes.trouble(door.id, "gpu-late");
        self.warming.go_in = false;
        self.card = None;
        self.room = None;
        self.room_sound.level(0.0);
        self.room_sound.play(None);
        self.veil.target = None;
    }

    /// The toy has opened and settled: until its demo has played once, it asks for it (`Ctx::show_info`); the
    /// toy is kept as seen only once the demo opened (`Ctx::take_first_shown`, in `update`).
    pub(crate) fn settle_inside(&mut self, ctx: &mut Ctx) {
        self.state = crate::State::Inside;
        let id = self.life.doors[self.door].id;
        self.tally
            .open(id, crate::tally::today(), toy_kit::wall_clock());
        if !self.seen.contains(&self.door) {
            ctx.show_info();
        }
    }
}

// the held toy's cards and switches, as Terra's own while it is open and settled (none on the Earth)
impl crate::Terra {
    /// A toy is held: opening, open or closing.
    pub(crate) fn inside(&self) -> bool {
        use crate::State;
        matches!(
            self.state,
            State::Opening { .. } | State::Inside | State::Closing { .. }
        )
    }

    pub(crate) fn held_origins(&self) -> Option<Rules> {
        self.settled().and_then(|r| r.origins())
    }

    pub(crate) fn held_museum(&self) -> Vec<toy_kit::info::Exhibit> {
        self.settled().map(|r| r.museum()).unwrap_or_default()
    }

    pub(crate) fn held_switches(&self) -> Vec<Switch> {
        self.settled().map(|r| r.switches()).unwrap_or_default()
    }

    pub(crate) fn set_held_switch(&mut self, i: usize, on: bool) {
        if matches!(self.state, crate::State::Inside) {
            if let Some(r) = self.room.as_mut() {
                r.set_switch(i, on);
            }
        }
    }

    fn settled(&self) -> Option<&dyn Room> {
        if matches!(self.state, crate::State::Inside) {
            return self.room.as_deref();
        }
        None
    }
}

impl crate::Terra {
    /// Opens the toy `id` (a light's id, as in doors.rs) a second after the first frame, as a touch on
    /// its light would, and stays in it: what a web link's `#<toy id>` asks for. False if no light has it.
    pub fn open_toy(&mut self, id: &str) -> bool {
        self.auto = life_index(id).map(|i| (i, f64::NAN, 10));
        self.auto.is_some()
    }
}

/// The light whose toy has this id.
pub(crate) fn life_index(id: &str) -> Option<usize> {
    crate::doors::doors().iter().position(|d| d.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_camera_is_found_in_what_the_toys_save() {
        let c = Camera::new(12.0, 42.0, 1.55);
        let obj = serde_json::to_string(&serde_json::json!({"day": 3.0, "camera": c})).unwrap();
        assert_eq!(saved_camera(&obj), Some(c));
        // a (state, camera) pair, as a toy may save
        let pair = serde_json::to_string(&(Vec::<u8>::new(), c)).unwrap();
        assert_eq!(saved_camera(&pair), Some(c));
        assert_eq!(saved_camera("{\"seed\": 4}"), None);
        assert_eq!(saved_camera("nonsense"), None);
        let d = Camera::new(-83.0, 35.6, 2.4);
        assert_eq!(saved_camera(&with_camera(&obj, d).unwrap()), Some(d));
        assert_eq!(saved_camera(&with_camera(&pair, d).unwrap()), Some(d));
        assert_eq!(with_camera("{\"seed\": 4}", d), None);
    }
}
