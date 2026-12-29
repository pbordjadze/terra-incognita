//! Floatees as seen with a crowd: the same toy, keeper of a sea shared with 40 simulated strangers
//! (`floatees::crowd`), so a plan shows what many people's toys look and sound like. Run through
//! tools/toys/floatees/crowd.sh; `FLOATEES_CROWD=<n>` sets how many strangers.
use floatees::Floatees;
use toy_kit::{info, switches::Switch, Ctx, PointerEvent, Synth, Toy};

struct Crowded(Floatees);

impl Toy for Crowded {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let n = std::env::var("FLOATEES_CROWD")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(40usize)
            .min(200);
        Ok(Crowded(Floatees::open(
            ctx,
            Box::new(floatees::crowd::Crowd::new(n)),
        )?))
    }
    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        self.0.warm(ctx)
    }
    fn resize(&mut self, ctx: &mut Ctx) {
        self.0.resize(ctx)
    }
    fn settings(&mut self, ctx: &mut Ctx) {
        self.0.settings(ctx)
    }
    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        self.0.pointer(ctx, e)
    }
    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.0.update(ctx, t, dt)
    }
    fn draw(&mut self, ctx: &mut Ctx, out: &wgpu::TextureView) {
        self.0.draw(ctx, out)
    }
    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        self.0.synth()
    }
    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        self.0.anchors()
    }
    fn project(&self, lonlat: [f64; 2]) -> Option<[f64; 2]> {
        self.0.project(lonlat)
    }
    fn demo(&self, ctx: &Ctx) -> Option<info::Demo> {
        self.0.demo(ctx)
    }
    fn rules(&self) -> Option<info::Rules> {
        Toy::rules(&self.0)
    }
    fn switches(&self) -> Vec<Switch> {
        self.0.switches()
    }
    fn set_switch(&mut self, ctx: &mut Ctx, i: usize, on: bool) {
        self.0.set_switch(ctx, i, on)
    }
}

fn main() {
    toy_kit::check::main::<Crowded>("floatees")
}
