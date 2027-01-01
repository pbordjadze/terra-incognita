//! The host measures how a toy is played without the toy doing anything (`play.rs`), held on a test toy that
//! takes reactions while it is "open" and ends a visit when told. Needs a GPU (Mesa's lavapipe will do);
//! without one it says so and passes, as the chrome's fixes do.

use super::*;
use crate::chrome::{In, Out, Visit};
use crate::info::{Demo, Rules, Stroke};
use crate::switches::Switch;
use crate::{Ctx, Host, MemoryAssets, Phase, PointerEvent, Reaction, Toy};
use std::collections::HashMap;

#[derive(Default)]
struct Game {
    open: bool,
    ended: Vec<Visit>,
    switch: bool,
}

impl Toy for Game {
    fn new(_: &mut Ctx) -> anyhow::Result<Self> {
        Ok(Game::default())
    }
    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if e.phase == Phase::Down {
            ctx.round_over(Some(e.x as i64), 2);
        }
    }
    fn update(&mut self, _: &mut Ctx, _: f64, _: f64) {}
    fn draw(&mut self, _: &mut Ctx, _: &wgpu::TextureView) {}
    fn demo(&self, _: &Ctx) -> Option<Demo> {
        Some(Demo::new(
            "Touch it.",
            vec![Stroke::tap(0.5, [100.0, 100.0])],
        ))
    }
    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&["One."]))
    }
    fn switches(&self) -> Vec<Switch> {
        vec![Switch::new("Wind", self.switch), Switch::new("Rain", true)]
    }
    fn set_switch(&mut self, _: &mut Ctx, _: usize, on: bool) {
        self.switch = on;
    }
    fn info_at_start(&self) -> bool {
        false
    }
    fn reaction(&self) -> Option<Reaction> {
        self.open.then(Reaction::default)
    }
    fn take_visits(&mut self) -> Vec<Visit> {
        std::mem::take(&mut self.ended)
    }
}

fn down(t: f64, x: f64) -> PointerEvent {
    PointerEvent {
        id: 1,
        phase: Phase::Down,
        x,
        y: 400.0,
        t,
    }
}

fn up(t: f64, x: f64) -> PointerEvent {
    PointerEvent {
        phase: Phase::Up,
        ..down(t, x)
    }
}

#[test]
fn a_visit_carries_how_it_was_played() {
    let Some(gpu) = crate::gpu::shared() else {
        eprintln!("no GPU here: the host's measure was not checked");
        return;
    };
    let ctx = Ctx::new(gpu, Box::new(MemoryAssets(HashMap::new())), 780, 1688, 2.0);
    let mut host = Host::<Game>::new(ctx).unwrap();
    // a touch outside (the host's own screen) is not the visit's
    host.update(1.0);
    host.pointer(down(1.0, 50.0));
    host.pointer(up(1.05, 50.0));
    host.toy.open = true;
    let mut t = 2.0;
    for _ in 0..120 {
        host.update(t);
        t += 1.0 / 60.0;
    }
    host.pointer(down(t, 300.0));
    host.pointer(up(t, 300.0));
    host.pointer(down(t, 120.0));
    host.pointer(up(t, 120.0));
    host.send(In::Rules);
    host.send(In::Switch { i: 0, on: false });
    host.send(In::Demo { t });
    for _ in 0..30 {
        host.update(t);
        t += 1.0 / 60.0;
    }
    // a tap closes the demo early
    host.pointer(down(t, 400.0));
    host.update(t);
    host.toy.open = false;
    host.toy.ended.push(Visit {
        toy: "game".into(),
        seconds: 3,
        returning: false,
        reaction: Reaction::default(),
        left: Some(Left::Back),
        wait_ms: None,
        close_ms: None,
        screen: None,
        play: Play::default(),
    });
    let events = host.take_events();
    let Some(Out::Visit { visit }) = events.iter().find(|e| matches!(e, Out::Visit { .. })) else {
        panic!("no visit in {events:?}");
    };
    let p = &visit.play;
    assert_eq!(visit.screen.as_deref(), Some("small"));
    assert_eq!(p.first_touch_ms, Some(2000));
    assert_eq!(
        p.touches, 2,
        "the demo-closing tap is the mark's, not the toy's"
    );
    assert_eq!((p.sheet, p.flips, p.off, p.show_me), (1, 1, 1, 1));
    assert_eq!(p.demo, Some(DemoEnd::Cut));
    assert_eq!((p.rounds, p.best, p.players), (2, Some(300), 2));
    assert_eq!(p.fps, Some(60));
    assert_eq!(p.slow, Some(0));
}
