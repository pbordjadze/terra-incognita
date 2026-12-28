//! The sand on the lightbox, grain by grain, as Caroline Leaf animated it: "a small square box with a
//! one-inch layer of sand is lit from below and filmed from above … by varying the thickness of the
//! sand, all shades of grey are possible … she makes her marks on the surface with either her hands or
//! a small tool, photographs two frames and then changes the configuration of the sand slightly …
//! sand animation is a question of displacing masses" (R. Blumer, Cinema Canada, 1977; SOURCES.md).
//!
//! So the glass holds a count of grains in every cell, and nothing makes or destroys a grain: the
//! picture changes only as grains are moved. Each drawing the hand looks at the storyboard (`board`,
//! how deep the sand should lie for the picture wanted) and moves sand toward it, a few grains at a
//! time and only from a cell to its neighbour, where the camera would see the difference: where the
//! sand is already deep enough to stop the lamp, a little more or less is left as it lies. Sand
//! pushed out of a cleared channel heaps on its banks; a channel to be filled is filled from the heaps
//! beside it ("when I wanted to get rid of something, I just made it go back into a pile of sand").
//! A finger on the glass ploughs a furrow, the sand heaped ahead of it and to its sides, and a slope
//! steeper than sand will stand at slides.

/// Grains deep enough that the lamp barely shows through: past this the camera sees no difference, so
/// the hand leaves the sand as it lies (as much as `SLACK` more heaped on it).
pub const OPAQUE: u16 = 30;
const SLACK: u16 = 22;
/// The most grains the hand moves from a cell in one push, and the pushes a drawing.
const REACH: u16 = 6;
const PASSES: usize = 2;
/// Drawings a sweep of the whole glass takes.
const SWEEP_DRAWINGS: usize = 12;
/// A stroke's longest reach, cells, and the most grains it carries.
const STROKE: u16 = 30;
const LOAD: u16 = 30;
/// The least room (or spare sand) a place must have for a stroke to go to it.
const ROOMY: u16 = 4;
/// The chance a push, finding no neighbour to work with, sprinkles or sweeps instead.
const STUCK: f32 = 0.45;
/// The steepest step from a cell to its neighbour that sand stands at, grains.
pub const REPOSE: u16 = 14;
/// The most grains a cell holds (the texture's byte).
const FULL: u16 = 255;

const NEAR: [(i32, i32); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (-1, -1),
    (1, -1),
    (-1, 1),
];

/// What a stroke looks for: a cell short of sand, one with room for more, one with some to spare.
#[derive(Clone, Copy)]
enum Want {
    Short,
    Room,
    Spare,
}

pub struct Glass {
    pub w: usize,
    pub h: usize,
    pub grains: Vec<u16>,
    /// How deep the hand will leave each cell: at least `lo`, at most `hi` (from the board).
    lo: Vec<u16>,
    hi: Vec<u16>,
    /// The cells to look at this push, and a stamp so each is listed once.
    todo: Vec<u32>,
    next: Vec<u32>,
    mark: Vec<u32>,
    stamp: u32,
    rng: u64,
    /// The nearest cell of each that has room for more (or sand to spare), and how far (the strokes').
    far: Vec<u16>,
    from: Vec<u32>,
    /// The drawing's work under way: the cells being worked, whether any has too much or too little,
    /// and how far it has got (0: none under way).
    worked: Vec<u32>,
    over: bool,
    under: bool,
    stage: u8,
    /// Drawings swept so far (`sweep` works on the next band of rows each one).
    swept: usize,
    /// The pile beside the glass: grains swept off it, or to be sprinkled from it.
    pub pile: i64,
    /// Grains moved since it was last read: by the hand, and by a finger (the sound's).
    pub by_hand: u32,
    pub by_finger: u32,
}

fn band(t: u16) -> (u16, u16) {
    if t >= OPAQUE {
        (OPAQUE, (t + SLACK).min(FULL))
    } else {
        let tol = 1 + t / 6;
        (t.saturating_sub(tol), t + tol)
    }
}

impl Glass {
    /// The sand poured and spread to the board before the camera rolls.
    pub fn poured(w: usize, h: usize, board: &[f32], seed: u64) -> Glass {
        let mut g = Glass {
            w,
            h,
            grains: vec![0; w * h],
            lo: vec![0; w * h],
            hi: vec![0; w * h],
            todo: Vec::new(),
            next: Vec::new(),
            mark: vec![0; w * h],
            stamp: 0,
            rng: seed | 1,
            pile: 0,
            worked: Vec::new(),
            over: false,
            under: false,
            stage: 0,
            swept: 0,
            far: vec![0; w * h],
            from: vec![0; w * h],
            by_hand: 0,
            by_finger: 0,
        };
        for i in 0..w * h {
            let r = g.rand();
            g.grains[i] = (board[i].max(0.0) + r).floor().min(FULL as f32) as u16;
        }
        g
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }

