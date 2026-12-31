//! Where the world falls on the blackboard: the sound seen from high on the mainland's hillside, looking
//! across to Kvaløya, in a gentle perspective (the far shore two thirds the size of the near). The sound's
//! water fills the middle of the board, the mainland's shore and the herd the bottom, Kvaløya's hills the
//! top. Pixels from the top left.

/// The camera's distance to the mainland's water line, and its height, in the world's metres.
const BACK: f64 = 520.0;

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub size: [f64; 2],
    pub ppp: f64,
    /// the near water line's height on the board, and the far one's (shares of the height)
    k: f64,
    horizon: f64,
    kx: f64,
    /// the world's x at the middle of the board
    pub mid: f64,
}

impl View {
    pub fn new(size: [f64; 2], ppp: f64) -> View {
        let (w, h) = (size[0].max(1.0), size[1].max(1.0));
        let (near, far) = (0.82 * h, 0.30 * h);
        let k = (near - far) / (1.0 / BACK - 1.0 / (BACK + crate::water::SOUND));
        let horizon = near - k / BACK;
        // across: about 330 m of the near shore on a phone held upright, more on a wide screen
        let kx = (w / 330.0 * BACK)
            .min(h * 1.4 / 330.0 * BACK)
            .max(w / 1600.0 * BACK);
        View {
            size: [w, h],
            ppp,
            k,
            horizon,
            kx,
            mid: 0.0,
        }
    }

    fn depth(&self, y: f64) -> f64 {
        (BACK + y).max(BACK * 0.35)
    }

    /// The board's point (px) for the world's ground point `p` (m).
    pub fn px(&self, p: [f64; 2]) -> [f64; 2] {
        let d = self.depth(p[1]);
        [
            self.size[0] * 0.5 + (p[0] - self.mid) * self.kx / d,
            self.horizon + self.k / d,
        ]
    }

    /// The world's ground point under the board's point `q` (px).
    pub fn world(&self, q: [f64; 2]) -> [f64; 2] {
        let below = (q[1] - self.horizon).max(1e-3);
        let d = (self.k / below).clamp(BACK * 0.35, BACK * 8.0);
        [
            self.mid + (q[0] - self.size[0] * 0.5) * d / self.kx,
            d - BACK,
        ]
    }

    /// Pixels a world metre across, at depth `y` (for a figure's size).
    pub fn scale(&self, y: f64) -> f64 {
        self.kx / self.depth(y)
    }

    /// The world's x at the board's left and right edges, at depth `y`, with a margin (m).
    pub fn span(&self, y: f64, margin: f64) -> [f64; 2] {
        let half = self.size[0] * 0.5 / self.scale(y);
        [self.mid - half - margin, self.mid + half + margin]
    }

    /// A drawn line's width (px) for a chalk stroke of `pt` points.
    pub fn line(&self, pt: f64) -> f32 {
        (pt * self.ppp) as f32
    }
}
