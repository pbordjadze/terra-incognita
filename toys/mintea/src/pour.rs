//! The pour itself, in centimetres and seconds: the stream that leaves the teapot's spout, falls, thins and
//! (poured too high and too thin) breaks into beads; what it does when it reaches the glass (draws air in,
//! which rises as foam, the "turban"); and the glass that fills. The numbers are SOURCES.md's.
//!
//! The frame: x across the screen (right), y up, both from the middle of the glass's mouth.

/// Gravity, cm/s².
pub const G: f32 = 981.0;
/// The lowest and highest the spout is held above the glass's rim (cm): the brief's guide, "up to 20
/// inches", and a little more for a show-off.
pub const H_MIN: f32 = 4.0;
pub const H_MAX: f32 = 60.0;
/// The most a teapot's spout pours (ml/s), tipped right over.
pub const Q_MAX: f32 = 45.0;
/// The tip below which nothing reaches the spout (of 1, tipped right over).
pub const TIP_DRY: f32 = 0.12;
/// The glass, inside (cm): its mouth's and its foot's radius, and its depth.
pub const R_TOP: f32 = 3.0;
pub const R_FOOT: f32 = 2.3;
pub const DEPTH: f32 = 8.5;
/// The speed (m/s) the stream must hit the tea at to carry air down with it: about a metre a second,
/// the low end of the measured onsets (SOURCES.md), for a rough stream like a teapot's.
const U_AIR: f32 = 1.0;
/// Foam made (ml) for each ml poured and each unit of U^(3/2) past the onset: drawn so a glass poured
/// from 40 cm wears a head of about 2 cm.
const FOAM_K: f32 = 0.095;
/// How long the air drawn down takes to rise into the head (s), and how slowly the head lets go (s).
const RISE: f32 = 0.7;
const HEAD_LIFE: f32 = 90.0;
/// How long the hand takes to follow a change in the stream's throw (s): a steady pour lands where it
/// is aimed, a sudden tip throws it past.
const HAND_LAG: f32 = 0.55;
/// The most drops in the air at once (a pointer storm can't grow them).
pub const DROPS: usize = 48;
/// The most stains a round leaves on the tray.
pub const STAINS: usize = 40;

/// The glass's volume (ml) filled to `y` cm above its inside foot.
pub fn volume(y: f32) -> f32 {
    let y = y.clamp(0.0, DEPTH);
    let k = (R_TOP - R_FOOT) / DEPTH;
    std::f32::consts::PI * (R_FOOT * R_FOOT * y + R_FOOT * k * y * y + k * k * y * y * y / 3.0)
}

/// What the glass holds when full to the rim (ml).
pub fn capacity() -> f32 {
    volume(DEPTH)
}

