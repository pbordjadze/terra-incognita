//! Mosquito Bay (a working title): Puerto Mosquito on Vieques, Puerto Rico, at night. The bay is thick with
//! dinoflagellates that flash blue when the water around them is stirred (`bay.rs`), so a finger drawn
//! through it paints with light, fish streak where they swim and dart from the finger, and a shake brings a
//! shower whose every drop sparks. Each flash spends a cell's light, which comes back slowly; and the moon,
//! when it is up, drowns the light out. painting-company row 359.
//!
//! Drawn on Oskar Fischinger's Lumigraph (Los Angeles, 1950; `skin.rs`): the bay's light pushes a rubber skin
//! forward into beams that skim it from slits along the four edges, each through its colour wheel, in a dark
//! room; a new touch pulls the next wheel round, as the instrument's second player did with its ropes.

pub mod bay;
pub mod skin;
pub mod sound;

#[cfg(test)]
mod size_tests;

use bay::{Bay, CELL, RULES};
use skin::{Skin, Wheels};
use sound::{Ears, Sound, TRACKS};
use std::sync::Arc;
use toy_kit::backdrop::BackdropParams;
use toy_kit::field::Field;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Puerto Mosquito, on the south coast of Vieques, Puerto Rico (lon, lat).
pub const PLACE: (f64, f64) = (-65.443, 18.098);

/// The screen's shorter side is this many centimetres of water.
const WIDTH_CM: f32 = 60.0;
/// The longer side is at most this many times the shorter's centimetres: past it (a window dragged to a
/// sliver) the water shrinks to fit, so its grid stays a phone's or a desktop's size.
const MAX_ASPECT: f32 = 4.0;
/// The moon rises or sets on the water in about this long (seconds, a time constant).
const MOON_S: f32 = 0.7;

struct Finger {
    id: u64,
    at: [f32; 2],
    t: f64,
}

pub struct MosquitoBay {
    bay: Bay,
    skin: Skin,
    wheels: Wheels,
    field: Field,
    texels: Vec<[f32; 4]>,
    ears: Arc<Ears>,
    fingers: Vec<Finger>,
    /// points a centimetre
    k: f32,
    t: f64,
    moon: f32,
    size_pt: [f64; 2],
}

impl MosquitoBay {
    fn cm(&self, p: [f64; 2]) -> [f32; 2] {
        [p[0] as f32 / self.k, p[1] as f32 / self.k]
    }
    /// What the sound hears, after a step: each quarter's light, where it stands and how bright its
    /// brightest cell, and the wheels.
    fn hear(&self) {
        let (gw, gh) = (self.bay.gw, self.bay.gh);
        let e = &self.ears;
        for k in 0..TRACKS {
            let (x0, x1) = (k * gw / TRACKS, (k + 1) * gw / TRACKS);
            let (mut sum, mut ys, mut w2, mut peak) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for y in 0..gh {
                for x in x0..x1 {
                    // a cell's light, past the faint glow of wakes and sparks and saturating, as the
                    // skin's push does (`skin.rs`)
                    let l = (self.bay.light[y * gw + x] - 0.12).max(0.0);
                    let l = l / (l + 4.0);
                    sum += l;
                    // where it stands, weighted to the brightest
                    ys += l * l * (1.0 - y as f32 / gh.max(1) as f32);
                    w2 += l * l;
                    peak = peak.max(l);
                }
            }
            let cells = ((x1 - x0) * gh).max(1) as f32;
            e.level[k].set((sum / cells * 8.0).min(1.0));
            if w2 > 1e-5 {
                e.height[k].set(ys / w2);
            }
            e.peak[k].set(peak);
            e.wheel[k].set(self.wheels.at[k]);
        }
    }
    fn across(&self, p: [f32; 2]) -> f32 {
        (p[0] / self.bay.w).clamp(0.0, 1.0)
    }
}