    fn list(&mut self, c: usize) {
        if self.mark[c] != self.stamp {
            self.mark[c] = self.stamp;
            self.next.push(c as u32);
        }
    }

    /// The cell's neighbours that are on the glass.
    fn around(&self, c: usize) -> impl Iterator<Item = usize> + '_ {
        let (x, y) = ((c % self.w) as i32, (c / self.w) as i32);
        NEAR.iter().filter_map(move |&(dx, dy)| {
            let (nx, ny) = (x + dx, y + dy);
            (nx >= 0 && ny >= 0 && (nx as usize) < self.w && (ny as usize) < self.h)
                .then(|| ny as usize * self.w + nx as usize)
        })
    }

    /// One drawing's work under the camera: the sand moved toward the board, a few grains at a time,
    /// then any slope too steep let slide. The cells out of their band are found first, and only they
    /// and the cells they touch are worked (most of the glass is left as it lies). All at once (`begin`
    /// and `work` share it out over frames).
    pub fn draw_toward(&mut self, board: &[f32]) {
        self.begin(board);
        while !self.work() {}
    }

    /// Whether a drawing's work is under way (`work` has more to do).
    pub fn busy(&self) -> bool {
        self.stage != 0
    }

    /// The drawing's work begun: each cell's band from the board, and the cells out of it.
    pub fn begin(&mut self, board: &[f32]) {
        let n = self.w * self.h;
        self.stamp = self.stamp.wrapping_add(1);
        self.next.clear();
        for c in 0..n {
            let t = board[c].clamp(0.0, FULL as f32) as u16;
            let (lo, hi) = band(t);
            self.lo[c] = lo;
            self.hi[c] = hi;
            let g = self.grains[c];
            if g < lo || g > hi {
                self.list(c);
            }
        }
        self.worked = std::mem::take(&mut self.next);
        self.over = self
            .worked
            .iter()
            .any(|&c| self.grains[c as usize] > self.hi[c as usize]);
        self.under = self
            .worked
            .iter()
            .any(|&c| self.grains[c as usize] < self.lo[c as usize]);
        // (with nothing out of its band, only the sweep)
        self.stage = if self.worked.is_empty() { 4 } else { 1 };
    }

    /// The strokes of one kind from (or to) every cell worked.
    fn strokes(&mut self, want: Want) {
        let over = !matches!(want, Want::Spare);
        if (over && !self.over) || (!over && !self.under) {
            return;
        }
        self.nearest(want);
        let worked = std::mem::take(&mut self.worked);
        for &c in &worked {
            self.stroke(c as usize, over);
        }
        self.worked = worked;
    }

    /// The next piece of the drawing's work (a frame's share, two passes over the glass at most); true
    /// once the drawing is done. The long strokes first: sand too deep carried straight to the nearest
    /// place that wants more (so a bank cut away builds the bar across the channel, as the river itself
    /// does), then to the nearest with room for it; sand too thin filled from the nearest place with
    /// some to spare; each twice (a place that took its fill the first time is passed over the second).
    /// Then the hand's small pushes, the slopes it left let slide, and a band of the glass swept.
    pub fn work(&mut self) -> bool {
        match self.stage {
            0 => return true,
            1 => {
                if self.under {
                    self.strokes(Want::Short);
                }
                self.strokes(Want::Room);
            }
            2 => {
                self.strokes(Want::Spare);
                self.strokes(Want::Room);
            }
            3 => {
                self.strokes(Want::Spare);
                self.finish();
            }
            _ => {
                self.sweep();
                self.stage = 0;
                return true;
            }
        }
        self.stage += 1;
        false
    }

    /// The hand sweeping the sand smooth, a band of rows a drawing (all of the glass about once a
    /// second): where the camera can see it, sand a little too deep is brushed to a neighbour a little
    /// too thin, a grain at a time, and what is still too deep or too thin with nothing beside it to
    /// share is brushed to (or sprinkled from) the pile; so the traces an old course leaves within the
    /// hand's band fade over a few seconds, and no grain is made or lost. `board` is the drawing's.
    fn sweep(&mut self) {
        let (w, h) = (self.w, self.h);
        let rows = h.div_ceil(SWEEP_DRAWINGS);
        let y0 = self.swept.wrapping_mul(rows) % h.max(1);
        self.swept = self.swept.wrapping_add(1);
        for y in y0..(y0 + rows).min(h) {
            for x in 0..w {
                let c = y * w + x;
                if self.hi[c] > OPAQUE + 1 && self.lo[c] >= OPAQUE {
                    continue; // deep enough to stop the lamp: the camera can't see it
                }
                let mid = (self.lo[c] as i32 + self.hi[c] as i32) / 2;
                let e = self.grains[c] as i32 - mid;
                let mut shared = false;
                for nb in [c + 1, c + w] {
                    if (nb == c + 1 && x + 1 >= w) || nb >= w * h {
                        continue;
                    }
                    let en = self.grains[nb] as i32 - (self.lo[nb] as i32 + self.hi[nb] as i32) / 2;
                    if e - en >= 2 {
                        self.carry(c, nb, 1);
                        shared = true;
                    } else if en - e >= 2 {
                        self.carry(nb, c, 1);
                        shared = true;
                    }
                }
                if !shared && e.abs() >= 2 && self.rand() < 0.5 {
                    let m = -e.signum();
                    self.grains[c] = (self.grains[c] as i32 + m) as u16;
                    self.pile -= m as i64;
                }
            }
        }
    }

    /// The hand's small pushes at what is still out of its band, then the slides.
    fn finish(&mut self) {
        let mut worked = std::mem::take(&mut self.worked);
        self.stamp = self.stamp.wrapping_add(1);
        self.next.clear();
        for &c in &worked {
            let (g, c) = (self.grains[c as usize], c as usize);
            if g < self.lo[c] || g > self.hi[c] {
                self.list(c);
            }
        }
        for pass in 0..PASSES {
            std::mem::swap(&mut self.todo, &mut self.next);
            self.next.clear();
            self.stamp = self.stamp.wrapping_add(1);
            let todo = std::mem::take(&mut self.todo);
            // (each pass the other way round, so no direction is favoured)
            let it: Box<dyn Iterator<Item = &u32>> = if pass % 2 == 0 {
                Box::new(todo.iter())
            } else {
                Box::new(todo.iter().rev())
            };
            for &c in it {
                self.push(c as usize);
            }
            worked.extend_from_slice(&todo);
            self.todo = todo;
        }
        // the slopes the hand left: what is steeper than sand stands at slides, where it worked
        for &c in &worked {
            self.slide(c as usize);
        }
        worked.clear();
        self.worked = worked;
    }

    /// For every cell, the nearest cell that wants more sand, has room for more, or has some to spare, and
    /// how far it is (in thirds of a cell; two passes over the glass, the chamfer way).
    fn nearest(&mut self, want: Want) {
        const INF: u16 = u16::MAX;
        let (w, h) = (self.w, self.h);
        for c in 0..w * h {
            let ok = match want {
                Want::Short => self.grains[c] + ROOMY <= self.lo[c],
                Want::Room => self.grains[c] + ROOMY <= self.hi[c],
                Want::Spare => self.grains[c] >= self.lo[c] + ROOMY,
            };
            self.far[c] = if ok { 0 } else { INF };
            self.from[c] = c as u32;
        }
        let relax = |far: &mut [u16], from: &mut [u32], c: usize, nb: usize, cost: u16| {
            let d = far[nb].saturating_add(cost);
            if d < far[c] {
                far[c] = d;
                from[c] = from[nb];
            }
        };
        for y in 0..h {
            for x in 0..w {
                let c = y * w + x;
                if x > 0 {
                    relax(&mut self.far, &mut self.from, c, c - 1, 3);
                }
                if y > 0 {
                    relax(&mut self.far, &mut self.from, c, c - w, 3);
                    if x > 0 {
                        relax(&mut self.far, &mut self.from, c, c - w - 1, 4);
                    }
                    if x + 1 < w {
                        relax(&mut self.far, &mut self.from, c, c - w + 1, 4);
                    }
                }
            }
        }
        for y in (0..h).rev() {
            for x in (0..w).rev() {
                let c = y * w + x;
                if x + 1 < w {
                    relax(&mut self.far, &mut self.from, c, c + 1, 3);
                }
                if y + 1 < h {
                    relax(&mut self.far, &mut self.from, c, c + w, 3);
                    if x + 1 < w {
                        relax(&mut self.far, &mut self.from, c, c + w + 1, 4);
                    }
                    if x > 0 {
                        relax(&mut self.far, &mut self.from, c, c + w - 1, 4);
                    }
                }
            }
        }
    }

    /// A stroke of the finger from (or to) the nearest cell that will take it, if it is within reach.
    fn stroke(&mut self, c: usize, over: bool) {
        let g = self.grains[c];
        let need = if over {
            g.saturating_sub(self.hi[c])
        } else {
            self.lo[c].saturating_sub(g)
        };
        if need == 0 || self.far[c] > STROKE * 3 {
            return;
        }
        let o = self.from[c] as usize;
        let m = if over {
            need.min(self.hi[o].saturating_sub(self.grains[o]))
                .min(LOAD)
        } else {
            need.min(self.grains[o].saturating_sub(self.lo[o]))
                .min(LOAD)
        };
        if m == 0 {
            return;
        }
        if over {
            self.carry(c, o, m);
        } else {
            self.carry(o, c, m);
        }
        self.by_hand += m as u32;
    }

    /// The cell's neighbours on the glass, and how many.
    fn near(&self, c: usize) -> ([usize; 8], usize) {
        let mut out = [0; 8];
        let mut k = 0;
        for nb in self.around(c) {
            out[k] = nb;
            k += 1;
        }
        (out, k)
    }

    /// The hand at one cell: too much sand pushed to the neighbour with the most room, too little
    /// drawn from the neighbour with the most to spare (ties broken at random, a grain's chance).
    /// Cells it changed are looked at next push.
    fn push(&mut self, c: usize) {
        let g = self.grains[c] as i32;
        let (lo, hi) = (self.lo[c] as i32, self.hi[c] as i32);
        let over = g > hi;
        if !over && g >= lo {
            return;
        }
        if !self.move_near(c, g, lo, hi, over) && self.rand() < STUCK {
            // nothing beside it to take from or give to (a wide flat of too little or too much): a
            // pinch sprinkled from the pile beside the glass, or a brush of it swept off to the pile
            let m = if over {
                -((g - hi).min(10))
            } else {
                (lo - g).min(10)
            };
            self.grains[c] = (g + m) as u16;
            self.pile -= m as i64;
            self.by_hand += m.unsigned_abs();
        }
    }

    /// The hand's push at one cell to or from a neighbour; false if no neighbour would do.
    fn move_near(&mut self, c: usize, g: i32, lo: i32, hi: i32, over: bool) -> bool {
        // over: room is how far a cell is below its top; under: spare is how far it is above its floor
        let mine = if over { hi - g } else { g - lo };
        let (nbs, k) = self.near(c);
        let mut best = None;
        let mut best_score = i32::MIN;
        for &nb in &nbs[..k] {
            let v = if over {
                self.hi[nb] as i32 - self.grains[nb] as i32
            } else {
                self.grains[nb] as i32 - self.lo[nb] as i32
            };
            if v > mine + 1 {
                let score = v * 4 + (self.rand() * 3.0) as i32;
                if score > best_score {
                    best_score = score;
                    best = Some((nb, v));
                }
            }
        }
        let Some((nb, v)) = best else {
            return false;
        };
        let need = if over { g - hi } else { lo - g };
        let m = ((v - mine) / 2).clamp(1, need.min(REACH as i32)) as u16;
        if over {
            self.carry(c, nb, m);
        } else {
            self.carry(nb, c, m);
        }
        self.by_hand += m as u32;
        self.list(c);
        self.list(nb);
        true
    }

    /// Sand that stands steeper than it can slides to its lowest neighbour, half the excess.
    fn slide(&mut self, c: usize) {
        let g = self.grains[c];
        let mut low = None;
        let mut lowest = g;
        let (nbs, k) = self.near(c);
        for &nb in &nbs[..k] {
            if self.grains[nb] < lowest {
                lowest = self.grains[nb];
                low = Some(nb);
            }
        }
        if let Some(nb) = low {
            let step = g - lowest;
            if step > REPOSE {
                let m = (step - REPOSE).div_ceil(2);
                self.carry(c, nb, m);
            }
        }
    }

    /// Grains moved from one cell to another (as many as are there).
    pub fn carry(&mut self, from: usize, to: usize, k: u16) {
        let k = k.min(self.grains[from]).min(FULL - self.grains[to]);
        self.grains[from] -= k;
        self.grains[to] += k;
    }

    /// A fingertip of radius `r` cells at `at` (cells), moving along `dir` (cells): the sand under it
    /// ploughed out to its rim, most of it ahead and the rest to the sides, as a finger drawn through
    /// sand on glass leaves it.
    pub fn plough(&mut self, at: [f32; 2], dir: [f32; 2], r: f32) {
        let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
        if len < 1e-3 || r < 0.5 {
            return;
        }
        let d = [dir[0] / len, dir[1] / len];
        let (x0, x1) = ((at[0] - r).floor() as i32, (at[0] + r).ceil() as i32);
        let (y0, y1) = ((at[1] - r).floor() as i32, (at[1] + r).ceil() as i32);
        for y in y0.max(0)..=y1.min(self.h as i32 - 1) {
            for x in x0.max(0)..=x1.min(self.w as i32 - 1) {
                let o = [x as f32 + 0.5 - at[0], y as f32 + 0.5 - at[1]];
                let rr = (o[0] * o[0] + o[1] * o[1]).sqrt();
                if rr > r {
                    continue;
                }
                // out to the rim: pushed the way the finger goes, bent out to the side it lies on
                let mut out = [o[0] / r + d[0] * 1.2, o[1] / r + d[1] * 1.2];
                let ol = (out[0] * out[0] + out[1] * out[1]).sqrt().max(1e-3);
                out = [out[0] / ol, out[1] / ol];
                let jitter = self.rand() * 1.5;
                let q = [
                    at[0] + out[0] * (r + 0.6 + jitter),
                    at[1] + out[1] * (r + 0.6 + jitter),
                ];
                let (qx, qy) = (q[0].floor() as i32, q[1].floor() as i32);
                if qx < 0 || qy < 0 || qx >= self.w as i32 || qy >= self.h as i32 {
                    continue;
                }
                let c = y as usize * self.w + x as usize;
                let to = qy as usize * self.w + qx as usize;
                // a fingertip moves most of what it presses, not all (some slips under it)
                let k = (self.grains[c] as f32 * 0.5) as u16;
                self.carry(c, to, k);
                self.by_finger += k as u32;
            }
        }
    }

    /// All the grains, on the glass and in the pile beside it (none are ever made or lost).
    pub fn total(&self) -> i64 {
        self.grains.iter().map(|&g| g as i64).sum::<i64>() + self.pile
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(w: usize, h: usize, v: f32) -> Vec<f32> {
        vec![v; w * h]
    }

    #[test]
    fn grains_are_only_moved() {
        let (w, h) = (60, 40);
        let mut board = flat(w, h, 36.0);
        let mut g = Glass::poured(w, h, &board, 3);
        let before = g.total();
        // a channel down the middle: the hand clears it, the sand heaped on its banks
        for y in 0..h {
            for x in 28..32 {
                board[y * w + x] = 1.0;
            }
        }
        for _ in 0..40 {
            g.draw_toward(&board);
        }
        g.plough([10.0, 20.0], [1.0, 0.0], 3.0);
        g.draw_toward(&board);
        assert_eq!(g.total(), before);
        // cleared to a film
        let mid: u32 = (0..h).map(|y| g.grains[y * w + 30] as u32).sum();
        assert!(mid / (h as u32) <= 3, "channel left {}", mid / h as u32);
        // and the bank beside it heaped above the sand behind it
        let bank: u32 = (0..h).map(|y| g.grains[y * w + 27] as u32).sum::<u32>() / h as u32;
        let back: u32 = (0..h).map(|y| g.grains[y * w + 10] as u32).sum::<u32>() / h as u32;
        assert!(bank > back, "bank {bank} back {back}");
    }

    #[test]
    fn a_channel_given_up_is_filled_from_its_banks() {
        let (w, h) = (60, 40);
        let mut board = flat(w, h, 36.0);
        for y in 0..h {
            for x in 28..32 {
                board[y * w + x] = 1.0;
            }
        }
        let mut g = Glass::poured(w, h, &flat(w, h, 36.0), 5);
        for _ in 0..40 {
            g.draw_toward(&board);
        }
        let flat_board = flat(w, h, 36.0);
        for _ in 0..60 {
            g.draw_toward(&flat_board);
        }
        let mid: u32 = (0..h).map(|y| g.grains[y * w + 30] as u32).sum::<u32>() / h as u32;
        assert!(mid >= OPAQUE as u32, "filled to {mid}");
    }

    #[test]
    fn the_finger_clears_a_furrow() {
        // (half of what it presses: a fingertip, not a blade)
        let (w, h) = (40, 40);
        let board = flat(w, h, 36.0);
        let mut g = Glass::poured(w, h, &board, 9);
        g.plough([20.0, 20.0], [1.0, 0.0], 3.0);
        assert!(
            g.grains[20 * w + 20] <= 18,
            "left {}",
            g.grains[20 * w + 20]
        );
        assert!(g.by_finger > 0);
    }
}
