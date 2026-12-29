//! The glass: paint on glass under a camera, worked a painting at a time, as Aleksandr Petrov painted
//! *The Old Man and the Sea* (Montreal, 1997–99): slow-drying oil on sheets of glass at more than one level,
//! laid on with fingertips and brushes, photographed, then changed a little for the next frame. Nothing is
//! cleared between paintings. Each painting starts from the last one as it lies on the glass: the ground
//! glass's paint is pushed along as the land comes nearer (the painter moving what he painted down the
//! sheet, `REPAINT`), and the upper glass's figures are wiped back to a ghost before they are painted again
//! where they now are (`FADE`); then the new strokes go on over what remains (`scene.rs`). So a painting
//! keeps what the painter didn't rework: the trail of a moving kite, the smear of a flame.
//!
//! The paint is kept as the light it lets through: a thin glaze over the lamp shows bright, a thick
//! stroke shows its own colour, and wiping paint away (a flame) is laid as the lamp's warm light showing
//! through. `SHOW` photographs the two glasses: the oil's relief catching the lamp, the glass's fine grain.

use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::{Ctx, Gpu};

/// The ground glass's last painting moved on: where each point of the land was a painting ago, the paint
/// that was there. Above the horizon (the sky) it stays where it was. A little drag of the fingers, smearing it.
/// p0: horizon (px), focal length (px), the camera's height (m), metres flown since the last painting;
/// p1: unused, unused, the painting's number, the drag (px).
const REPAINT: &str = r#"
fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let hz = u.p0.x; let f = u.p0.y; let up = u.p0.z; let dz = u.p0.w;
  var q = px;
  if (px.y > hz + 0.5) {
    let d = f * up / (px.y - hz);
    let x = (px.x - u.size.x * 0.5) * d / f;
    let d0 = d + dz;
    q = vec2<f32>(u.size.x * 0.5 + f * x / d0, hz + f * up / d0);
  }
  let s = u.p1.z * 0.137;
  let n = vec2<f32>(noise2(px * 0.045 + vec2<f32>(s, 0.0)), noise2(px * 0.045 + vec2<f32>(0.0, s + 9.1))) - vec2<f32>(0.5);
  q = q + n * u.p1.w;
  // the fingers' drag: the old paint pulled a little along the way the hand moves here (slowly turning
  // streaks, more sideways than up), so what the painter left smears instead of only fading
  let a = noise2(px * 0.012 + vec2<f32>(s * 0.05, 3.7)) * 6.2832;
  let dir = vec2<f32>(cos(a), 0.45 * sin(a)) * u.p1.w * 1.6;
  let c = textureSampleLevel(tex, samp, q / u.size, 0.0) * 0.55
    + textureSampleLevel(tex, samp, (q + dir) / u.size, 0.0) * 0.3
    + textureSampleLevel(tex, samp, (q + 2.0 * dir) / u.size, 0.0) * 0.15;
  return vec4<f32>(c.rgb, 1.0);
}
"#;

