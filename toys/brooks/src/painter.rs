//! The painter: the clay (`Canvas`), the water's own state and what the hand remembers of the last frame,
//! and a frame's work on them in four steps. Natively the work goes to a thread of its own (`Away`): a
//! frame's update only hands it a copy of the falls and later takes back the finished picture as half
//! floats, so an update costs next to nothing however busy the machine. On the web, which has no
//! threads, the toy does the steps itself, one an update.

use crate::canvas::{Canvas, NX, NY};
use crate::falls::Falls;
use crate::figures::{self, Hand};
use crate::rework::Rework;
use crate::water::Water;
use toy_kit::field::half;

/// How far the scene is laid back over where a figure was (the rest is the last frame's ghost).
pub const LAY_BACK: f32 = 0.62;

/// A frame's steps.
pub const STEPS: u8 = 4;

pub struct Studio {
    pub canvas: Canvas,
    water: Water,
    hand: Hand,
    still: Rework,
}

impl Default for Studio {
    fn default() -> Self {
        Self::new()
    }
}

impl Studio {
    pub fn new() -> Studio {
        Studio {
            canvas: Canvas::new(),
            water: Water::new(),
            hand: Hand::default(),
            still: Rework::new(),
        }
    }

    /// One of a frame's steps: the scene laid back where figures were, the still parts worked over and the
    /// face's streaks pressed on; the water laid back and the pool's pressed; the figures behind pressed
    /// anew; those in front.
    pub fn step(&mut self, k: u8, falls: &Falls, frame: i64) {
        let c = &mut self.canvas;
        let t = falls.t;
        match k {
            0 => {
                c.lift_figures(LAY_BACK);
                self.still.frame(c, t);
                self.water.face(c, t);
            }
            1 => {
                self.water.lay_back(c);
                self.water.pool(c, t, falls.churn);
            }
            2 => {
                c.tracking = true;
                figures::remodel(c, falls, &mut self.hand);
                figures::press_back(c, falls, frame);
                c.tracking = false;
            }
            3 => {
                c.tracking = true;
                figures::press_front(c, falls, &falls.pushes, frame);
                c.tracking = false;
            }
            _ => {}
        }
    }

    /// Rows `y0..y1` of the clay as half floats into `out` (the whole grid's, four a cell).
    pub fn halves(&self, out: &mut [u16], y0: usize, y1: usize) {
        let (y0, y1) = (y0.min(NY), y1.min(NY));
        if y0 >= y1 || out.len() != NX * NY * 4 {
            return;
        }
        let cells = &self.canvas.cells[y0 * NX..y1 * NX];
        for (h, x) in out[y0 * NX * 4..y1 * NX * 4]
            .iter_mut()
            .zip(cells.iter().flatten())
        {
            *h = half(*x);
        }
    }
}

/// A frame to paint: the falls as they were when it began, its number, and where its half floats go.
#[cfg(not(target_arch = "wasm32"))]
type Job = (Falls, i64, Vec<u16>);

/// The painter at work on a thread of its own, one frame at a time. It looks for work every few
/// milliseconds rather than being woken: a wake hands the woken thread the core, and on a busy machine
/// the update that woke it then waits a whole time slice.
#[cfg(not(target_arch = "wasm32"))]
pub struct Away {
    job: std::sync::Arc<std::sync::Mutex<Option<Job>>>,
    done: std::sync::mpsc::Receiver<Vec<u16>>,
    painted: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Away {
    /// The painter at work from the start: the scene painted first (the toy warm once it is), then
    /// frames as they come.
    pub fn start(mut studio: Studio) -> Away {
        let job = std::sync::Arc::new(std::sync::Mutex::new(None::<Job>));
        let (outbox, done) = std::sync::mpsc::channel();
        let desk = job.clone();
        let painted = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let done_painting = painted.clone();
        std::thread::spawn(move || {
            for part in 0..crate::board::PARTS {
                crate::board::paint(&mut studio.canvas, part);
            }
            done_painting.store(true, std::sync::atomic::Ordering::Release);
            Self::work(studio, &desk, &outbox);
        });
        Away { job, done, painted }
    }

    /// Whether the scene is painted.
    pub fn ready(&self) -> bool {
        self.painted.load(std::sync::atomic::Ordering::Acquire)
    }

    fn work(
        mut studio: Studio,
        desk: &std::sync::Arc<std::sync::Mutex<Option<Job>>>,
        outbox: &std::sync::mpsc::Sender<Vec<u16>>,
    ) {
        loop {
            // it ends when the toy is gone (the desk its own alone, or the outbox closed)
            if std::sync::Arc::strong_count(desk) == 1 {
                break;
            }
            let next = desk.lock().ok().and_then(|mut j| j.take());
            let Some((falls, frame, mut out)) = next else {
                std::thread::sleep(std::time::Duration::from_millis(3));
                continue;
            };
            for k in 0..STEPS {
                studio.step(k, &falls, frame);
            }
            studio.halves(&mut out, 0, NY);
            if outbox.send(out).is_err() {
                break;
            }
        }
    }

    /// A frame to paint, into `out`; given back if the painter's desk can't be had this moment.
    pub fn send(&self, falls: Falls, frame: i64, out: Vec<u16>) -> Option<Vec<u16>> {
        match self.job.try_lock() {
            Ok(mut j) => {
                *j = Some((falls, frame, out));
                None
            }
            Err(_) => Some(out),
        }
    }

    /// The painted frame, if it is done (`wait`: waiting for it).
    pub fn take(&self, wait: bool) -> Option<Vec<u16>> {
        if wait {
            self.done.recv().ok()
        } else {
            self.done.try_recv().ok()
        }
    }
}
