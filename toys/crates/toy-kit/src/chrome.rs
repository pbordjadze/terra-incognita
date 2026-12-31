//! The chrome as data (painting-company, Nov 22 2026: Terra "super native on every phone", iPhone, Pixel and
//! Samsung first). The kit says *what* surrounds the toy (its name and place, the mark, the sheet's rules,
//! switches, style and buttons, the demo's line, the postcard's words, the buttons VoiceOver offers, whether
//! there is a way back, which senses it wants); each platform's frame (`toys/ios`, `toys/android`,
//! `toys/terra-web`) decides *how* it looks there, in that platform's own controls. Nothing here names a
//! platform: a frame that can do more (a pen's hover, a folding hinge, a wallpaper) asks for it as a sense or
//! an event, never by asking which phone it is.
//!
//! A frame reads [`Chrome`] as JSON once a frame (`Frame::chrome_json`: only when it changed), drains the
//! [`Out`] events (haptics in intents, a file asked for), and sends [`In`] for what the reader did in the
//! frame's own controls (the sheet's switches and buttons, a back gesture). The pixels and the fingers on
//! them stay on their direct path (`toy_frame`, `toy_pointer`).

use crate::info::{Kind, Rules, Style};
use crate::switches::Switch;
use crate::{Host, Label, Toy};
use serde::{Deserialize, Serialize};

/// Everything around the toy, as the frame shows it now.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Chrome {
    /// What is on screen (Terra: the toy whose card is up or open; None on its bare Earth), for the sheet's
    /// heading, a share's words and the screen reader.
    pub about: Option<About>,
    /// The toy's one mark: what it opens, and whether a rule is switched off (its amber dot).
    pub mark: Mark,
    /// The sheet, while it shows.
    pub sheet: Option<Sheet>,
    /// The demo's one line while it plays (`Toy::demo`).
    pub caption: Option<String>,
    /// Words the toy places itself, in its box (Terra's postcard: `Toy::label`).
    pub label: Option<Label>,
    /// One quiet line at the top (`Toy::title`: Screw's song).
    pub title: Option<String>,
    /// What a screen reader should offer as buttons (`Toy::buttons`), by index for `In::Press`; only while one
    /// runs (`In::Reader`).
    pub buttons: Vec<Button>,
    /// The way back, if there is one now (Terra in a toy: "Back to the Earth"), its words for the screen
    /// reader: the frame's back button, the system's back gesture (`In::Back`).
    pub back: Option<String>,
    /// Whether the frame shows a back button for it (`Toy::back_shown`); else the system's gesture alone.
    pub back_shown: bool,
    /// The toy's sound is music the reader asked for (`Toy::plays_music`): the playback category.
    pub music: bool,
    /// The senses the toy reads now (`Toy::senses`): the frame keeps the rest off, for the battery.
    pub senses: Senses,
    /// Nothing on screen moves fast (`Toy::calm`): the frame draws at most 60 frames a second, for the battery.
    pub calm: bool,
    /// The reader's reaction to what is open, while one can be given (`Toy::reaction`): a small control of the
    /// frame's own, by the mark, and `In::React` when it changes. None: no such control now.
    pub reaction: Option<Reaction>,
    /// Friends can play what is open with you, each on their own phone (`Toy::together`): the frame offers
    /// "Play together" (a new code), "Join" (a code typed) and, in a room, its code to share and "Leave".
    pub together: Option<crate::together::Shown>,
    /// The museum's wings as Earths of their own (Terra's halls, `Toy::halls`): the frame's small switch between
    /// them, and `In::Hall` when the reader picks one. None: no such switch now.
    pub halls: Option<Halls>,
}

/// The wing whose Earth shows, and every wing the switch offers, in `Kind::ALL`'s order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Halls {
    pub shown: Kind,
    pub wings: Vec<Wing>,
}

impl Halls {
    /// Every wing, `shown` showing.
    pub fn all(shown: Kind) -> Halls {
        Halls {
            shown,
            wings: Kind::ALL
                .into_iter()
                .map(|kind| Wing {
                    kind,
                    name: kind.wing(),
                })
                .collect(),
        }
    }
}