/// The fingers over the wet paint, after each painting's strokes: every point's paint pulled along the way
/// a fingertip would drag it there (flames' bright paint upward, everything else sideways along slowly
/// turning strokes), farther in the ridges of the print and less between them, so a dab's edge tears into
/// streaks. Below the horizon only.
/// p0: the drag's length (px), the painting's seed, the horizon (px).
const DRAG: &str = r#"
fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let c0 = textureSampleLevel(tex, samp, px / u.size, 0.0);
  // the sky is laid in broad strokes and not worked over
  if (px.y < u.p0.z) {
    return vec4<f32>(c0.rgb, 1.0);
  }
  let warm = clamp((c0.r - c0.b) * 1.8 - 0.55, 0.0, 1.0) * clamp(c0.r * 1.6 - 0.9, 0.0, 1.0);
  let a = noise2(px * 0.011 + vec2<f32>(u.p0.y * 0.07, 1.3)) * 6.2832;
  let side = vec2<f32>(cos(a), 0.3 * sin(a));
  let dir = normalize(mix(side, vec2<f32>(0.25 * cos(a), -1.0), warm) + vec2<f32>(1e-4, 0.0));
  let n = vec2<f32>(-dir.y, dir.x);
  let ridge = noise2(vec2<f32>(dot(px, n) * 0.45, dot(px, dir) * 0.03 + u.p0.y));
  let len = u.p0.x * (0.3 + 1.4 * ridge);
  var acc = vec4<f32>(0.0);
  var wsum = 0.0;
  for (var k = 0; k < 6; k = k + 1) {
    let t = f32(k) / 5.0;
    let w = 1.0 - 0.75 * t;
    acc = acc + textureSampleLevel(tex, samp, (px + dir * len * t) / u.size, 0.0) * w;
    wsum = wsum + w;
  }
  let dragged = acc / wsum;
  return vec4<f32>(mix(c0.rgb, dragged.rgb, 0.65), 1.0);
}
"#;

/// The upper glass's last painting wiped back to a ghost (premultiplied, so all four together).
/// p0.x: how much of it stays.
const FADE: &str = r#"
fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let n = vec2<f32>(noise2(px * 0.06 + vec2<f32>(u.p0.y, 0.0)), noise2(px * 0.06 + vec2<f32>(0.0, u.p0.y))) - vec2<f32>(0.5);
  let c = textureSampleLevel(tex, samp, (px + n * 1.5) / u.size, 0.0);
  return c * u.p0.x;
}
"#;

/// The photograph of the ground glass: the paint as the lamp shows it through the glass, its ridges
/// catching the light, the glass's grain, the lamp a little brighter in the middle.
/// p0: the frame's number (grain), whether still (Reduce Motion), the screen's px a point, unused.
const SHOW: &str = r#"
fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let uv = px / u.size;
  let e = 1.5 / u.size;
  let c = textureSampleLevel(tex, samp, uv, 0.0).rgb;
  let l = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  let lx = dot(textureSampleLevel(tex, samp, uv + vec2<f32>(e.x, 0.0), 0.0).rgb, vec3<f32>(0.3, 0.55, 0.15));
  let ly = dot(textureSampleLevel(tex, samp, uv + vec2<f32>(0.0, e.y), 0.0).rgb, vec3<f32>(0.3, 0.55, 0.15));
  // thick paint is dark paint: its ridges catch the lamp from the upper left
  let relief = clamp(((l - lx) + (l - ly)) * 2.2, -0.12, 0.12) * (1.0 - l);
  let lamp = 1.0 - 0.16 * dot(uv - vec2<f32>(0.5, 0.45), uv - vec2<f32>(0.5, 0.45));
  let g = hash2(floor(px / max(u.p0.z, 1.0)) + vec2<f32>(u.p0.x * 0.618 * (1.0 - u.p0.y), 0.0)) - 0.5;
  let rgb = c * lamp + vec3<f32>(relief) + vec3<f32>(g * 0.025);
  return vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
"#;

pub struct Glass {
    /// the ground glass, two sheets in turn (the last painting, and the one being made from it)
    ground: [Layer; 2],
    repaint: [Backdrop; 2],
    drag: [Backdrop; 2],
    show: [Backdrop; 2],
    /// the upper glass (the kites, the smoke), two in turn
    upper: [Layer; 2],
    fade: [Backdrop; 2],
    /// which sheet of each glass holds the painting now
    ground_now: usize,
    upper_now: usize,
    /// the glass's size (px): half the screen's, as oil on glass is soft
    pub size: [u32; 2],
    pub fresh: bool,
}

/// The glass's pixels to the screen's.
pub const SCALE: f64 = 0.5;

