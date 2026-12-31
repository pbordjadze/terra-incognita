//! The chrome's fixes, each held on a test toy (steam press regression 2, Dec 2026): every one of these was
//! fixed once in `chrome.rs` or `info.rs` without a test, and each test fails with its fix taken out.
//! Needs a GPU (Mesa's lavapipe will do); without one they say so and pass, as the host's invariants do.

use super::*;
use crate::info::{Demo, Exhibit, Kind, Stroke};
use crate::{Ctx, MemoryAssets, Phase, PointerEvent};
use std::cell::Cell;
use std::collections::HashMap;

/// A toy with every part of the sheet, that counts what the host asks of it.
#[derive(Default)]
struct Bench {
    /// What the toy has: rules, origins, a museum, switches, a demo (all off: a bare Earth).
    rules: bool,
    museum: bool,
    demo: bool,
    /// The label's alpha (Terra's raised card: its name and place over the scene).
    label: f64,
    backs: u32,
    museum_asked: Cell<u32>,
}

impl Toy for Bench {
    fn new(_: &mut Ctx) -> anyhow::Result<Self> {
        Ok(Bench {
            rules: true,
            museum: true,
            demo: true,
            ..Default::default()
        })
    }
    fn pointer(&mut self, _: &mut Ctx, _: PointerEvent) {}
    fn update(&mut self, _: &mut Ctx, _: f64, _: f64) {}
    fn draw(&mut self, _: &mut Ctx, _: &wgpu::TextureView) {}
    fn demo(&self, _: &Ctx) -> Option<Demo> {
        self.demo
            .then(|| Demo::new("Touch it.", vec![Stroke::tap(0.5, [100.0, 100.0])]))
    }
    fn rules(&self) -> Option<Rules> {
        self.rules.then(|| Rules::lines(&["One."]))
    }
    fn museum(&self) -> Vec<Exhibit> {
        self.museum_asked.set(self.museum_asked.get() + 1);
        if !self.museum {
            return Vec::new();
        }
        vec![Exhibit {
            kind: Kind::Look,
            title: "A film",
            by: "Someone, somewhere, 1952",
            how: "By hand.",
            see: None,
            at: None,
        }]
    }
    fn buttons(&self, _: &Ctx) -> Vec<(String, [f64; 2])> {
        vec![("a light".into(), [50.0, 50.0])]
    }
    fn back(&self, _: &Ctx) -> Option<String> {
        Some("Back".into())
    }
    fn go_back(&mut self, _: &mut Ctx, _: f64) {
        self.backs += 1;
    }
    fn label(&self, ctx: &Ctx) -> Option<Label> {
        let p = ctx.points();
        Some(Label {
            at: [10.0, 10.0, p[0] - 20.0, 80.0],
            alpha: self.label,
            dark: true,
            lines: vec!["Name".into(), "Place".into()],
        })
    }
}

fn bench() -> Option<Host<Bench>> {
    let Some(gpu) = crate::gpu::shared() else {
        eprintln!("no GPU here: the chrome's fixes were not checked");
        return None;
    };
    let ctx = Ctx::new(gpu, Box::new(MemoryAssets(HashMap::new())), 780, 1688, 2.0);
    let mut host = Host::<Bench>::new(ctx).unwrap();
    host.first_info.on = false;
    host.update(1.0);
    Some(host)
}

fn page(host: &Host<Bench>) -> Option<Page> {
    host.chrome().sheet.map(|s| s.page)
}

/// The rules page opened from the origins comes back to the rules, not shut: a frame's back from "Where this
/// comes from" sends `In::Rules`, which once toggled the sheet closed (b40d5c0e).
#[test]
fn the_rules_open_from_the_origins_and_stay_open() {
    let Some(mut host) = bench() else { return };
    host.send(In::Rules);
    assert_eq!(page(&host), Some(Page::Rules));
    host.send(In::Origins);
    assert_eq!(page(&host), Some(Page::Origins));
    host.send(In::Rules);
    assert_eq!(page(&host), Some(Page::Rules), "back from the origins");
    // opened outright: a second `Rules` (a frame sending it twice) leaves it open
    host.send(In::Rules);
    assert_eq!(page(&host), Some(Page::Rules), "rules sent twice");
    // and a wing's door opens the origins on that wing
    host.send(In::Wing { kind: Kind::Look });
    let s = host.chrome().sheet.unwrap();
    assert_eq!((s.page, s.wing), (Page::Origins, Some(Kind::Look)));
}

