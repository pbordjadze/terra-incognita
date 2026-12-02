//! The toy's data, built by `tools/toys/skyglow/build.py` (its docstring is the layout): the eye and the
//! camera's heading, the night's sidereal time, the Bright Star Catalogue, Flagstaff's lights and main roads
//! from OpenStreetMap, the ground seen from the eye (`skyglow-land.png`) and the Milky Way (`skyglow-sky.png`).

use serde::Deserialize;
use toy_kit::gpu::textures::{decode, Pixels};
use toy_kit::Ctx;

#[derive(Deserialize, Clone, Debug)]
pub struct View {
    pub lon: f64,
    pub lat: f64,
    pub eye_m: f32,
    pub az0: f32,
    pub az_half: f32,
    pub alt_top: f32,
    pub alt_bottom: f32,
    pub max_km: f32,
}

#[derive(Deserialize, Clone, Debug)]
pub struct SkyMeta {
    pub lst_hours: f64,
    pub lat: f64,
    pub dec_min: f32,
    pub log_lo: f32,
    pub log_hi: f32,
}

/// A light's kind, as the build tool numbers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Street,
    Window,
    Flood,
    Lot,
}

impl Kind {
    fn of(k: f32) -> Kind {
        match k as i32 {
            2 => Kind::Window,
            3 => Kind::Flood,
            4 => Kind::Lot,
            _ => Kind::Street,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    /// metres from the eye: x east, y north, z up
    pub at: [f32; 3],
    pub kind: Kind,
    pub group: usize,
    /// no ground stands between the eye and it
    pub seen: bool,
}

#[derive(Deserialize)]
struct Doc {
    view: View,
    sky: SkyMeta,
    stars: Vec<[f32; 4]>,
    lamps: Vec<[f32; 6]>,
    groups: Vec<[f32; 4]>,
    roads: Vec<Vec<[f32; 4]>>,
}

pub struct Data {
    pub view: View,
    pub sky: SkyMeta,
    /// RA, Dec (degrees), V, B-V
    pub stars: Vec<[f32; 4]>,
    pub lamps: Vec<Lamp>,
    /// each group's centre (m from the eye)
    pub groups: Vec<[f32; 3]>,
    /// x, y, z (m from the eye) and whether the eye sees the road there (1) or ground hides it (0)
    pub roads: Vec<Vec<[f32; 4]>>,
}

/// The sky pass's pictures, decoded off the frame (`Toy::new` starts it in a `Later`; decoding both PNGs took
/// about 85 ms of an opening that the kit holds to 150): the ground seen from the eye and the Milky Way, with
/// the frames they are drawn in.
pub struct Pictures {
    pub view: View,
    pub sky: SkyMeta,
    pub land: Pixels,
    pub milky_way: Pixels,
}

impl Pictures {
    /// The PNGs' bytes, read at once (a missing file fails the opening, as before).
    pub fn read(ctx: &Ctx) -> anyhow::Result<[Vec<u8>; 2]> {
        Ok([
            ctx.assets.read("skyglow-land.png")?,
            ctx.assets.read("skyglow-sky.png")?,
        ])
    }

    /// Decoded (a bundled picture that won't decode is a broken build: a black picture of a texel, logged,
    /// rather than an abort on the thread).
    pub fn decode(view: View, sky: SkyMeta, [land, milky]: [Vec<u8>; 2]) -> Pictures {
        let px = |b: &[u8], name: &str| {
            decode(b, 4).unwrap_or_else(|e| {
                toy_kit::log(&format!("skyglow: {name} won't decode: {e:#}"));
                Pixels {
                    width: 1,
                    height: 1,
                    channels: 4,
                    data: vec![0; 4],
                }
            })
        };
        Pictures {
            view,
            sky,
            land: px(&land, "skyglow-land.png"),
            milky_way: px(&milky, "skyglow-sky.png"),
        }
    }
}

impl Data {
    pub fn load(ctx: &Ctx) -> anyhow::Result<Data> {
        let doc: Doc = serde_json::from_slice(&ctx.assets.read("skyglow.json")?)?;
        let n = doc.groups.len();
        let lamps = doc
            .lamps
            .iter()
            .filter(|l| (l[4] as usize) < n)
            .map(|l| Lamp {
                at: [l[0], l[1], l[2]],
                kind: Kind::of(l[3]),
                group: l[4] as usize,
                seen: l[5] > 0.5,
            })
            .collect();
        Ok(Data {
            view: doc.view,
            sky: doc.sky,
            stars: doc.stars,
            lamps,
            groups: doc.groups.iter().map(|g| [g[0], g[1], g[2]]).collect(),
            roads: doc.roads.into_iter().filter(|r| r.len() >= 2).collect(),
        })
    }
}