impl Glass {
    pub fn new(gpu: &Gpu, screen: [u32; 2]) -> Glass {
        let size = [
            ((screen[0] as f64 * SCALE).round() as u32).max(1),
            ((screen[1] as f64 * SCALE).round() as u32).max(1),
        ];
        let ground = [Layer::new(gpu, size), Layer::new(gpu, size)];
        let upper = [Layer::new(gpu, size), Layer::new(gpu, size)];
        let repaint = [
            Backdrop::textured(gpu, "firehawks repaint", REPAINT, &ground[0].view),
            Backdrop::textured(gpu, "firehawks repaint", REPAINT, &ground[1].view),
        ];
        let drag = [
            Backdrop::textured(gpu, "firehawks drag", DRAG, &ground[0].view),
            Backdrop::textured(gpu, "firehawks drag", DRAG, &ground[1].view),
        ];
        let show = [
            Backdrop::textured(gpu, "firehawks show", SHOW, &ground[0].view),
            Backdrop::textured(gpu, "firehawks show", SHOW, &ground[1].view),
        ];
        let fade = [
            Backdrop::textured(gpu, "firehawks fade", FADE, &upper[0].view),
            Backdrop::textured(gpu, "firehawks fade", FADE, &upper[1].view),
        ];
        Glass {
            ground,
            repaint,
            drag,
            show,
            upper,
            fade,
            ground_now: 0,
            upper_now: 0,
            size,
            fresh: true,
        }
    }

    pub fn ready(&mut self) -> bool {
        let mut all = true;
        for b in self
            .repaint
            .iter_mut()
            .chain(self.drag.iter_mut())
            .chain(self.show.iter_mut())
            .chain(self.fade.iter_mut())
        {
            all &= b.ready();
        }
        all
    }

    /// Starts the next painting from the last: the ground's paint moved on by `params` (`REPAINT`'s), the
    /// upper glass wiped back to `keep` of itself. Returns the two sheets to paint the new strokes on.
    pub fn turn(
        &mut self,
        ctx: &Ctx,
        enc: &mut wgpu::CommandEncoder,
        repaint: &BackdropParams,
        keep: f32,
        seed: f32,
    ) {
        let (gf, gt) = (self.ground_now, 1 - self.ground_now);
        let (uf, ut) = (self.upper_now, 1 - self.upper_now);
        if self.fresh {
            self.ground[gf].clear(enc);
            self.ground[gt].clear(enc);
            self.upper[uf].clear(enc);
            self.fresh = false;
        }
        self.repaint[gf].render(&ctx.gpu, enc, &self.ground[gt].view, self.size, repaint);
        let fade = BackdropParams {
            p: [keep, seed, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            ..Default::default()
        };
        self.fade[uf].render(&ctx.gpu, enc, &self.upper[ut].view, self.size, &fade);
        self.ground_now = gt;
        self.upper_now = ut;
    }

    /// The fingers over the ground glass's new strokes (`DRAG`): its paint moves to the other sheet,
    /// dragged `len` px, and that sheet is the painting now.
    pub fn drag(
        &mut self,
        ctx: &Ctx,
        enc: &mut wgpu::CommandEncoder,
        len: f32,
        seed: f32,
        horizon: f32,
    ) {
        let (from, to) = (self.ground_now, 1 - self.ground_now);
        let p = BackdropParams {
            p: [len, seed, horizon, 0.0, 0.0, 0.0, 0.0, 0.0],
            ..Default::default()
        };
        self.drag[from].render(&ctx.gpu, enc, &self.ground[to].view, self.size, &p);
        self.ground_now = to;
    }

    /// The sheets the painting is being made on (after `turn`).
    pub fn sheets(&self) -> (&wgpu::TextureView, &wgpu::TextureView) {
        (
            &self.ground[self.ground_now].view,
            &self.upper[self.upper_now].view,
        )
    }

    /// Photographs the glasses onto the screen.
    pub fn photograph(
        &mut self,
        ctx: &Ctx,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        params: &BackdropParams,
    ) {
        self.show[self.ground_now].render(&ctx.gpu, enc, target, [ctx.width, ctx.height], params);
        self.upper[self.upper_now].composite(enc, target);
    }
}
