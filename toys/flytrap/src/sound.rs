//! The picture palace's accompaniment (stub while the picture is made).
use std::sync::{Arc, Mutex};
use toy_kit::Synth;

#[derive(Default)]
struct Shared;

#[derive(Clone, Default)]
pub struct Pit(Arc<Mutex<Shared>>);

impl Pit {
    pub fn new() -> Pit {
        Pit::default()
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Silent)
    }
    pub fn touch(&self, _count: u32, _pan: f32, _open: bool) {}
    pub fn snap(&self, _closing: u32, _pan: f32) {}
    pub fn seal(&self, _pan: f32) {}
    pub fn reopen(&self, _fed: bool, _pan: f32) {}
    pub fn slip(&self, _pan: f32) {}
    pub fn miss(&self, _pan: f32) {}
    pub fn set(&self, _flies: &[(f32, f32)], _tension: f32, _t: f32) {}
}

struct Silent;
impl Synth for Silent {
    fn render(&mut self, out: &mut [f32], _c: usize, _r: f64) {
        out.fill(0.0);
    }
}
