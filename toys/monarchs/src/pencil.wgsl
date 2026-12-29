// Coloured pencil on frosted acetate (pencil.rs): each mark a short waxy stroke whose pigment catches on
// the cel's tooth, tapering to its ends; moved a little at every drawing so the line boils; thinning out
// to bare paper toward the picture's edges; warmer where the beam falls, colder in the shade. Over it all
// the light itself: the shaft of sun in pencil, and a cloud's shadow crossing the grove.

struct U {
  // px wide, px high, px a design point, points to a px (ppp)
  screen: vec4f,
  // the design point at the screen's top left (xy); the scene's drawing (z) and the flying ones' (w)
  origin: vec4f,
  // the beam's gap (x), the sun left by the cloud (y), the shade's light (z), the boil (w: 0 under Reduce Motion)
  sun: vec4f,
  // the frost of the cels between: far over mid (x), mid over near (y); the frame's edge radii (zw, shares of it)
  veil: vec4f,
  paper: vec4f,
  // two clouds' shadows on the grove: each its middle's x and half its width (points)
  cloud: vec4f,
  // the gust (x), the time (y, s), which way the gust blows (z, +1 right)
  air: vec4f,
  droop: array<vec4f, 32>,
};
@group(0) @binding(0) var<uniform> u: U;

const DIR = vec2f(-0.389, 0.921);
const BEAM: f32 = 56.0;
const H: f32 = 844.0;

fn hash(x0: u32) -> u32 {
  var x = x0;
  x = x ^ (x >> 16u);
  x = x * 0x7feb352du;
  x = x ^ (x >> 15u);
  x = x * 0x846ca68bu;
  x = x ^ (x >> 16u);
  return x;
}
fn h01(x: u32) -> f32 { return f32(hash(x) >> 8u) / 16777216.0; }

fn vnoise(x: vec2f) -> f32 {
  let i = floor(x);
  let f = fract(x);
  let k = vec2u(vec2i(i) + vec2i(4096));
  let a = h01((k.x * 73856093u) ^ (k.y * 19349663u));
  let b = h01(((k.x + 1u) * 73856093u) ^ (k.y * 19349663u));
  let c = h01((k.x * 73856093u) ^ ((k.y + 1u) * 19349663u));
  let d = h01(((k.x + 1u) * 73856093u) ^ ((k.y + 1u) * 19349663u));
  let t = f * f * (3.0 - 2.0 * f);
  return mix(mix(a, b, t.x), mix(c, d, t.x), t.y);
}

// the cel's frosting: a fine grain the wax catches on its peaks
fn tooth(px: vec2f) -> f32 {
  let ppp = u.screen.w;
  return 0.6 * vnoise(px / (0.42 * ppp)) + 0.4 * vnoise(px / (1.1 * ppp) + vec2f(17.0, 5.0));
}

// how much of the drawing is kept at `px` (pixels; `p` the design point): fewer strokes toward the edges,
// the edge itself wandering as a hand leaves off
fn fade(px: vec2f, p: vec2f, jitter: f32) -> f32 {
  let e = abs(px / u.screen.xy - 0.5) * 2.0 / u.veil.zw;
  let edge = pow(e.x, 5.0) + pow(e.y, 5.0) + (vnoise(p / 45.0) - 0.5) * 0.6 + jitter;
  return 1.0 - smoothstep(0.3, 1.0, edge);
}

fn unpack(c: u32) -> vec4f {
  return vec4f(f32(c & 255u), f32((c >> 8u) & 255u), f32((c >> 16u) & 255u), f32(c >> 24u)) / 255.0;
}

fn beam(p: vec2f) -> f32 {
  let q = vec2f(p.x - u.sun.x, p.y);
  let d = abs(q.x * DIR.y - q.y * DIR.x);
  let t = clamp((d - BEAM * 0.55) / (BEAM * 0.8), 0.0, 1.0);
  return (1.0 - t * t * (3.0 - 2.0 * t)) * (1.0 - 0.25 * clamp(p.y / H, 0.0, 1.0));
}

struct VOut {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) col: vec3f,
  @location(2) press: f32,
  // where on the cel's frosting this drawing is (each drawing a fresh cel, its tooth its own)
  @location(3) @interpolate(flat) grain: vec2f,
};

fn grain(drawing: u32) -> vec2f {
  return vec2f(h01(drawing * 7u + 1u), h01(drawing * 13u + 2u)) * 512.0 * min(u.sun.w, 1.0);
}