/// The reader's own word on a toy, for deciding which toys stay (Nov 30 2026: little reaction buttons in
/// the app, the signal for pruning): loved or meh (or neither), and whether it felt laggy, which is apart
/// (a loved toy that lags is mended, not cut).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reaction {
    pub feel: Option<Feel>,
    pub laggy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Feel {
    Love,
    Meh,
}

/// One time in a toy, ended (left, or the app put away): which toy, how long (seconds the app was in front),
/// whether it was opened on an earlier day too, and the reaction as it was left. No one is named in it, not
/// even a device: a frame may send it on to where the toys are weighed, or drop it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Visit {
    pub toy: String,
    pub seconds: u32,
    pub returning: bool,
    #[serde(flatten)]
    pub reaction: Reaction,
    /// How it ended (Terra: the way back, a pinch out, the app put away).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<crate::play::Left>,
    /// Milliseconds from the touch that asked to go in to the toy open (its making, and the card growing).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_ms: Option<u32>,
    /// Milliseconds from the way back to the Earth answering again (the toy shrinking into its card).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub close_ms: Option<u32>,
    /// The screen's kind (`play::screen`), and how it was played (`play::Play`): the host fills both in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screen: Option<String>,
    #[serde(flatten)]
    pub play: crate::play::Play,
}

/// What is on screen, in words (`Toy::about`).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct About {
    pub name: String,
    pub place: String,
    pub line: String,
}

/// What the mark opens (`what`: `none`, `demo` or `sheet`), whether a rule is off, and where the kit draws
/// it (points), unless the frame draws its own (`In::Frame { native_chrome: true }`).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Mark {
    pub what: MarkKind,
    pub off: bool,
    /// The mark glints, once, as a toy's first demo ends (`info::GLINT` seconds): the frame draws a ring
    /// breathing out of it, or, under Reduce Motion, nothing.
    pub glint: bool,
    pub at: Option<[f64; 2]>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MarkKind {
    #[default]
    None,
    Demo,
    Sheet,
}

/// The sheet: its rules page (the rules, the switches under them, the style's credit, "Show me" and "Where
/// this comes from") or its origins page, which takes the rules' place.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Sheet {
    pub page: Page,
    /// Two to four short lines, and a dimmer note (empty: none).
    pub lines: Vec<String>,
    pub note: String,
    /// The rules as switches (rules page only), by index for `In::Switch`.
    pub switches: Vec<Switch>,
    /// The style the toy is drawn in (rules page only), with its credit as one line.
    pub style: Option<Credit>,
    /// Whether the rules page offers "Show me" (the demo) and "Where this comes from" (the origins).
    pub demo: bool,
    pub origins: bool,
    /// The museum's wings this toy has labels in (`Toy::museum`), in `Kind::ALL`'s order: the rules page's
    /// doors (`In::Wing`), and the origins page's tabs.
    pub wings: Vec<Wing>,
    /// The wing the origins page shows, and its labels (origins page only).
    pub wing: Option<Kind>,
    pub exhibits: Vec<crate::info::Exhibit>,
    /// The toy asks for it hung from the top, clear of its scene (`Toy::card_at_top`, asked as it opened).
    pub top: bool,
}

/// One of the museum's wings, as its door or tab names it ("Animation"), and its kind for `In::Wing`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Wing {
    pub kind: Kind,
    pub name: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Page {
    Rules,
    Origins,
}

/// A style's credit: the film or process, who, where, when, and the sheet's line.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Credit {
    pub name: String,
    pub maker: String,
    pub place: String,
    pub year: u16,
    pub credit: String,
}

impl From<Style> for Credit {
    fn from(s: Style) -> Credit {
        Credit {
            name: s.name.into(),
            maker: s.maker.into(),
            place: s.place.into(),
            year: s.year,
            credit: s.credit(),
        }
    }
}

/// Something on screen a screen reader offers as a button: its words and where it is (points).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Button {
    pub label: String,
    pub at: [f64; 2],
}

/// The senses a toy reads (`Toy::senses`): a frame turns on only these. `shake` is the device's own motion
/// (toy-kit's shake.rs), `gravity` its tilt, `field` the magnetic field through it, `heading` the compass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Senses {
    pub shake: bool,
    pub gravity: bool,
    pub field: bool,
    pub heading: bool,
}