/// Back closes what shows first, the sheet or the demo, as the platforms' back does; only then is it the
/// toy's way back (f09961b5).
#[test]
fn back_closes_the_sheet_and_the_demo_before_it_leaves() {
    let Some(mut host) = bench() else { return };
    host.send(In::Rules);
    host.send(In::Back { t: 2.0 });
    assert!(host.chrome().sheet.is_none(), "back left the sheet up");
    assert_eq!(host.toy.backs, 0, "back left the toy with its sheet up");
    host.send(In::Demo { t: 2.1 });
    assert!(host.info.is_open(), "the demo didn't open");
    host.send(In::Back { t: 2.2 });
    // (the demo ends at the next frame, which lifts its ghost finger)
    host.update(2.25);
    assert!(!host.info.is_open(), "back left the demo playing");
    assert_eq!(host.toy.backs, 0, "back left the toy during its demo");
    host.update(2.3);
    host.send(In::Back { t: 2.4 });
    assert_eq!(host.toy.backs, 1, "back with nothing showing is the toy's");
}

/// The toy's buttons go in the chrome only while a screen reader runs: they move every frame, and a frame
/// without a reader has no use for them (f09961b5).
#[test]
fn the_buttons_are_in_the_chrome_only_with_a_reader() {
    let Some(mut host) = bench() else { return };
    assert!(host.chrome().buttons.is_empty());
    host.send(In::Reader { on: true });
    assert_eq!(host.chrome().buttons.len(), 1);
    host.send(In::Reader { on: false });
    assert!(host.chrome().buttons.is_empty());
}

/// A toy with nothing for the sheet (Terra's bare Earth) has no mark and never a sheet, whatever a frame
/// sends (ca5004c9: the sheet showed a toy's name over the Earth's own lines; `In::Rules` still opened an
/// empty one until regression 2).
#[test]
fn a_toy_with_nothing_for_the_sheet_never_shows_one() {
    let Some(mut host) = bench() else { return };
    (host.toy.rules, host.toy.museum, host.toy.demo) = (false, false, false);
    host.update(1.1);
    let c = host.chrome();
    assert_eq!(c.mark.what, MarkKind::None);
    assert!(c.mark.at.is_none(), "a mark's place with no mark");
    for (k, e) in [
        In::Mark { t: 1.2 },
        In::Rules,
        In::Origins,
        In::Wing { kind: Kind::Place },
        In::Demo { t: 1.3 },
    ]
    .into_iter()
    .enumerate()
    {
        let what = format!("{e:?}");
        host.send(e);
        host.update(1.2 + k as f64 * 0.01);
        assert!(host.chrome().sheet.is_none(), "{what} opened a sheet");
        assert!(!host.info.is_open(), "{what} opened something");
    }
    // with only a demo, the mark plays it and opens no sheet
    host.toy.demo = true;
    host.update(1.5);
    assert_eq!(host.chrome().mark.what, MarkKind::Demo);
    host.send(In::Mark { t: 1.6 });
    assert!(host.info.is_open() && host.chrome().sheet.is_none());
}

/// The mark pressed while a demo plays opens the sheet, not only ends the demo: on a first visit the demo
/// opens by itself, and the reader's first press of "About this toy" did nothing they could see but stop it
/// (the bug hunt, Dec 3). No glint follows: the sheet it would point to is already up.
#[test]
fn the_mark_during_the_first_demo_opens_the_sheet() {
    let Some(mut host) = bench() else { return };
    host.first_info.on = true;
    host.ctx.show_info();
    host.update(1.1);
    assert!(host.info.is_open(), "the first visit's demo didn't open");
    host.send(In::Mark { t: 1.2 });
    assert_eq!(
        page(&host),
        Some(Page::Rules),
        "the mark only ended the demo"
    );
    host.update(1.3);
    assert!(
        host.info.line().is_none(),
        "the demo played on under the sheet"
    );
    assert!(
        host.info.glint.is_none(),
        "the mark glinted with its sheet up"
    );
    assert_eq!(
        page(&host),
        Some(Page::Rules),
        "the sheet closed as the demo ended"
    );
    // a second press closes the sheet, as ever
    host.send(In::Mark { t: 1.4 });
    assert!(page(&host).is_none());
    // the first demo run out by itself, then the mark: the glint goes as the sheet comes (the second reviewer)
    host.info.glint = Some(1.5);
    host.send(In::Mark { t: 1.6 });
    assert_eq!(page(&host), Some(Page::Rules));
    assert!(
        host.info.glint.is_none(),
        "the mark glinted with its sheet up"
    );
}

