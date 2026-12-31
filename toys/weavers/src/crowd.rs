//! The toy as it looks with a crowd: `Crowd` is the toy on an in-process hub (`hub.rs`) with forty
//! strangers who weave as the monkey would, at random, each from its own copy of the world, seat 1 keeping
//! it. For the harness (`tools/toys/weavers/crowd.sh`) and the critic; the toy itself is `Weavers`. Also the
//! museum card, shared by both.

use crate::hub::{Endpoint, Hub, Shared};
use crate::ink::Rng;
use crate::nest;
use crate::play;
use crate::world::{Net, World};
use crate::Weavers;
use toy_kit::{info, Ctx, PointerEvent, Synth, Toy};

pub fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Drawtoons",
            "Denis Purchase, Alpha Film Studio, South Africa, from 1947",
            "Cinema adverts drawn as lightning sketches: pencilled, rubbed out, then inked under the camera a section at a time.",
        )
        .see(
            "Read Shapurjee's history",
            "https://hdl.handle.net/10539/7121",
        )
        .at(28.05, -26.20),
        Exhibit::sound(
            "Penny whistle jive",
            "Johannesburg's street corners, 1950s",
            "A tin whistle over a guitar's shuffle and a bass. Here the weavers play it, a note for each straw.",
        )
        .see(
            "Read about tin whistle jive",
            "https://electricjive.blogspot.com/2014/11/tin-whistle-jive-and-roots-of-kwela.html",
        )
        .at(28.05, -26.20),
        Exhibit::real(
            "The large communal nests of sociable weavers",
            "Lowney, Bolopo, Krochuk and Thomson, Frontiers in Ecology and Evolution, 2020",
            "Loggers in 332 chambers at Tswalu, round the year. On a 45 °C afternoon, the deepest were about 10 °C cooler.",
        )
        .see(
            "Read the paper",
            "https://www.frontiersin.org/articles/10.3389/fevo.2020.570006",
        )
        .at(22.47, -27.25),
        Exhibit::place(
            "Kgalagadi Transfrontier Park, Northern Cape",
            "South Africa and Botswana, along the dry Auob and Nossob riverbeds",
            "The nests sit in the camelthorns along the riverbeds. Stop at one in the cool of the morning and listen.",
        )
        .see(
            "Read about the park",
            "https://en.wikipedia.org/wiki/Kgalagadi_Transfrontier_Park",
        ),
    ]
}

/// A stranger: its own world, on its own seat, weaving now and then.
struct Stranger {
    net: Endpoint,
    world: World,
    next: f64,
}

/// The toy with forty strangers.
pub struct Crowd {
    pub toy: Weavers,
    hub: Shared,
    strangers: Vec<Stranger>,
    rng: Rng,
}

/// How many strangers, and the toy's own seat among them.
pub const STRANGERS: u32 = 40;
const MY_SEAT: u32 = 23;

impl Crowd {
    fn tick(&mut self, t: f64) {
        self.hub.borrow_mut().now = t;
        let base = nest::base();
        for s in self.strangers.iter_mut() {
            s.world.step(&mut s.net, t);
            s.world.events.clear();
            s.world.arrived.clear();
            s.world.left.clear();
            if t >= s.next {
                s.next = t + 2.0 + 7.0 * self.rng.unit();
                let home = nest::site(nest::site_of(s.net.me()));
                let p = [
                    home[0] + 0.4 * self.rng.signed(),
                    home[1] + 0.6 * self.rng.unit(),
                ];
                if let Some(c) = play::pick(&base, &s.world.view(), p, &[]) {
                    s.world.weave(&s.net, c, t);
                }
            }
        }
    }
}

impl Toy for Crowd {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let hub = Hub::new();
        let mut strangers = Vec::new();
        let mut rng = Rng::new(4040);
        for seat in 1..=STRANGERS + 1 {
            if seat == MY_SEAT {
                continue;
            }
            strangers.push(Stranger {
                net: Hub::join(&hub, seat),
                world: World::new(),
                next: 0.5 + 6.0 * rng.unit(),
            });
        }
        let me = Hub::join(&hub, MY_SEAT);
        let toy = Weavers::with_net(ctx, Box::new(me))?;
        Ok(Crowd {
            toy,
            hub,
            strangers,
            rng,
        })
    }
    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        self.toy.warm(ctx)
    }
    fn resize(&mut self, ctx: &mut Ctx) {
        self.toy.resize(ctx)
    }
    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        self.toy.pointer(ctx, e)
    }
    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.tick(t);
        self.toy.update(ctx, t, dt)
    }
    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        self.toy.draw(ctx, target)
    }
    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        self.toy.synth()
    }
    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        self.toy.anchors()
    }
    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        self.toy.switches()
    }
    fn set_switch(&mut self, ctx: &mut Ctx, i: usize, on: bool) {
        self.toy.set_switch(ctx, i, on)
    }
}
