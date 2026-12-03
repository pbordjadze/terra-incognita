// The stand, the strip and the print (camera.rs). Every frame:
//   the paper on the stand: the sky's coloured card (La Mort de Gandji's backgrounds run red, purple, blue
//     and off-white), the far bank, the near bank's sand and the river painted in flat gouache cels (from
//     the toy's grid of the two dyes, `dye`), photographed under two lamps, the paper's tooth in it;
//   the ink drawn on the film strip itself (`ink`): pen lines, the figures, the scratches, over the
//     photograph, a little translucent as dye on celluloid is;
//   the print: colour film's grain new every frame, the frame weaving in the gate, the lamp's flicker,
//     dust, the projector's fall-off at the corners.
struct Shot {
  size: vec2<f32>,
  frame: f32,
  drawing: f32,
  far_top: f32,
  far_shore: f32,
  near_shore: f32,
  season: f32,
  ppp: f32,
  still: f32,
  storm: f32,
  storm_x: f32,
  low: f32,
  _a: f32,
  _b: f32,
  _c: f32,
};
@group(0) @binding(0) var<uniform> s: Shot;
@group(0) @binding(2) var ink: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;
@group(0) @binding(4) var dye: texture_2d<f32>;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}

// the sky's coloured cards
fn card(k: f32) -> vec3<f32> {
  let i = i32(floor(k)) % 4;
  if (i == 0) { return vec3<f32>(0.93, 0.88, 0.76); }
  if (i == 1) { return vec3<f32>(0.34, 0.55, 0.80); }
  if (i == 2) { return vec3<f32>(0.47, 0.33, 0.60); }
  return vec3<f32>(0.80, 0.30, 0.20);
}

fn sky(px: vec2<f32>, k: f32) -> vec3<f32> {
  let f = fract(s.season);
  var c = mix(card(floor(s.season)), card(floor(s.season) + 1.0), f);
  // the card is cut a little unevenly at the horizon and brushed lighter near it
  let toward = clamp(px.y / max(s.far_top, 1.0), 0.0, 1.0);
  c = mix(c, c * 1.12 + vec3<f32>(0.04), toward * toward * 0.5);
  // under a storm the stand's lamps are turned down a step: the whole card at once, flat
  c = c * (1.0 - 0.2 * step(0.3, s.storm));
  return c;
}

fn far_bank(px: vec2<f32>, k: f32) -> vec3<f32> {
  let v = (px.y - s.far_top) / max(s.far_shore - s.far_top, 1.0);
  // the bank's earth under the town, in two brushed tones
  let a = vec3<f32>(0.36, 0.30, 0.20);
  let b = vec3<f32>(0.62, 0.45, 0.28);
  let n = noise2(px / vec2<f32>(60.0 * k, 6.0 * k));
  return mix(a, b, clamp(v * 1.4 - 0.2 + 0.3 * n, 0.0, 1.0));
}

fn near_edge(x: f32, k: f32) -> f32 {
  return s.near_shore + (noise2(vec2<f32>(x / (70.0 * k), 3.7)) - 0.5) * 7.0 * k;
}

fn sand(px: vec2<f32>, k: f32) -> vec3<f32> {
  let edge = near_edge(px.x, k);
  let n = noise2(px / vec2<f32>(50.0 * k, 9.0 * k));
  var c = mix(vec3<f32>(0.84, 0.66, 0.42), vec3<f32>(0.76, 0.56, 0.34), n);
  // the sand the river left, still wet, darker by the water
  let wet = clamp(1.0 - (px.y - edge) / (22.0 * k), 0.0, 1.0);
  c = mix(c, vec3<f32>(0.47, 0.36, 0.25), wet * 0.8);
  return c;
}

