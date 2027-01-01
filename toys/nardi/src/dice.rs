//! The dice: two small cubes thrown into the open box. A flick sends them across the middle tumbling: each
//! bounce off the box's floor and walls is a knock the sound hears, every quarter turn shows another face,
//! and they come to rest on the throw's numbers (chosen as they leave the hand, so the toy can start to
//! think while they roll). Seen from above, in sheet points.

/// What a die hit, for the sound: the floor (from a height) or a wall, or the other die, how hard (pt/s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Knock {
    Floor { speed: f32, x: f32 },
    Wall { speed: f32, x: f32 },
    Die { speed: f32, x: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Die {
    pub at: [f64; 2],
    pub vel: [f64; 2],
    /// turned on the table (radians) and turning
    pub angle: f64,
    pub spin: f64,
    /// height above the floor (pt) and rising
    pub z: f64,
    pub vz: f64,
    /// the face showing now, and the one it will land on
    pub face: u8,
    pub value: u8,
    /// tumbling: how far it has rolled since its last face (pt)
    pub roll: f64,
    pub moving: bool,
    /// spent: its number has been played (drawn dimmer, turned aside)
    pub used: bool,
}

impl Die {
    pub fn at_rest(at: [f64; 2], value: u8, angle: f64) -> Die {
        Die {
            at,
            vel: [0.0; 2],
            angle,
            spin: 0.0,
            z: 0.0,
            vz: 0.0,
            face: value,
            value,
            roll: 0.0,
            moving: false,
            used: false,
        }
    }

    /// Thrown from where it is with `vel` (pt/s), to land on `value`.
    pub fn throw(&mut self, vel: [f64; 2], value: u8, spin: f64) {
        let speed = vel[0].hypot(vel[1]).clamp(1.0, 4000.0);
        let k = speed / vel[0].hypot(vel[1]).max(1e-6);
        self.vel = [vel[0] * k, vel[1] * k];
        self.spin = spin;
        self.vz = 90.0 + speed * 0.12;
        self.z = 4.0;
        self.value = value;
        self.moving = true;
        self.used = false;
    }
}

/// Moves the dice on by `dt` within `rect` (left, top, right, bottom, sheet points), the dice `size` across;
/// the knocks heard. `pick` turns the faces while they tumble.
pub fn run(
    dice: &mut [Die],
    rect: [f64; 4],
    size: f64,
    dt: f64,
    pick: &mut impl FnMut() -> u8,
    knocks: &mut Vec<Knock>,
) {
    // in steps of at most 1/240 s, so a slow frame bounces as a fast one does
    let dt = dt.clamp(0.0, 0.1);
    let n = (dt * 240.0).ceil().max(1.0) as usize;
    for _ in 0..n {
        run_step(dice, rect, size, dt / n as f64, pick, knocks);
    }
}

fn run_step(
    dice: &mut [Die],
    rect: [f64; 4],
    size: f64,
    dt: f64,
    pick: &mut impl FnMut() -> u8,
    knocks: &mut Vec<Knock>,
) {
    for d in dice.iter_mut().filter(|d| d.moving) {
        fly(d, dt, pick, knocks);
        walls(d, rect, size * 0.5, knocks);
        tumble(d, size, dt, pick);
    }
    if let [a, b, ..] = dice {
        collide(a, b, size, knocks);
    }
}

/// In the air it flies; on the floor it slides to a stop. A landing from a height is a knock.
fn fly(d: &mut Die, dt: f64, pick: &mut impl FnMut() -> u8, knocks: &mut Vec<Knock>) {
    d.vz -= 1400.0 * dt;
    d.z += d.vz * dt;
    if d.z <= 0.0 {
        d.z = 0.0;
        if d.vz < -40.0 {
            knocks.push(Knock::Floor {
                speed: (-d.vz) as f32,
                x: d.at[0] as f32,
            });
            d.vz = -d.vz * 0.38;
            // (too small a rebound to leave the floor again)
            if d.vz < 60.0 {
                d.vz = 0.0;
            }
            // a bounce turns it and takes some of its way
            d.spin += (pick() as f64 - 3.5) * 1.6;
            d.vel = [d.vel[0] * 0.82, d.vel[1] * 0.82];
        } else {
            d.vz = 0.0;
        }
    }
    let on_floor = d.z <= 0.0;
    let k = (-(if on_floor { 5.5 } else { 0.4 }) * dt).exp();
    d.vel = [d.vel[0] * k, d.vel[1] * k];
    d.spin *= (-(if on_floor { 6.0 } else { 0.5 }) * dt).exp();
    d.at[0] += d.vel[0] * dt;
    d.at[1] += d.vel[1] * dt;
    d.angle += d.spin * dt;
}

/// The box's walls turn it back.
fn walls(d: &mut Die, rect: [f64; 4], half: f64, knocks: &mut Vec<Knock>) {
    for ax in 0..2 {
        let (lo, hi) = (rect[ax] + half, rect[ax + 2] - half);
        if d.at[ax] < lo || d.at[ax] > hi {
            d.at[ax] = d.at[ax].clamp(lo, hi.max(lo));
            if d.vel[ax].abs() > 30.0 {
                knocks.push(Knock::Wall {
                    speed: d.vel[ax].abs() as f32,
                    x: d.at[0] as f32,
                });
            }
            d.vel[ax] = -d.vel[ax] * 0.55;
            d.spin += d.vel[1 - ax] * 0.01;
        }
    }
}

/// Sliding on the floor it rolls over, a new face each its own width; it stops on its number.
fn tumble(d: &mut Die, size: f64, dt: f64, pick: &mut impl FnMut() -> u8) {
    let on_floor = d.z <= 0.0;
    let speed = d.vel[0].hypot(d.vel[1]);
    if on_floor || d.z < size * 0.5 {
        d.roll += speed * dt;
        if d.roll > size * 0.9 && speed > 60.0 {
            d.roll = 0.0;
            let mut f = pick();
            if f == d.face {
                f = f % 6 + 1;
            }
            d.face = f;
        }
    }
    if on_floor && speed < 18.0 && d.spin.abs() < 1.5 && d.vz == 0.0 {
        d.moving = false;
        d.vel = [0.0; 2];
        d.spin = 0.0;
        d.face = d.value;
    }
    // the last face it shows before it stops is its number
    if on_floor && speed < 110.0 {
        d.face = d.value;
    }
}

/// The two dice knock each other.
fn collide(a: &mut Die, b: &mut Die, size: f64, knocks: &mut Vec<Knock>) {
    let dx = [b.at[0] - a.at[0], b.at[1] - a.at[1]];
    let dist = dx[0].hypot(dx[1]);
    if dist >= size * 1.05 || dist <= 1e-6 || !(a.moving || b.moving) {
        return;
    }
    let n = [dx[0] / dist, dx[1] / dist];
    let push = (size * 1.05 - dist) * 0.5;
    a.at = [a.at[0] - n[0] * push, a.at[1] - n[1] * push];
    b.at = [b.at[0] + n[0] * push, b.at[1] + n[1] * push];
    let rel = (b.vel[0] - a.vel[0]) * n[0] + (b.vel[1] - a.vel[1]) * n[1];
    if rel >= 0.0 {
        return;
    }
    let j = -rel * 0.8;
    a.vel = [a.vel[0] - n[0] * j, a.vel[1] - n[1] * j];
    b.vel = [b.vel[0] + n[0] * j, b.vel[1] + n[1] * j];
    if j > 25.0 {
        knocks.push(Knock::Die {
            speed: j as f32,
            x: ((a.at[0] + b.at[0]) * 0.5) as f32,
        });
    }
    for d in [a, b] {
        if !d.moving && j > 40.0 {
            d.moving = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thrown_dice_stop_on_their_numbers_inside_the_box() {
        let rect = [0.0, 0.0, 300.0, 400.0];
        let mut dice = vec![
            Die::at_rest([100.0, 350.0], 1, 0.0),
            Die::at_rest([140.0, 350.0], 1, 0.0),
        ];
        dice[0].throw([200.0, -900.0], 6, 3.0);
        dice[1].throw([-150.0, -1100.0], 5, -4.0);
        let mut n = 7u8;
        let mut pick = || {
            n = n % 6 + 1;
            n
        };
        let mut knocks = Vec::new();
        let mut stopped = 0;
        for f in 0..600 {
            run(&mut dice, rect, 24.0, 1.0 / 60.0, &mut pick, &mut knocks);
            if stopped == 0 && dice.iter().all(|d| !d.moving) {
                stopped = f;
            }
        }
        // they settle in about a second and a half, as thrown dice do
        assert!(
            stopped > 30 && stopped < 110,
            "stopped after {stopped} frames"
        );
        assert!(dice.iter().all(|d| !d.moving));
        assert_eq!([dice[0].face, dice[1].face], [6, 5]);
        for d in &dice {
            assert!(d.at[0] >= 12.0 && d.at[0] <= 288.0 && d.at[1] >= 12.0 && d.at[1] <= 388.0);
        }
        assert!(knocks.iter().any(|k| matches!(k, Knock::Floor { .. })));
    }
}