impl Default for Senses {
    /// A shake, which any toy may answer (`Toy::shaken`); tilt and compass only for the toys that ask.
    fn default() -> Senses {
        Senses {
            shake: true,
            gravity: false,
            field: false,
            heading: false,
        }
    }
}

impl Senses {
    /// Every sense (a host that holds toys asks for whatever the toy it holds asks for).
    pub fn any(&self) -> bool {
        self.shake || self.gravity || self.field || self.heading
    }
}

/// A haptic, as an intent: each frame plays it in its platform's own (Core Haptics' impacts on an iPhone,
/// Android's composed primitives where the phone has them, else its plain clicks).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Haptic {
    /// The lightest: a light landing, a click of a dial.
    #[default]
    Tick,
    /// Soft and round: something giving under a finger.
    Soft,
    /// Firm: a thing struck.
    Firm,
    /// Heavy and low: a wave breaking, thunder.
    Thud,
}

/// What the toy asks of the frame, once (`Frame::events_json`).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase", tag = "event")]
pub enum Out {
    /// Play a haptic.
    Haptic { haptic: Haptic },
    /// Show the platform's file picker for a sound file (`Toy::wants_file`).
    File,
    /// A time in a toy ended (`Toy::take_visits`).
    Visit { visit: Visit },
    /// What the socket to friends should do (`together::Op`).
    Together { together: crate::together::Op },
    /// Share a gift (`Toy::take_share`): the platform's share sheet with `url` (`gift::BASE` and `link`; the web
    /// puts its own address before `link`) and `words`.
    Share {
        url: String,
        link: String,
        words: String,
    },
    /// Something else a host notes for where the toys are weighed (`Toy::take_notes`).
    Note { note: crate::play::Note },
}

/// The wings a museum has labels in, in `Kind::ALL`'s order.
fn wings(museum: &[crate::info::Exhibit]) -> Vec<Kind> {
    Kind::ALL
        .into_iter()
        .filter(|k| museum.iter().any(|e| e.kind == *k))
        .collect()
}

/// What the reader did in the frame's own controls, or what the frame says of itself.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum In {
    /// The frame says what it draws itself: with `native_chrome`, the mark (and Terra its Earth mark) are the
    /// frame's controls, and the kit draws neither.
    Frame { native_chrome: bool },
    /// The mark was pressed (`t`: the frame's seconds): the sheet opened or closed, or the demo.
    Mark { t: f64 },
    /// The sheet on its rules page (from closed, or back from the origins).
    Rules,
    /// The origins page in the sheet's place ("Where this comes from"), on the museum's first wing.
    Origins,
    /// The origins page on one wing of the museum (a door on the rules page, or a tab on the origins).
    Wing { kind: Kind },
    /// The demo ("Show me").
    Demo { t: f64 },
    /// The sheet was dismissed in the frame (swiped down, or the system's back).
    Close,
    /// Rule `i` switched on or off.
    Switch { i: usize, on: bool },
    /// A screen reader pressed `buttons[i]`.
    Press { i: usize, t: f64 },
    /// The way back (`Chrome::back`): the frame's back button or the system's back gesture. With the sheet or
    /// the demo showing, it closes that instead.
    Back { t: f64 },
    /// The reader's text size against the platform's default (the frame's own measure, capped where its words
    /// are capped): the room a toy gives words the frame sets (`Ctx::text_scale`).
    Text { scale: f64 },
    /// A screen reader is running (or stopped): only then does the chrome carry `buttons`, which move every
    /// frame as Terra's lights do.
    Reader { on: bool },
    /// The reader's reaction to what is open changed in the frame's control (`Chrome::reaction`).
    React(Reaction),
    /// "Play together", "Join", "Leave", or the socket's word (`together::Ask`).
    Together(crate::together::Ask),
    /// The app was opened by a link with a gift in it (`gift`): the link, or its part after `#`.
    Gift { link: String },
    /// The reader picked a wing's Earth in the frame's switch (`Chrome::halls`).
    Hall { kind: Kind },
    /// The phone's thermal state changed: 0 as usual, 1 warm, 2 hot enough to slow itself, 3 critical (iOS's
    /// `ProcessInfo.ThermalState`, Android's thermal status folded to the same four). Only measured
    /// (`play.rs`'s `hot`).
    Heat { level: u8 },
}