/// Points a centimetre on a screen of `size` points: its shorter side is `WIDTH_CM` of water, its longer
/// at most `MAX_ASPECT` times that.
fn scale(size: [f64; 2]) -> f32 {
    let (short, long) = (size[0].min(size[1]) as f32, size[0].max(size[1]) as f32);
    (short / WIDTH_CM)
        .max(long / (WIDTH_CM * MAX_ASPECT))
        .max(1e-3)
}

/// The paddle's last stroke, still glowing as the toy opens: a sweep that curls back on itself (cm, on a
/// screen `w` by `h`).
fn paddle_stroke(w: f32, h: f32) -> Vec<[f32; 2]> {
    (0..=40)
        .map(|i| {
            let u = i as f32 / 40.0;
            let a = 3.6 - u * 5.6;
            let r = w.min(h) * (0.36 - 0.22 * u);
            [w * 0.5 + a.cos() * r, h * 0.66 + a.sin() * r * 0.8]
        })
        .collect()
}

/// The Lumigraph's field: the skin's grid twice over, side by side (`Skin::texels`).
fn lumigraph(ctx: &Ctx, bay: &Bay) -> Field {
    Field::new(
        &ctx.gpu,
        "biobay-lumigraph",
        [bay.gw as u32 * 2, bay.gh as u32],
        include_str!("bay.wgsl"),
        None,
    )
}

impl Toy for MosquitoBay {
    // (its field's pipeline is made on a thread of its own: toy_kit::field)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.field.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size_pt = ctx.points();
        let k = scale(size_pt);
        let (w, h) = (size_pt[0] as f32 / k, size_pt[1] as f32 / k);
        let mut bay = Bay::new(w, h, 0x00B1_0BA7);
        // the fish have been about a while, and the paddle has just come out of the water
        for _ in 0..30 {
            bay.step(1.0 / 15.0);
        }
        let stroke = paddle_stroke(w, h);
        for pair in stroke.windows(2) {
            bay.drag(pair[0], pair[1], 0.02);
            bay.step(0.02);
        }
        for _ in 0..8 {
            bay.step(1.0 / 30.0);
        }
        let mut skin = Skin::new(bay.gw, bay.gh);
        for _ in 0..20 {
            skin.step(&bay.light, &bay.bodies(), 1.0 / 30.0);
        }
        let field = lumigraph(ctx, &bay);
        Ok(MosquitoBay {
            bay,
            skin,
            wheels: Wheels::default(),
            field,
            texels: Vec::new(),
            ears: Default::default(),
            fingers: Vec::new(),
            k,
            t: 0.0,
            moon: 0.0,
            size_pt,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        // the water keeps its scale by the shorter side; a screen that outgrows it gets new, still water
        self.size_pt = ctx.points();
        self.k = scale(self.size_pt);
        let (w, h) = (
            self.size_pt[0] as f32 / self.k,
            self.size_pt[1] as f32 / self.k,
        );
        if (w - self.bay.w).abs() > CELL || (h - self.bay.h).abs() > CELL {
            let on = self.bay.on;
            self.bay = Bay::new(w, h, 0x00B1_0BA7);
            self.bay.on = on;
            self.skin = Skin::new(self.bay.gw, self.bay.gh);
            self.field = lumigraph(ctx, &self.bay);
        }
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = self.cm([e.x, e.y]);
        match e.phase {
            Phase::Down => {
                self.fingers.retain(|f| f.id != e.id);
                self.fingers.push(Finger {
                    id: e.id,
                    at: p,
                    t: self.t,
                });
                self.bay.touch(p);
                self.wheels.pull();
                ctx.haptic();
                self.ears.stamp_x.set(self.across(p));
                self.ears
                    .stamp_y
                    .set((1.0 - p[1] / self.bay.h).clamp(0.0, 1.0));
                self.ears.stamps.add(1.0);
            }
            Phase::Move => {
                let t = self.t;
                if let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) {
                    let (a, dt) = (f.at, (t - f.t).max(1.0 / 120.0) as f32);
                    f.at = p;
                    f.t = t;
                    self.bay.drag(a, p, dt);
                }
            }
            _ => self.fingers.retain(|f| f.id != e.id),
        }
    }

