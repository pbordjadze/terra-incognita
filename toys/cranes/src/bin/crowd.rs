//! The crowd harness: the toy as it is with forty strangers in the world, their cranes standing in the
//! shallows and calling and dancing at a person's pace (`world::Crowd`), so the shared roost can be seen
//! before the kit's line is on this branch. The same check as `cranes-check`:
//! `cargo run -p cranes --bin cranes-crowd --release -- play cranes/plans/start.json <out-dir>`
//! (`tools/toys/cranes/crowd.sh` films it). `CRANES_CROWD=<n>` sets how many (default 40).
use cranes::world::Crowd;
use cranes::Cranes;
use toy_kit::{Ctx, PointerEvent, Synth, Toy};

struct Crowded(Cranes);

impl Toy for Crowded {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let n = std::env::var("CRANES_CROWD")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(40usize)
            .min(64);
        Ok(Crowded(Cranes::with_net(ctx, Box::new(Crowd::new(n)))))
    }
    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        self.0.warm(ctx)
    }
    fn resize(&mut self, ctx: &mut Ctx) {
        self.0.resize(ctx)
    }
    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        self.0.pointer(ctx, e)
    }
    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.0.update(ctx, t, dt)
    }
    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        self.0.draw(ctx, target)
    }
    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        self.0.synth()
    }
    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        self.0.anchors()
    }
    fn set_switch(&mut self, ctx: &mut Ctx, i: usize, on: bool) {
        self.0.set_switch(ctx, i, on)
    }
    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        self.0.switches()
    }
}

fn main() {
    toy_kit::check::main::<Crowded>("cranes")
}