/// The same on the web, where the kit draws the mark and a finger presses it: the press on the mark during
/// the demo is the mark's (the reviewer's catch: it was taken as the demo's closing tap, so the sheet never
/// came); a tap anywhere else still only ends the demo.
#[test]
fn a_finger_on_the_drawn_mark_during_the_demo_opens_the_sheet() {
    let Some(mut host) = bench() else { return };
    let spot = crate::info::Info::spot(host.ctx.points());
    let finger = |id, phase, at: [f64; 2], t| PointerEvent {
        id,
        phase,
        x: at[0],
        y: at[1],
        t,
    };
    // elsewhere: the demo ends and no sheet comes
    host.send(In::Demo { t: 1.1 });
    host.update(1.15);
    host.pointer(finger(1, Phase::Down, [200.0, 400.0], 1.2));
    host.update(1.25);
    host.pointer(finger(1, Phase::Up, [200.0, 400.0], 1.3));
    assert!(
        page(&host).is_none(),
        "a tap away from the mark opened the sheet"
    );
    assert!(
        host.info.line().is_none(),
        "a tap away from the mark left the demo playing"
    );
    // on the mark, lifted in the same frame or the next: the sheet
    for (k, frame_between) in [false, true].into_iter().enumerate() {
        let t = 2.0 + k as f64;
        host.send(In::Demo { t });
        host.update(t + 0.05);
        host.pointer(finger(2, Phase::Down, spot, t + 0.1));
        if frame_between {
            host.update(t + 0.15);
        }
        host.pointer(finger(2, Phase::Up, spot, t + 0.2));
        host.update(t + 0.25);
        assert_eq!(
            page(&host),
            Some(Page::Rules),
            "the drawn mark only ended the demo ({k})"
        );
        assert!(
            host.info.line().is_none(),
            "the demo played on under the sheet ({k})"
        );
        host.send(In::Close);
    }
    // pressed on the mark and slid away: a tap anywhere, which ends the demo
    host.send(In::Demo { t: 4.0 });
    host.update(4.05);
    host.pointer(finger(3, Phase::Down, spot, 4.1));
    host.pointer(finger(3, Phase::Up, [200.0, 400.0], 4.2));
    host.update(4.25);
    assert!(
        page(&host).is_none() && host.info.line().is_none(),
        "a press slid off the mark"
    );
}

/// The demo's line gives way to words the toy puts up over it (Terra's demo raises a card, whose name and
/// place stand where the line would): the two never show at once (ad5add27).
#[test]
fn the_demo_line_gives_way_to_a_raised_card() {
    let Some(mut host) = bench() else { return };
    host.send(In::Demo { t: 1.1 });
    host.update(1.2);
    assert_eq!(host.chrome().caption.as_deref(), Some("Touch it."));
    host.toy.label = 1.0;
    let c = host.chrome();
    assert!(c.caption.is_none(), "the line over a raised card");
    assert!(c.label.is_some());
    // as the card fades almost out, the line comes back
    host.toy.label = 0.01;
    assert_eq!(host.chrome().caption.as_deref(), Some("Touch it."));
}

/// The chrome asks for the museum's labels only while the sheet shows (0dba29ab: it read them every frame,
/// a few allocations a frame for nothing). (The mark still asks each frame whether there is a museum at all,
/// `marks_step`, where a toy has no origins of its own: that is the host's, not the chrome's.)
#[test]
fn the_chrome_reads_the_museum_only_with_the_sheet_up() {
    let Some(mut host) = bench() else { return };
    host.toy.museum_asked.set(0);
    for _ in 0..10 {
        let _ = host.chrome();
    }
    assert_eq!(host.toy.museum_asked.get(), 0, "read with the sheet shut");
    host.send(In::Origins);
    host.send(In::Rules);
    host.toy.museum_asked.set(0);
    let c = host.chrome();
    assert!(host.toy.museum_asked.get() > 0);
    assert_eq!(c.sheet.unwrap().wings.len(), 1, "the museum's one wing");
}
