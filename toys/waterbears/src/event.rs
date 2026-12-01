//! What happens in the moss that the piano answers (sound.rs): each step a bear takes, a cell pierced and
//! sucked, a bear curling into its tun or waking, a drop landing, a rotifer swallowed. `x` is where across
//! the screen (0 left .. 1 right); `voice` is the animal's own place in the scale.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A foot set down: which pair (0 the front), which side; `big` for the large predator.
    Step {
        x: f32,
        voice: u8,
        pair: u8,
        side: u8,
        big: bool,
    },
    /// The stylets go into a cell.
    Pierce { x: f32, voice: u8 },
    /// One pump of the pharynx, sucking; `left` is what the cell still holds (0..1).
    Pump { x: f32, voice: u8, left: f32 },
    /// The film is gone and a bear pulls in its legs and head.
    Curl { x: f32, voice: u8 },
    /// Water reaches a tun and it begins to swell.
    Swell { x: f32, voice: u8 },
    /// The legs come out again.
    Wake { x: f32, voice: u8 },
    /// Dried without a tun (the switch off): it dies.
    Die { x: f32, voice: u8 },
    /// A finger nudges it.
    Nudge { x: f32, voice: u8 },
    /// It slips out of its old cuticle; `eggs` laid with it.
    Moult { x: f32, voice: u8, eggs: u8 },
    /// An egg hatches.
    Hatch { x: f32 },
    /// A drop lands (`size` 0..1).
    Drop { x: f32, size: f32 },
    /// The predator swallows a rotifer whole.
    Swallow { x: f32 },
    /// A rotifer puts out its wheels (`on`) or pulls them in.
    Wheels { x: f32, on: bool },
    /// A nematode lashes (nudged or waking).
    Lash { x: f32 },
}