    fn shaken(&mut self, ctx: &mut Ctx) {
        self.bay.rain();
        ctx.haptic();
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = (dt as f32).clamp(0.0, 0.1);
        self.t = t;
        self.bay.step(dt);
        self.skin.step(&self.bay.light, &self.bay.bodies(), dt);
        self.wheels.step(dt);
        let up = if self.bay.on[0] { 0.0 } else { 1.0 };
        self.moon += (up - self.moon) * (1.0 - (-dt / MOON_S).exp());
        self.ears.drops.add(self.bay.drops.len().min(6) as f32);
        for p in std::mem::take(&mut self.bay.darted) {
            self.ears.dart_x.set(self.across(p));
            self.ears.darts.add(1.0);
        }
        self.hear();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        self.skin.texels(&self.bay.light, &mut self.texels);
        self.field.upload(&ctx.gpu, &self.texels);
        let s = self.k * ctx.ppp as f32;
        let params = BackdropParams {
            time: self.t as f32,
            scale: s,
            center: [
                self.size_pt[0] as f32 / self.k * 0.5,
                self.size_pt[1] as f32 / self.k * 0.5,
            ],
            p: [
                self.moon,
                CELL,
                self.bay.w,
                self.bay.gw as f32,
                self.wheels.at[0],
                self.wheels.at[1],
                self.wheels.at[2],
                self.wheels.at[3],
            ],
        };
        let size = [ctx.width, ctx.height];
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.field
            .render(&ctx.gpu, &mut enc, target, size, &params, true);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(Box::new(Sound::new(self.ears.clone())))
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let s = self.size_pt;
        vec![
            ("left".into(), [s[0] * 0.15, s[1] * 0.55]),
            ("right".into(), [s[0] * 0.85, s[1] * 0.55]),
            ("middle".into(), [s[0] * 0.5, s[1] * 0.55]),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        Some(info::Demo::new(
            "Plankton that glow when stirred. Drag to stir.",
            vec![info::Stroke::drag(
                0.4,
                1.2,
                [s[0] * 0.2, s[1] * 0.5],
                [s[0] * 0.8, s[1] * 0.6],
            )],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the Lumigraph",
            maker: "Oskar Fischinger",
            place: "Los Angeles",
            year: 1950,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Tiny plankton in Puerto Rico's Mosquito Bay flash blue whenever the water around them is stirred.",
            "Each flash spends light that comes back slowly. A bright moon drowns the glow. The rules are above.",
            "Drag to stir. Fish dart from your finger. Shake for rain.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.bay.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.bay.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(MosquitoBay);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "The Lumigraph",
            "Oskar Fischinger, Los Angeles, 1950",
            "Hands pressed into a stretched rubber screen catch a thin sheet of coloured light.",
        ).at(-118.27, 34.08)
        .see("See it at the Center for Visual Music", "https://www.centerforvisualmusic.org/Fischinger/Lumigraph.htm"),
        Exhibit::sound(
            "Ornament Sound",
            "Oskar Fischinger, Berlin, 1932",
            "Ornaments cut out and filmed frame by frame along the soundtrack's edge. The projector's light plays them.",
        ).at(13.40, 52.52)
        .see("Read about it at the Center for Visual Music", "https://www.centerforvisualmusic.org/Fischinger/SoundOrnaments.htm"),
        Exhibit::real(
            "Bioluminescent dinoflagellates",
            "Puerto Mosquito, Vieques, Puerto Rico",
            "Pyrodinium bahamense flashes blue when the water is stirred. It shows best on moonless nights.",
        ).here()
        .see("Read about the bay", "https://en.wikipedia.org/wiki/Puerto_Mosquito"),
        Exhibit::place(
            "Mosquito Bay, Vieques, Puerto Rico",
            "Dark, moonless nights",
            "A protected reserve. Its glow nearly vanished in October 2026, so ask its keepers before you go.",
        )
        .see("Read the Trust's latest news", "https://www.vcht.org/single-post/when-the-bioluminescent-bay-goes-dark"),
    ]
}