impl In {
    /// The frame's time this carries, if any (the frame core rebases it: `frame::Origin`).
    pub fn time(&mut self) -> Option<&mut f64> {
        match self {
            In::Mark { t } | In::Demo { t } | In::Press { t, .. } | In::Back { t } => Some(t),
            In::Frame { .. }
            | In::Rules
            | In::Origins
            | In::Close
            | In::Switch { .. }
            | In::Reader { .. }
            | In::Text { .. }
            | In::Wing { .. }
            | In::Hall { .. }
            | In::React(_)
            | In::Together(_)
            | In::Gift { .. }
            | In::Heat { .. } => None,
        }
    }
}

// the chrome's side of the host
impl<T: Toy> Host<T> {
    /// The chrome now.
    pub fn chrome(&self) -> Chrome {
        let m = self.marks;
        let what = if !m.any() {
            MarkKind::None
        } else if m.sheet() {
            MarkKind::Sheet
        } else {
            MarkKind::Demo
        };
        // (the toy's labels only while its sheet shows them)
        let museum = if self.info.sheet_open() {
            self.toy.museum()
        } else {
            Vec::new()
        };
        let wings = wings(&museum);
        let wing = wings
            .contains(&self.wing)
            .then_some(self.wing)
            .or(wings.first().copied());
        let page = |page: Page, r: &Rules| Sheet {
            page,
            lines: r.lines.clone(),
            note: r.note.clone(),
            switches: Vec::new(),
            style: None,
            demo: false,
            origins: false,
            wings: wings
                .iter()
                .map(|&kind| Wing {
                    kind,
                    name: kind.wing(),
                })
                .collect(),
            wing: None,
            exhibits: Vec::new(),
            top: self.sheet_top,
        };
        let sheet = if let Some(r) = self.info.rules() {
            Some(Sheet {
                switches: self.toy.switches(),
                style: self.toy.style().map(Credit::from),
                demo: m.demo,
                origins: m.origins,
                ..page(Page::Rules, r)
            })
        } else {
            self.info.origins().map(|r| Sheet {
                wing,
                exhibits: museum
                    .iter()
                    .filter(|e| Some(e.kind) == wing)
                    .cloned()
                    .collect(),
                ..page(Page::Origins, r)
            })
        };
        // (a number that isn't one is `null` in JSON, which fails the iPhone's whole chrome and throws on
        // Android: a label with one is left out, and the monkey fails the toy that made it)
        let label = self
            .toy
            .label(&self.ctx)
            .filter(|l| l.at.iter().all(|x| x.is_finite()) && l.alpha.is_finite());
        // the demo's line gives way to words the toy has put up (Terra's demo raises a card: its name and place
        // stand where the line would, and the line has done its work)
        let caption = self
            .info
            .line()
            .filter(|_| label.as_ref().is_none_or(|l| l.alpha < 0.05))
            .map(str::to_string)
            .or_else(|| self.toy.notice());
        // (not while the sheet or a demo shows: a finger's demonstration, the sheet's own motion)
        let calm = self.toy.calm() && sheet.is_none() && caption.is_none();
        Chrome {
            about: self.toy.about(&self.ctx),
            mark: Mark {
                what,
                off: m.off,
                glint: self.info.glinting(),
                at: (!self.ctx.native_chrome)
                    .then(|| self.info_spot())
                    .flatten()
                    .filter(|p| p.iter().all(|x| x.is_finite())),
            },
            sheet,
            caption,
            label,
            title: self.toy.title(),
            buttons: self.reader_buttons(),
            back: self.toy.back(&self.ctx),
            back_shown: self.toy.back_shown(&self.ctx),
            music: self.toy.plays_music(),
            senses: self.toy.senses(),
            calm,
            reaction: self.toy.reaction(),
            together: self.toy.together().map(|t| self.ctx.together.shown(&t)),
            halls: self.toy.halls(),
        }
    }

