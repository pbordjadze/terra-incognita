//! What the phone feels (`Ctx::sensors`): gravity, the magnetic field, the compass heading.

/// What the phone feels, in the device's own frame held upright (portrait): x to the screen's right, y
/// to its top, z out of the glass toward the reader (iOS's Core Motion frame). Each is None where the
/// device or the shell has no such sense (a desktop browser, the headless check unless a plan gives it), so
/// a toy that reads one has a way to work without it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sensors {
    /// Which way is down, in g (a unit vector at rest): flat on a table face up, [0, 0, -1].
    pub gravity: Option<[f64; 3]>,
    /// The magnetic field through the phone, in microtesla, the phone's own magnetism calibrated out
    /// (the Earth's is 25 to 65 µT; a fridge magnet held near is hundreds or thousands).
    pub field: Option<[f64; 3]>,
    /// Where the top of the phone points, in degrees clockwise from magnetic north (the browser's compass,
    /// where it gives no field).
    pub heading: Option<f64>,
}

impl Sensors {
    /// Which way the screen leans, in screen points' directions (x right, y down the screen), from 0 flat to
    /// 1 on edge: where water on the glass would run. None without gravity.
    pub fn downhill(&self) -> Option<[f64; 2]> {
        self.gravity.map(|g| [g[0], -g[1]])
    }

    /// The field across the glass, in µT, as screen directions (x right, y down the screen): what a compass
    /// needle lying on the screen would follow. From the field, or else the heading as the Earth's
    /// horizontal field (about 20 µT) for a phone held flat. None with neither.
    pub fn field_on_screen(&self) -> Option<[f64; 2]> {
        if let Some(b) = self.field {
            return Some([b[0], -b[1]]);
        }
        self.heading.map(|h| {
            // north is `h` degrees anticlockwise from the phone's top, seen from above
            let a = h.to_radians();
            [-20.0 * a.sin(), -20.0 * a.cos()]
        })
    }
}