// the low water's sandbanks: long islands in midstream, out only when the river is low
fn bar(px: vec2<f32>, k: f32) -> f32 {
  let h = s.near_shore - s.far_shore;
  let v = (px.y - s.far_shore) / max(h, 1.0);
  let x = px.x / s.size.x;
  var m = 0.0;
  let c1 = vec2<f32>(0.32, 0.42);
  let c2 = vec2<f32>(0.78, 0.58);
  let e1 = length((vec2<f32>(x, v) - c1) / vec2<f32>(0.22, 0.07));
  let e2 = length((vec2<f32>(x, v) - c2) / vec2<f32>(0.15, 0.06));
  let wob = (noise2(px / (30.0 * k)) - 0.5) * 0.25;
  let r = s.low * 1.15;
  m = max(m, step(e1 + wob, r));
  m = max(m, step(e2 + wob, r * 0.9));
  return m;
}

// The river's water, painted as cels: flat gouache, unevenly loaded (low water, the red flood, the dark
// water), each flood's front drawn round in one ink line, thick and thin, redrawn every drawing so it
// wobbles on twos; a few strokes of the current drawn inside each flood, carried down on the drawings.
fn river_v(y: f32) -> f32 {
  let h = max(s.near_shore - s.far_shore, 1.0);
  return pow(clamp((y - s.far_shore) / h, 0.0, 1.0), 1.0 / 1.35);
}

fn dyes(q: vec2<f32>) -> vec2<f32> {
  let uv = vec2<f32>(q.x / s.size.x, river_v(q.y));
  return textureSampleLevel(dye, samp, uv, 0.0).rg;
}

// how far (px) `q` is inside the level `l` of the dye `f` (negative outside), from its slope
fn inside(f: f32, fx: f32, fy: f32, l: f32, h: f32) -> f32 {
  let g = length(vec2<f32>(fx - f, fy - f)) / h;
  return (f - l) / max(g, 1e-4);
}

fn water(px: vec2<f32>, k: f32) -> vec3<f32> {
  let d = floor(s.drawing) * (1.0 - s.still);
  let boil = vec2<f32>(noise2(px / (24.0 * k) + vec2<f32>(d * 3.1, 0.0)), noise2(px / (24.0 * k) + vec2<f32>(0.0, d * 5.7))) - 0.5;
  let q = px + boil * 5.0 * k;
  let h = 2.0 * k;
  let f = dyes(q);
  let fx = dyes(q + vec2<f32>(h, 0.0));
  let fy = dyes(q + vec2<f32>(0.0, h));
  // how far inside each flood (px), and its cel's coverage, edged over a pixel and a half
  let ir = inside(f.r, fx.r, fy.r, 0.4, h);
  let id = inside(f.g, fx.g, fy.g, 0.4, h);
  let aa = 0.75 * k;
  let wr = smoothstep(-aa, aa, ir);
  let wd = smoothstep(-aa, aa, id);
  // the gouache unevenly loaded: denser and thinner patches, the same on the paper every frame
  let load = 0.9 + 0.2 * noise2(px / (110.0 * k) + vec2<f32>(3.0, 7.0));
  let low = vec3<f32>(0.38, 0.45, 0.40) * (0.97 + 0.06 * noise2(px / (130.0 * k)));
  let redc = vec3<f32>(0.68, 0.30, 0.15) * load;
  let darkc = vec3<f32>(0.12, 0.15, 0.21) * load;
  var c = mix(low, redc, wr);
  c = mix(c, darkc, wd);
  // the brush's strokes along the river, faint in the flat paint
  c = c + vec3<f32>((noise2(px / vec2<f32>(90.0 * k, 7.0 * k)) - 0.5) * 0.035);
  // the current inside the floods: a few long strokes, carried downstream a little each drawing
  let cq = vec2<f32>(px.x - d * 2.5 * k, px.y);
  let sn = noise2(cq / vec2<f32>(70.0 * k, 3.5 * k));
  let streak = (1.0 - smoothstep(0.012, 0.03, abs(sn - 0.5))) * step(0.55, noise2(cq / (45.0 * k) + vec2<f32>(9.0, 1.0)));
  let tone = mix(c * 0.78, c * 1.6 + vec3<f32>(0.03), wd);
  c = mix(c, tone, streak * max(wr, wd));
  // the pen round each front: one line, thick and thin as the nib turns, fresh each drawing
  let nib = (0.8 + 0.7 * noise2(q / (14.0 * k) + vec2<f32>(d * 1.7, 2.0))) * k;
  let lr = (1.0 - smoothstep(nib - aa, nib + aa, abs(ir))) * (1.0 - wd);
  let ld = 1.0 - smoothstep(nib * 1.3 - aa, nib * 1.3 + aa, abs(id));
  c = mix(c, vec3<f32>(0.36, 0.12, 0.05), lr);
  c = mix(c, vec3<f32>(0.03, 0.04, 0.06), ld);
  return c;
}