    /// The toy's buttons for a screen reader, while one runs.
    fn reader_buttons(&self) -> Vec<Button> {
        if !self.reader {
            return Vec::new();
        }
        self.toy
            .buttons(&self.ctx)
            .into_iter()
            // (kept, so the indices `In::Press` sends stay the toy's, at the corner if not a number)
            .map(|(label, at)| Button {
                label,
                at: at.map(|x| if x.is_finite() { x } else { 0.0 }),
            })
            .collect()
    }

    /// The platform's back: it closes what shows first (the sheet, the demo), as the platforms' back does.
    fn back(&mut self, t: f64) {
        if self.info.is_open() {
            self.info.close();
        } else {
            self.toy.go_back(&mut self.ctx, t);
        }
    }

    /// What the reader did in the frame's controls (`send`, which measures it: play.rs).
    pub(crate) fn apply(&mut self, e: In) {
        match e {
            In::Frame { native_chrome } => {
                self.ctx.native_chrome = native_chrome;
                self.info.native = native_chrome;
                self.toy.settings(&mut self.ctx);
            }
            In::Mark { t } => self.open_mark(t),
            In::Rules => self.rules_page(),
            In::Origins => self.origins_page(None),
            In::Wing { kind } => self.origins_page(Some(kind)),
            In::Demo { t } => self.open_info(t),
            In::Close => {
                if self.info.sheet_open() {
                    self.info.close();
                }
            }
            In::Switch { i, on } => self.set_switch(i, on),
            In::Press { i, t } => self.press(i, t),
            In::Back { t } => self.back(t),
            e @ (In::Text { .. } | In::Reader { .. } | In::Heat { .. }) => self.phone(e),
            In::React(r) => self.toy.react(r),
            In::Together(a) => self.ctx.together.ask(a, self.toy.together().as_ref()),
            In::Gift { link } => self.gift(&link),
            In::Hall { kind } => self.toy.hall(kind),
        }
    }

    /// The sheet on its museum card (`In::Origins`: at its first wing), or on wing `kind` (`In::Wing`).
    fn origins_page(&mut self, kind: Option<Kind>) {
        match kind {
            Some(kind) => self.wing = kind,
            None if self.info.origins().is_none() && self.marks.origins => {
                self.wing = wings(&self.toy.museum())
                    .first()
                    .copied()
                    .unwrap_or(Kind::Look);
            }
            None => return,
        }
        if self.info.origins().is_none() && self.marks.origins {
            self.open_origins();
        }
    }

    /// What the phone says of itself: the reader's text size, a screen reader, the heat.
    fn phone(&mut self, e: In) {
        match e {
            In::Text { scale } => self.set_text_scale(scale),
            In::Reader { on } => self.reader = on,
            In::Heat { level } => self.play.heat(level),
            _ => {}
        }
    }

    /// The sheet on its rules page, opened outright (`In::Rules`).
    fn rules_page(&mut self) {
        // (only a toy with something for the sheet: a stale page's message over a bare Earth opens none)
        if self.info.rules().is_none() && self.marks.sheet() {
            // (from the origins: closed first, so the rules open rather than toggle shut)
            self.info.close();
            self.open_rules();
        }
    }

    /// The reader's text size, within what the card is laid out for (1 to 1.7, as the frames cap it).
    fn set_text_scale(&mut self, scale: f64) {
        let scale = if scale.is_finite() {
            scale.clamp(1.0, 1.7)
        } else {
            1.0
        };
        if scale != self.ctx.text_scale {
            self.ctx.text_scale = scale;
            self.toy.settings(&mut self.ctx);
        }
    }

