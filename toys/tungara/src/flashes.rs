//! The flashes not yet on the plate. Each flash is painted when it fires (in `update`, at its own
//! instant) and kept as its list of shapes in a ring; `draw` adds to the plate every flash it hasn't yet,
//! oldest first. So the plate is the same however often it is drawn (a phone draws every frame, the
//! check's shadow runs only now and then): after a long gap it starts afresh from the last `RING` flashes,
//! and what is older than those has faded to nothing that shows (0.7^20, under a tenth of a level).
//! The lists are reused: nothing is made anew a flash once they have grown.

use crate::plate::Plate;
use toy_kit::paint::{Painter, Shape};
use toy_kit::Gpu;

const RING: usize = 20;

pub struct Flashes {
    ring: Vec<(Vec<Shape>, Vec<Shape>)>,
    painted: u64,
    exposed: u64,
    /// more fired than the ring holds since the last draw: the plate starts afresh
    fresh: bool,
}

impl Default for Flashes {
    fn default() -> Flashes {
        Flashes {
            ring: (0..RING).map(|_| (Vec::new(), Vec::new())).collect(),
            painted: 0,
            exposed: 0,
            fresh: false,
        }
    }
}

impl Flashes {
    /// Keeps what was just painted into `p` as the newest flash (`p` is left empty).
    pub fn take(&mut self, p: &mut Painter) {
        let slot = &mut self.ring[(self.painted % RING as u64) as usize];
        slot.0.clear();
        slot.1.clear();
        std::mem::swap(&mut slot.0, &mut p.shapes_over);
        std::mem::swap(&mut slot.1, &mut p.shapes_add);
        self.painted += 1;
        if self.painted - self.exposed > RING as u64 {
            self.exposed = self.painted - RING as u64;
            self.fresh = true;
        }
    }

    /// Forgets the flashes not yet exposed (the screen changed size: they were painted for the old one).
    pub fn forget(&mut self) {
        self.exposed = self.painted;
    }

    /// Adds every flash not yet on the plate, oldest first.
    pub fn expose(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        p: &mut Painter,
        plate: &mut Plate,
    ) {
        if self.fresh {
            self.fresh = false;
            plate.made = 0;
        }
        for i in self.exposed..self.painted {
            let slot = &mut self.ring[(i % RING as u64) as usize];
            std::mem::swap(&mut slot.0, &mut p.shapes_over);
            std::mem::swap(&mut slot.1, &mut p.shapes_add);
            let size = plate.size;
            p.render(gpu, enc, plate.exposure(), size, Some([0.0, 0.0, 0.0, 1.0]));
            let slot = &mut self.ring[(i % RING as u64) as usize];
            std::mem::swap(&mut slot.0, &mut p.shapes_over);
            std::mem::swap(&mut slot.1, &mut p.shapes_add);
            plate.expose(enc);
        }
        self.exposed = self.painted;
    }
}
