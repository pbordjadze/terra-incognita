//! The batik the cut-outs move over, as in *Shiku's Song* (Moses Wanjuki and Tony Sankale, UNESCO's
//! Africa Animated, Nairobi, 2004: "cut-out techniques on a batik background"). A batik is dyed bath by
//! bath: what is waxed before a bath keeps the colour it had, so the palest parts were waxed first and
//! the darkest never; the wax cracks as the cloth is handled and the next dye runs into the cracks; the
//! greens are brushed on (SOURCES.md). So the scene (`scene.wgsl`) says only which bath each point was
//! last let into, the cloth's threads read it (`Film`'s cells, one a thread), and `cloth.wgsl` dyes them.
//! The cloth is dyed again only a few times a second, as the storm's cloud grows and moves: a new cloth
//! laid under the camera.

use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::film::Film;

/// Threads across the screen's short side.
pub const THREADS: f32 = 330.0;
/// Cloths a second.
pub const CLOTHS_HZ: f64 = 6.0;

pub struct Cloth {
    pub film: Film,
    scene: Backdrop,
}

impl Cloth {
    pub fn new(gpu: &toy_kit::Gpu, size: [u32; 2]) -> Cloth {
        Cloth {
            film: Film::new(
                gpu,
                "hail-cloth",
                include_str!("cloth.wgsl"),
                THREADS,
                CLOTHS_HZ,
                size,
            ),
            scene: Backdrop::new(gpu, "hail-scene", include_str!("scene.wgsl")),
        }
    }

    /// (one pipeline a warming slice: in a browser each is made at its first poll)
    pub fn ready(&mut self) -> bool {
        self.film.ready() && self.scene.ready()
    }

    /// Dyes a new cloth if one is due (the storm's core across, its strength 0..1, the cloud's top, the
    /// picture's half width, km, how far its billows have risen, km) and shows the cloth into `target`.
    pub fn draw(
        &mut self,
        gpu: &toy_kit::Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: [u32; 2],
        t: f64,
        storm: [f32; 5],
    ) {
        self.film.resize(gpu, size);
        if let Some(d) = self.film.due(t) {
            let params = BackdropParams {
                time: 0.0,
                scale: 1.0,
                center: [0.0, 0.0],
                p: [
                    storm[0], storm[1], storm[2], storm[3], storm[4], 0.0, 0.0, 0.0,
                ],
            };
            let scene = self.film.scene.clone();
            self.scene.render(gpu, enc, &scene, size, &params);
            self.film.read(gpu, enc, d, [0.37, 0.0, 0.0, 0.0]);
        }
        self.film.film(enc, target);
    }
}