    /// What the toy asked of the frame since the last call (its haptics, a file), forgetting them.
    pub fn take_events(&mut self) -> Vec<Out> {
        let mut out: Vec<Out> = self
            .ctx
            .take_haptics()
            .into_iter()
            .map(|haptic| Out::Haptic { haptic })
            .collect();
        if self.toy.wants_file() {
            out.push(Out::File);
        }
        for visit in self.toy.take_visits() {
            out.push(Out::Visit {
                visit: self.measured(visit),
            });
        }
        for note in self.toy.take_notes() {
            out.push(Out::Note {
                note: self.noted(note),
            });
        }
        out.extend(
            self.ctx
                .together
                .take_ops()
                .into_iter()
                .map(|together| Out::Together { together }),
        );
        if let Some(share) = self.toy.take_share() {
            match share.link() {
                Some(link) => {
                    #[cfg(not(target_arch = "wasm32"))]
                    crate::gift::shared(&link);
                    out.push(Out::Share {
                        url: format!("{}#{link}", crate::gift::BASE),
                        link,
                        words: share.words,
                    })
                }
                None => crate::log(&format!(
                    "{}: a gift of {} bytes: too big to share",
                    share.toy,
                    share.bytes.len()
                )),
            }
        }
        out
    }

    /// A gift opened from a link (`In::Gift`): the toy gets it if the link is whole, and says if it can't read it.
    pub fn gift(&mut self, link: &str) {
        let taken = crate::gift::open(link).is_some_and(|g| self.toy.received(&mut self.ctx, g));
        if !taken {
            crate::log(&format!(
                "a gift's link that couldn't be read ({} characters)",
                link.len()
            ));
        }
    }
}

#[cfg(test)]
#[path = "chrome_tests.rs"]
mod fixes;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_frame_sends_reads_as_json() {
        let e = |s: &str| serde_json::from_str::<In>(s).unwrap();
        assert_eq!(
            e(r#"{"frame": {"native_chrome": true}}"#),
            In::Frame {
                native_chrome: true
            }
        );
        assert_eq!(e(r#""rules""#), In::Rules);
        assert_eq!(
            e(r#"{"switch": {"i": 1, "on": false}}"#),
            In::Switch { i: 1, on: false }
        );
        assert_eq!(e(r#"{"back": {"t": 2.5}}"#), In::Back { t: 2.5 });
        assert_eq!(e(r#"{"text": {"scale": 1.4}}"#), In::Text { scale: 1.4 });
        assert_eq!(
            e(r#"{"wing": {"kind": "place"}}"#),
            In::Wing { kind: Kind::Place }
        );
        assert_eq!(
            e(r#"{"react": {"feel": "love", "laggy": false}}"#),
            In::React(Reaction {
                feel: Some(Feel::Love),
                laggy: false
            })
        );
        assert_eq!(
            e(r#"{"react": {"feel": null, "laggy": true}}"#),
            In::React(Reaction {
                feel: None,
                laggy: true
            })
        );
    }

    #[test]
    fn a_hall_is_picked_by_its_kind() {
        let i: In = serde_json::from_str(r#"{"hall":{"kind":"sound"}}"#).unwrap();
        assert_eq!(i, In::Hall { kind: Kind::Sound });
        let h = serde_json::to_string(&Halls::all(Kind::Place)).unwrap();
        assert!(
            h.starts_with(r#"{"shown":"place","wings":[{"kind":"look","name":"Animation"}"#),
            "{h}"
        );
    }

    #[test]
    fn a_visit_reads_flat() {
        let v = Out::Visit {
            visit: Visit {
                toy: "bats".into(),
                seconds: 42,
                returning: true,
                reaction: Reaction {
                    feel: Some(Feel::Meh),
                    laggy: true,
                },
                left: Some(crate::play::Left::Away),
                wait_ms: None,
                close_ms: None,
                screen: Some("small".into()),
                play: crate::play::Play {
                    touches: 7,
                    fps: Some(60),
                    ..Default::default()
                },
            },
        };
        assert_eq!(
            serde_json::to_string(&v).unwrap(),
            r#"{"event":"visit","visit":{"toy":"bats","seconds":42,"returning":true,"feel":"meh","laggy":true,"left":"away","screen":"small","touches":7,"fps":60}}"#
        );
    }

    #[test]
    fn events_are_tagged() {
        let j = serde_json::to_string(&Out::Haptic {
            haptic: Haptic::Thud,
        })
        .unwrap();
        assert_eq!(j, r#"{"event":"haptic","haptic":"thud"}"#);
        assert_eq!(
            serde_json::to_string(&Out::File).unwrap(),
            r#"{"event":"file"}"#
        );
    }
}