// how deep in a cloud's shadow `p` is: soft-edged bands, slanting, moving across with the cloud
fn shadow(p: vec2f) -> f32 {
  let x = p.x + 0.35 * (p.y - 420.0);
  var s = 0.0;
  for (var k = 0; k < 2; k = k + 1) {
    let c = select(u.cloud.z, u.cloud.x, k == 0);
    let hw = select(u.cloud.w, u.cloud.y, k == 0);
    if (hw > 0.0) {
      let a = smoothstep(c - hw - 90.0, c - hw + 90.0, x) * (1.0 - smoothstep(c + hw - 90.0, c + hw + 90.0, x));
      s = max(s, a);
    }
  }
  return s;
}

// the sun left at `p` by the clouds' shadows (a thick cloud leaves a fifth: sky.rs)
fn sun_at(p: vec2f) -> f32 {
  return 1.0 - shadow(p) * 0.81;
}

struct Mark {
  @location(0) p: vec2f,
  @location(1) d: vec2f,
  @location(2) w: f32,
  @location(3) shade: u32,
  @location(4) lit: u32,
  @location(5) tag: u32,
};

fn mark(vi: u32, m: Mark, drawing: u32) -> VOut {
  var o: VOut;
  let seed = ((m.tag >> 16u) * 2654435761u) ^ (drawing * 0x9e3779b9u);
  let shade = unpack(m.shade);
  let lit = unpack(m.lit);
  let boil = lit.a * 255.0 / 40.0 * u.sun.w * 1.6;
  // this drawing's mark: moved, turned, lengthened and pressed a little differently
  var p = m.p + (vec2f(h01(seed), h01(seed ^ 1u)) - 0.5) * 2.0 * boil;
  let turn = (h01(seed ^ 2u) - 0.5) * 0.4 * min(u.sun.w, 1.0);
  let cs = vec2f(cos(turn), sin(turn));
  var d = vec2f(m.d.x * cs.x - m.d.y * cs.y, m.d.x * cs.y + m.d.y * cs.x);
  d = d * (0.8 + 0.4 * h01(seed ^ 3u) * min(u.sun.w, 1.0));
  var press = shade.a * (0.82 + 0.3 * h01(seed ^ 4u));
  // the bough's sag under the monarchs on it (a monarch's place has it already), and its bending in a gust,
  // all one way
  let b = m.tag & 255u;
  if (b > 0u) {
    let i = b - 1u;
    let s = f32((m.tag >> 8u) & 127u) / 127.0;
    if (((m.tag >> 15u) & 1u) == 0u) {
      p.y = p.y + u.droop[i / 4u][i % 4u] * s * s;
    }
    let sway = u.air.x * u.air.z * 15.0 * (0.7 + 0.3 * sin(u.air.y * 6.5 + f32(i) * 1.7)) * s * s;
    p = p + vec2f(sway, -0.25 * abs(sway));
  }
  // the light: warmer and paler where the beam falls
  let here = sun_at(p);
  let light = max(beam(p), u.sun.z) * here;
  let k = smoothstep(0.08, 0.8, light);
  var col = mix(shade.rgb, lit.rgb, k) * mix(0.9, 1.0, here);
  // cold blue-grey in the shade, warm in the sun
  col = col * mix(vec3f(0.84, 0.9, 1.02), vec3f(1.05, 1.0, 0.88), k);
  col = col * mix(vec3f(1.0), vec3f(0.8, 0.86, 0.98), 0.6 * shadow(p));
  // the picture thins out to bare paper at its edges, each mark on its own
  let px = (p - u.origin.xy) * u.screen.z;
  let keep = fade(px, p, (h01(m.tag ^ 0x51u) - 0.5) * 0.3);
  press = press * mix(0.8, 1.0, keep);
  if (h01(m.tag ^ 0x77u) > keep) {
    press = 0.0;
  }
  // a quad round the stroke, a little wider than it for the taper
  let corner = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));
  let c = corner[vi];
  let len = max(length(d), 1e-3);
  let along = d / len;
  let side = vec2f(-along.y, along.x);
  let w = max(m.w, 0.35 / u.screen.z * u.screen.w) * select(1.0, 0.0, press <= 0.0);
  let q = p + along * (len + w) * c.x + side * w * 1.2 * c.y;
  let s = (q - u.origin.xy) * u.screen.z;
  o.pos = vec4f(s.x / u.screen.x * 2.0 - 1.0, 1.0 - s.y / u.screen.y * 2.0, 0.0, 1.0);
  o.uv = vec2f(c.x * (len + w) / len, c.y * 1.2);
  o.col = col;
  o.press = press;
  o.grain = grain(drawing);
  return o;
}

