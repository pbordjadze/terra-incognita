//! Turning the swell. The generator is set to its new heading on a second tank, which runs the new swell
//! in round the same shells, some seconds of it a frame at a time, out of sight; then the picture fades
//! from the old water to the new, the old swell dying out as the new one comes up. (Turned in place, the
//! old swell takes half a minute to leave the tank, and the two cross in a grid all that while.)

use crate::tank::{Tank, DT};

/// Seconds of the new swell run in before it is shown, the most steps of it run a frame and the time
/// they may take (s; a slow phone takes longer to turn rather than drop frames), and the fade (s).
const AHEAD: f32 = 14.0;
const PER_FRAME: u32 = 20;
const SPEND: f64 = 0.003;
pub const FADE: f64 = 1.2;

#[derive(Default)]
pub struct Turn {
    /// the tank the new swell is being run up in, and the steps it still needs
    next: Option<(Tank, u32)>,
    /// the tank fading out, and when it began to
    old: Option<(Tank, f64)>,
    mix: Vec<f32>,
}

impl Turn {
    /// Sets the generator to `angle` on a fresh tank like `tank`.
    pub fn start(&mut self, tank: &Tank, angle: f32) {
        let mut n = Tank::new(tank.nx, tank.ny, angle);
        n.shells = tank.shells.clone();
        n.on = tank.on;
        n.settle();
        self.next = Some((n, (AHEAD / DT) as u32));
    }

    /// Where the swell is being turned to, while it is.
    pub fn target(&self) -> Option<f32> {
        self.next.as_ref().map(|(n, _)| n.angle)
    }

    /// Whether a new swell is still being run in.
    pub fn busy(&self) -> bool {
        self.next.is_some()
    }

    /// The shells or the rules changed: the tank being run up takes them too.
    pub fn follow(&mut self, tank: &Tank) {
        if let Some((n, _)) = &mut self.next {
            n.shells = tank.shells.clone();
            n.on = tank.on;
            n.touch();
        }
    }

    /// Forgets any turn under way (a restore, a resize).
    pub fn clear(&mut self) {
        self.next = None;
        self.old = None;
    }

    /// Runs the new swell on, and once it is ready makes it `tank`, the old one fading.
    pub fn run(&mut self, tank: &mut Tank, t: f64, dt: f32) -> bool {
        let mut swapped = false;
        if let Some((n, left)) = &mut self.next {
            let start = toy_kit::wall_clock();
            let mut ran = 0;
            while *left > 0 && ran < PER_FRAME && toy_kit::wall_clock() - start < SPEND {
                let k = (*left).min(2);
                n.run(k as f32 * DT, k);
                *left -= k;
                ran += k;
            }
            if *left == 0 {
                if let Some((n, _)) = self.next.take() {
                    let old = std::mem::replace(tank, n);
                    self.old = Some((old, t));
                    swapped = true;
                }
            }
        }
        if let Some((o, at)) = &mut self.old {
            o.run(dt, 6);
            if t - *at > FADE {
                self.old = None;
            }
        }
        swapped
    }

    /// The water to show: the tank's, or while one fades, the new faded in over the old.
    pub fn water<'a>(&'a mut self, tank: &'a Tank, t: f64) -> &'a [f32] {
        let Some((o, at)) = &self.old else {
            return &tank.h;
        };
        if o.h.len() != tank.h.len() {
            return &tank.h;
        }
        let u = ((t - at) / FADE).clamp(0.0, 1.0) as f32;
        let u = u * u * (3.0 - 2.0 * u);
        self.mix.clear();
        self.mix
            .extend(o.h.iter().zip(&tank.h).map(|(a, b)| a + (b - a) * u));
        &self.mix
    }
}
