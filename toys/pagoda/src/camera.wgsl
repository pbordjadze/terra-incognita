// The film and the home projector. Katsudō Shashin's frames were not photographed: each was printed onto
// the clear 35 mm strip through stencils (a kappa-ban, a device for stencilling magic-lantern slides), in two
// inks, red and black, and the strip's ends were joined so it ran as a loop. `tex` holds one frame's two
// stencils (red: where red ink went through; green: black). What comes from the process, not a filter:
//   the ink brushed through a cut stencil lies unevenly (colour mottled with the brush's strokes), pools
//     against the stencil's cut edges (darker there), and creeps a little under an edge where the paper
//     lifted (a faint bleed past the shape, here and there)
//   the two stencils were laid by hand, so each frame's red sits a little off the black, differently each
//     frame (p0.z, p0.w: the red's offset in px); and each frame's stencil was cut anew (in scene.rs)
//   the film: clear base yellowed with age, a speck of dust or a scratch now and then, the frame weaving a
//     little in the gate of a home projector, its lamp brighter in the middle and flickering slightly
// p0: x the frame's number, y 1 for Reduce Motion (no weave, flicker or moving dust), z/w the red's offset
// (sheet px). p1: x the flicker, y the weave across, z the weave down (screen px), w sheet px a screen px.

fn sat(x: f32) -> f32 { return clamp(x, 0.0, 1.0); }

// One stencil's ink at `uv`: (coverage, pooled rim) from the sheet's channel `ch` (0 red, 1 black).
fn ink(uv: vec2<f32>, ch: i32, px: vec2<f32>) -> vec2<f32> {
  let c = textureSample(tex, samp, uv);
  let r = 2.2 * px;
  let n = textureSample(tex, samp, uv + vec2<f32>(r.x, 0.0)) + textureSample(tex, samp, uv - vec2<f32>(r.x, 0.0))
        + textureSample(tex, samp, uv + vec2<f32>(0.0, r.y)) + textureSample(tex, samp, uv - vec2<f32>(0.0, r.y));
  var m = c.g;
  var nb = n.g * 0.25;
  if (ch == 0) { m = c.r; nb = n.r * 0.25; }
  // inside the shape but near its edge: the ink banked against the paper's cut
  let rim = sat(m - nb) * 2.0;
  // just outside it: what crept under a lifted edge
  let bleed = sat(nb - m) * 0.6;
  return vec2<f32>(sat(m + bleed * 0.25), rim);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let still = u.p0.y;
  let frame = u.p0.x;
  let size = u.size;
  // the gate's weave
  let q = px + vec2<f32>(u.p1.y, u.p1.z) * (1.0 - still);
  let tsz = vec2<f32>(textureDimensions(tex));
  let tpx = 1.0 / tsz;
  let uv = q / size;
  let off = vec2<f32>(u.p0.z, u.p0.w) * tpx;
  let k = ink(uv, 1, tpx);
  let r = ink(uv + off, 0, tpx);
  // the brush's strokes: the ink thicker and thinner along each stroke, new every frame
  let fs = frame * 0.37;
  let brush_b = 0.82 + 0.18 * noise2(vec2<f32>(q.x * 0.012 + fs, q.y * 0.05 - fs));
  let brush_r = 0.72 + 0.28 * noise2(vec2<f32>(q.x * 0.02 - fs * 1.3, q.y * 0.008 + fs));
  let mottle = noise2(q * 0.09 + vec2<f32>(fs * 7.0, 0.0)) - 0.5;
  let dens_b = sat(k.x * (brush_b + 0.22 * k.y + 0.08 * mottle));
  let dens_r = sat(r.x * (brush_r + 0.3 * r.y + 0.12 * mottle)) * (1.0 - dens_b * 0.9);
  // the lamp through the clear base: warm, brighter in the middle of the gate, falling off to the corners
  let c = (q - size * 0.5) / size;
  let fall = 1.0 - 0.75 * dot(c * vec2<f32>(1.1, 0.8), c * vec2<f32>(1.1, 0.8));
  let lamp = vec3<f32>(1.0, 0.93, 0.80) * fall * u.p1.x;
  // the base, yellowed, with the film's own faint grain
  let grain = (hash2(floor(q * 0.5) + vec2<f32>(fs * 13.0, 0.0)) - 0.5) * 0.035 * (1.0 - still);
  var col = lamp * vec3<f32>(0.98, 0.94, 0.84) * (1.0 + grain);
  // red dye: passes red, holds back the rest
  let red_t = vec3<f32>(0.86, 0.17, 0.12);
  col = mix(col, col * red_t, dens_r);
  // black ink: very nearly opaque, a little brown where thin
  col = mix(col, vec3<f32>(0.035, 0.025, 0.02) * fall, dens_b);
  // dust: a dark speck or two a frame; a scratch running down the strip for a few frames
  let cell = floor(q / 90.0);
  let dh = hash2(cell + vec2<f32>(frame * 1.7, frame * 0.3));
  if (dh > 0.9985 && still < 0.5) {
    let dc = (cell + vec2<f32>(hash2(cell + 3.1), hash2(cell + 7.7))) * 90.0;
    let d = length(q - dc);
    col = col * (0.25 + 0.75 * sat((d - 2.0) / 2.0));
  }
  let sx = size.x * hash2(vec2<f32>(floor(frame / 9.0), 4.0));
  if (hash2(vec2<f32>(floor(frame / 9.0), 1.0)) > 0.6 && still < 0.5) {
    let d = abs(q.x - sx - 6.0 * sin(q.y * 0.01));
    col = col * (0.82 + 0.18 * sat(d / 1.2));
  }
  // the gate's edges: the mask of the projector, soft
  let e = min(min(q.x, size.x - q.x), min(q.y, size.y - q.y));
  col = col * sat(e / (size.x * 0.03));
  return vec4<f32>(col, 1.0);
}