@vertex fn vs_mark(@builtin(vertex_index) vi: u32, m: Mark) -> VOut {
  return mark(vi, m, u32(u.origin.z));
}
@vertex fn vs_fly(@builtin(vertex_index) vi: u32, m: Mark) -> VOut {
  return mark(vi, m, u32(u.origin.w));
}

@fragment fn fs_mark(i: VOut) -> @location(0) vec4f {
  let along = abs(i.uv.x);
  let wid = 1.0 - 0.6 * along * along;
  let across = abs(i.uv.y) / max(wid, 0.05);
  let prof = (1.0 - smoothstep(0.45, 1.0, across)) * (1.0 - smoothstep(0.8, 1.0, along));
  let g = tooth(i.pos.xy + i.grain);
  let a = smoothstep(g - 0.2, g + 0.2, i.press * prof * 1.1);
  return vec4f(i.col * a, a);
}

struct FOut {
  @builtin(position) pos: vec4f,
  @location(0) @interpolate(flat) k: u32,
};

@vertex fn vs_full(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> FOut {
  var o: FOut;
  let x = f32((vi << 1u) & 2u) * 2.0 - 1.0;
  let y = f32(vi & 2u) * 2.0 - 1.0;
  o.pos = vec4f(x, y, 0.0, 1.0);
  o.k = ii;
  return o;
}

// a frosted cel over what is drawn beneath: it softens and pales it, unevenly, as mist lies; the last
// (k 2) is the light over everything
@fragment fn fs_veil(i: FOut) -> @location(0) vec4f {
  let p = u.origin.xy + i.pos.xy / u.screen.z;
  if (i.k == 2u) {
    return sunlight(i.pos.xy, p);
  }
  let a0 = select(u.veil.y, u.veil.x, i.k == 0u);
  let drift = u.air.y * 2.5 * min(u.sun.w, 1.0);
  let fog = 0.5 + 0.9 * vnoise(vec2f((p.x + drift) / 70.0, p.y / 9.0)) * vnoise(vec2f(p.x / 23.0, p.y / 40.0) + 3.0);
  let low = mix(0.7, 1.3, smoothstep(200.0, 700.0, p.y));
  let a = clamp(a0 * fog * low, 0.0, 0.9);
  return vec4f(u.paper.rgb * a, a);
}

// The shaft of sun, hatched in warm pencil down the beam from the canopy's gap; and a cloud's shadow,
// hatched cold across the slant.
fn sunlight(px: vec2f, p: vec2f) -> vec4f {
  let d = u32(u.origin.z);
  let g = tooth(px + grain(d));
  let along = dot(p, DIR);
  let across = dot(p, vec2f(DIR.y, -DIR.x));
  let jit = vec2f(h01(d * 3u + 5u), h01(d * 5u + 9u)) * 7.0 * min(u.sun.w, 1.0);
  let b = beam(p) * sun_at(p) * (1.15 - 0.55 * clamp(p.y / H, 0.0, 1.0));
  let streak = vnoise(vec2f(across / 2.2, along / 55.0) + jit);
  let sa = (smoothstep(g - 0.18, g + 0.18, streak * b * 1.15) * 0.5 + 0.16 * b) * fade(px, p, 0.0);
  let warm = vec3f(1.0, 0.84, 0.46);
  let sh = shadow(p);
  let hatch = vnoise(vec2f((p.x + p.y) / 2.4, (p.y - p.x) / 30.0) + jit);
  let ha = (smoothstep(g - 0.2, g + 0.2, hatch * sh * 0.9) * 0.3 + 0.16 * sh) * (1.0 - b) * fade(px, p, 0.0);
  let cold = vec3f(0.40, 0.47, 0.58);
  // where the sun comes in through the canopy's gap: a glow
  let gy = 70.0;
  let gp = vec2f(u.sun.x + gy * DIR.x / DIR.y, gy);
  let q = (p - gp) / vec2f(62.0, 48.0);
  let glow = exp(-dot(q, q)) * sun_at(gp) * sqrt(fade(px, p, 0.0));
  let ga = smoothstep(g - 0.3, g + 0.1, glow) * 0.75;
  let sg = sa + ga * (1.0 - sa);
  let wg = warm * sa + vec3f(1.0, 0.93, 0.68) * ga * (1.0 - sa);
  let a = sg + ha * (1.0 - sg);
  let c = wg + cold * ha * (1.0 - sg);
  return vec4f(c, a);
}

@group(1) @binding(0) var canvas: texture_2d<f32>;

@fragment fn fs_blit(i: FOut) -> @location(0) vec4f {
  return vec4f(textureLoad(canvas, vec2i(i.pos.xy), 0).rgb, 1.0);
}