/// The height (cm above the inside foot) that `ml` fills the glass to.
pub fn level(ml: f32) -> f32 {
    if ml.is_nan() || ml <= 0.0 {
        return 0.0;
    }
    let (mut lo, mut hi) = (0.0f32, DEPTH);
    if ml >= capacity() {
        return DEPTH;
    }
    for _ in 0..24 {
        let mid = 0.5 * (lo + hi);
        if volume(mid) < ml {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// The inside radius at `y` above the foot.
pub fn radius(y: f32) -> f32 {
    R_FOOT + (R_TOP - R_FOOT) * (y / DEPTH).clamp(0.0, 1.0)
}

/// How fast a tip pours (ml/s).
pub fn flow(tip: f32) -> f32 {
    let k = ((tip - TIP_DRY) / (1.0 - TIP_DRY)).clamp(0.0, 1.0);
    Q_MAX * k.powf(1.3)
}

/// The stream as it leaves the spout for a flow: its speed (cm/s), its angle below the horizontal and
/// its width (cm). A fuller spout pours faster and steeper.
pub fn exit(q: f32) -> (f32, f32, f32) {
    let k = (q / Q_MAX).clamp(0.0, 1.0);
    let v = 25.0 + 25.0 * k;
    let angle = 0.75 + 0.35 * k;
    let area = q.max(0.0) / v;
    (v, angle, (4.0 * area / std::f32::consts::PI).sqrt())
}

/// Where a stream poured at `q` from `h` cm above the rim is after falling `drop` cm: (seconds, how far
/// across from the spout, speed).
pub fn fall(q: f32, drop: f32) -> (f32, f32, f32) {
    let (v, a, _) = exit(q);
    let (vx, vy) = (v * a.cos(), v * a.sin());
    let d = drop.max(0.0);
    // d = vy t + g t²/2
    let t = (-vy + (vy * vy + 2.0 * G * d).sqrt()) / G;
    let speed = (vx * vx + (vy + G * t) * (vy + G * t)).sqrt();
    (t, vx * t, speed)
}

/// How far the stream can fall before it breaks into beads (cm): a thin stream breaks sooner than a
/// thick one (Plateau and Rayleigh). Drawn: 20 cm for a trickle, 0.9 cm more for each ml/s, so a
/// good steady pour holds together from a forearm's height and a thin one from high does not.
pub fn breaks_at(q: f32) -> f32 {
    20.0 + 0.9 * q.max(0.0)
}

/// The fraction of a normal spread that lies between -1 and 1 standard units (`erf`'s approximation,
/// Abramowitz and Stegun 7.1.26), for the beads that land in the mouth.
fn erf(x: f32) -> f32 {
    let s = x.signum();
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.327_591_1 * x);
    let y = 1.0
        - (((((1.061_405_4 * t - 1.453_152) * t) + 1.421_413_7) * t - 0.284_496_74) * t
            + 0.254_829_6)
            * t
            * (-x * x).exp();
    s * y
}

/// A drop in the air (cm, cm/s), thrown off the stream or out of the glass.
#[derive(Clone, Copy, Debug, Default)]
pub struct Drop {
    pub p: [f32; 2],
    pub v: [f32; 2],
    pub age: f32,
}

/// A stain a drop left on the tray: across (cm from the glass) and how far back on the tray (0 front .. 1).
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Stain {
    pub x: f32,
    pub back: f32,
    pub r: f32,
}

/// One glass of tea.
#[derive(Clone, Debug, Default)]
pub struct Glass {
    /// ml of tea, of foam in the head, and of air drawn down still rising through it.
    pub tea: f32,
    pub foam: f32,
    pub rising: f32,
    /// ml that missed it or splashed out this round.
    pub spilled: f32,
    /// Whose it is (None: the host's own, poured back into the pot).
    pub player: Option<usize>,
}

impl Glass {
    pub fn new(player: Option<usize>) -> Glass {
        Glass {
            player,
            ..Default::default()
        }
    }
    /// The tea's surface and the head's top (cm above the inside foot).
    pub fn surface(&self) -> f32 {
        level(self.tea)
    }
    pub fn head_top(&self) -> f32 {
        level(self.tea + self.foam)
    }
    /// The head's thickness (cm).
    pub fn head(&self) -> f32 {
        (self.head_top() - self.surface()).max(0.0)
    }
    /// How full of tea (0..1).
    pub fn full(&self) -> f32 {
        (self.tea / capacity()).clamp(0.0, 1.0)
    }
}

/// The rules that can be switched off.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    pub air: bool,
    pub beads: bool,
}

/// The stream and what it does to the glass under it.
#[derive(Clone, Debug, Default)]
pub struct Pour {
    /// The pot's tip (0 level .. 1 right over) and the spout's height above the rim (cm), as the hand
    /// holds them now.
    pub tip: f32,
    pub height: f32,
    /// ml/s leaving the spout, and the flow the hand has settled to aim by.
    pub q: f32,
    pub q_aimed: f32,
    /// Where the stream reaches the rim's height, across from the mouth's middle (cm), and how far it
    /// spreads there once broken (cm, one standard spread).
    pub lands: f32,
    pub spread: f32,
    /// The speed the stream hits at (m/s), how far down it broke (cm; past the fall when whole), and the
    /// fraction of it reaching the glass.
    pub hits: f32,
    pub broken_at: f32,
    pub inside: f32,
    /// Foam being made now (ml/s), and spill now (ml/s).
    pub foaming: f32,
    pub spilling: f32,
    pub drops: Vec<Drop>,
    pub stains: Vec<Stain>,
    /// Drops thrown since the start (a counter the sound reads), and a running seed.
    pub thrown: u32,
    seed: u32,
}

impl Pour {
    pub fn new(seed: u32) -> Pour {
        Pour {
            height: 12.0,
            drops: Vec::with_capacity(DROPS),
            stains: Vec::with_capacity(STAINS),
            seed: seed | 1,
            ..Default::default()
        }
    }

    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    /// How far the stream falls from the spout to the glass's surface (cm).
    pub fn drop_to(&self, g: &Glass) -> f32 {
        self.height + DEPTH - g.surface().max(0.4)
    }

    /// Where the spout is across from the mouth's middle (cm): the hand holds it back by the throw it
    /// expects for the flow it has settled to, so a steady stream lands in the middle.
    pub fn spout_x(&self) -> f32 {
        -fall(self.q_aimed.max(8.0), self.height).1
    }

    /// One step: the hand's tip and height (already eased), into `g`.
    pub fn step(&mut self, dt: f32, g: &mut Glass, rules: Rules) {
        self.q = flow(self.tip);
        // the hand settles to the flow it pours, a little behind
        let k = 1.0 - (-dt / HAND_LAG).exp();
        if self.q > 0.5 {
            self.q_aimed += (self.q - self.q_aimed) * k;
        }
        let (_, at_rim, _) = fall(self.q.max(0.01), self.height);
        self.lands = self.spout_x() + at_rim;
        let drop = self.drop_to(g);
        let (_, _, speed) = fall(self.q.max(0.01), drop);
        self.hits = speed / 100.0;
        let breaks = breaks_at(self.q);
        let broken = rules.beads && self.q > 0.5 && drop > breaks;
        self.broken_at = if broken { breaks } else { drop + 1.0 };
        self.spread = if broken { 0.16 * (drop - breaks) } else { 0.0 };
        // what lands in the mouth: the whole stream if it lands within it, beads by their spread
        let r = R_TOP - 0.25;
        self.inside = if self.q <= 0.0 {
            0.0
        } else if broken {
            let s = self.spread.max(0.05) * std::f32::consts::SQRT_2;
            0.5 * (erf((r - self.lands) / s) - erf((-r - self.lands) / s))
        } else if self.lands.abs() < r {
            1.0
        } else {
            0.0
        };
        let into = self.q * self.inside;
        // beads striking the tea hard throw some of it back out
        let spatter = if broken {
            (0.22 * (self.hits - 2.6)).clamp(0.0, 0.3)
        } else {
            0.0
        };
        let kept = into * (1.0 - spatter);
        self.spilling = self.q - kept;
        g.spilled += self.spilling * dt;
        // the air carried down by the plunging stream (Sene's U^(3/2)), once there is tea to plunge into
        // beads fall apart before they strike: they ring the tea with splashes but carry little air
        // down, the whole stream's air film gone (the further they scatter, the less)
        let whole = (-self.spread / 0.6).exp();
        self.foaming = if rules.air && g.tea > 4.0 {
            FOAM_K * kept * whole * (self.hits.powf(1.5) - U_AIR.powf(1.5)).max(0.0)
        } else {
            0.0
        };
        g.tea += kept * dt;
        g.rising += self.foaming * dt;
        let up = g.rising * (dt / RISE).min(1.0);
        g.rising -= up;
        g.foam += up;
        g.foam *= (-dt / HEAD_LIFE).exp();
        if !rules.air {
            // with no air drawn down, what head there was settles in seconds
            g.foam *= (-dt / 2.5).exp();
        }
        // a glass poured past its rim: the head runs over first, then the tea
        let cap = capacity();
        if g.tea + g.foam > cap {
            let over = g.tea + g.foam - cap;
            let foam_out = over.min(g.foam);
            g.foam -= foam_out;
            g.spilled += foam_out * 0.3;
            if g.tea > cap {
                g.spilled += g.tea - cap;
                g.tea = cap;
            }
        }
        self.fly(dt, broken, spatter * into);
    }

    /// The drops: thrown off by beads that miss and by spatter, falling to the tray and staining it.
    fn fly(&mut self, dt: f32, broken: bool, spatter: f32) {
        let miss = self.q * (1.0 - self.inside);
        let rate = if self.q > 0.0 {
            miss * 0.9 + spatter * 1.4
        } else {
            0.0
        };
        if rate > 0.0 && self.drops.len() < DROPS && self.rand() < rate * dt {
            let (x, y, vx, vy) = if self.inside > 0.5 || !broken && spatter > 0.0 {
                // thrown up out of the glass
                let side = if self.rand() < 0.5 { -1.0 } else { 1.0 };
                (
                    side * R_TOP * 0.8,
                    0.5,
                    side * (20.0 + 40.0 * self.rand()),
                    60.0 + 60.0 * self.rand(),
                )
            } else {
                let j = (self.rand() - 0.5) * 2.0 * self.spread.max(0.5);
                (self.lands + j, 0.0, j * 2.0, -150.0)
            };
            self.drops.push(Drop {
                p: [x, y],
                v: [vx, vy],
                age: 0.0,
            });
            self.thrown = self.thrown.wrapping_add(1);
        }
        let floor = -DEPTH - 1.2;
        let mut i = 0;
        while i < self.drops.len() {
            let d = &mut self.drops[i];
            d.v[1] -= G * dt;
            d.p[0] += d.v[0] * dt;
            d.p[1] += d.v[1] * dt;
            d.age += dt;
            let landed = d.p[1] < floor || d.age > 2.0 || !d.p[0].is_finite();
            if landed {
                let x = d.p[0];
                self.drops.swap_remove(i);
                if self.stains.len() < STAINS && x.is_finite() {
                    let back = self.rand();
                    let r = 0.25 + 0.35 * self.rand();
                    self.stains.push(Stain { x, back, r });
                }
            } else {
                i += 1;
            }
        }
    }

    /// A new glass under the spout: the drops and stains of the last are gone with it.
    pub fn clear(&mut self) {
        self.drops.clear();
        self.stains.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ON: Rules = Rules {
        air: true,
        beads: true,
    };

    fn pour(height: f32, tip: f32, secs: f32) -> Glass {
        let mut p = Pour::new(7);
        let mut g = Glass::new(Some(0));
        p.height = height;
        p.tip = tip;
        p.q_aimed = flow(tip);
        for _ in 0..(secs * 60.0) as usize {
            p.step(1.0 / 60.0, &mut g, ON);
        }
        g
    }

    #[test]
    fn the_level_inverts_the_volume() {
        for ml in [5.0, 50.0, 120.0] {
            assert!((volume(level(ml)) - ml).abs() < 0.05);
        }
        assert!(capacity() > 150.0 && capacity() < 220.0);
    }

    #[test]
    fn higher_raises_more_foam_until_it_breaks() {
        let low = pour(8.0, 0.7, 4.0);
        let high = pour(38.0, 0.7, 4.0);
        assert!(
            high.head() > low.head() * 2.0,
            "{} {}",
            high.head(),
            low.head()
        );
        assert!(high.head() > 1.0);
        // a thin stream from very high breaks into beads and spills
        let thin = pour(58.0, 0.35, 6.0);
        assert!(thin.spilled > 5.0, "{}", thin.spilled);
    }

    #[test]
    fn nothing_poured_is_nothing() {
        let g = pour(40.0, 0.0, 5.0);
        assert_eq!(g.tea, 0.0);
        assert_eq!(g.foam, 0.0);
    }
}