fn photograph(px: vec2<f32>, k: f32) -> vec3<f32> {
  var c: vec3<f32>;
  if (px.y < s.far_top) {
    c = sky(px, k);
  } else if (px.y < s.far_shore) {
    c = far_bank(px, k);
  } else if (px.y < near_edge(px.x, k)) {
    c = water(px, k);
    if (bar(px, k) > 0.5) {
      c = vec3<f32>(0.86, 0.71, 0.48) * (0.92 + 0.08 * noise2(px / (12.0 * k)));
    }
  } else {
    c = sand(px, k);
  }
  // the paper's tooth and fibre, under the stand's two lamps
  let tp = px / k;
  let tooth = noise2(tp * 0.9) * 0.5 + noise2(tp * 0.31 + 7.0) * 0.5;
  c = c * (0.95 + 0.08 * tooth);
  let uv = px / s.size;
  let pool = length((uv - vec2<f32>(0.5, 0.45)) * vec2<f32>(1.0, 0.6));
  return c * (1.04 - 0.22 * pool * pool);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let k = max(s.ppp, 1.0);
  let e = s.frame;
  let moving = 1.0 - s.still;
  let weave = (vec2<f32>(hash2(vec2<f32>(e, 1.7)), hash2(vec2<f32>(e, 5.3))) - 0.5) * vec2<f32>(1.0, 1.4) * k * moving;
  let px = i.uv * s.size + weave;
  var c = photograph(px, k);
  // the ink on the strip
  let n = textureSampleLevel(ink, samp, px / s.size, 0.0);
  c = c * (1.0 - n.a * 0.93) + n.rgb * 0.93;
  // the print: Eastmancolor-ish warmth and a little more colour than life
  let l = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  c = mix(vec3<f32>(l), c, 1.12);
  c = c * vec3<f32>(1.03, 1.0, 0.95);
  c = c * (1.0 + (hash2(vec2<f32>(e, 9.1)) - 0.5) * 0.035 * moving);
  // grain: each dye layer its own, new every frame
  let gq = floor(px / (1.25 * k));
  let g = vec3<f32>(hash2(gq + vec2<f32>(e * 1.37, 0.0)), hash2(gq + vec2<f32>(3.1, e * 0.71)), hash2(gq * 1.3 + e)) - 0.5;
  c = c + g * 0.065 * (0.4 + moving * 0.6);
  // dust on the print: dark specks, a few a frame
  for (var d = 0; d < 3; d = d + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(d) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(d) + 2.0)), hash2(vec2<f32>(f32(d) + 4.0, e))) * s.size;
    let rad = (1.0 + 2.4 * hash2(vec2<f32>(e, f32(d) * 7.0))) * k;
    let on = select(0.0, 1.0, h > 0.7) * moving;
    c = mix(c, c * 0.2, on * clamp(1.5 - length(px - at) / rad, 0.0, 1.0));
  }
  // the projector's light falling off to the corners
  let v = (i.uv - 0.5) * vec2<f32>(1.0, 0.75);
  c = c * (1.0 - 0.45 * dot(v, v));
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
