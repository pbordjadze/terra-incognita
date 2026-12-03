// The stand, the strip and the print (camera.rs). Every frame:
//   the paper on the stand: the sky's coloured card (La Mort de Gandji's backgrounds run red, purple, blue
//     and off-white), the far bank, the near bank's sand and the river washed on in gouache (`paper`, from
//     the toy's grid of the water's colour), photographed under two lamps, the paper's tooth in it;
//   the ink drawn on the film strip itself (`ink`): pen lines, the figures, the scratches, over the
//     photograph, a little translucent as dye on celluloid is;
//   the print: colour film's grain new every frame, the frame weaving in the gate, the lamp's flicker,
//     dust and a few short-lived scratches, the projector's fall-off at the corners.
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
@group(0) @binding(1) var paper: texture_2d<f32>;
@group(0) @binding(2) var ink: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;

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
  // a storm's grey wash laid over the card where it rains
  let dx = (px.x / s.size.x - s.storm_x) * 2.2;
  // laid in two flat coats of grey with brushed edges, not sprayed
  let g = s.storm * exp(-dx * dx) + (noise2(px / (70.0 * k)) - 0.5) * 0.18;
  let grey = step(0.3, g) * 0.3 + step(0.7, g) * 0.15;
  c = mix(c, vec3<f32>(0.27, 0.27, 0.30), grey);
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

fn photograph(px: vec2<f32>, k: f32) -> vec3<f32> {
  var c: vec3<f32>;
  if (px.y < s.far_top) {
    c = sky(px, k);
  } else if (px.y < s.far_shore) {
    c = far_bank(px, k);
  } else if (px.y < near_edge(px.x, k)) {
    let w = textureSampleLevel(paper, samp, px / s.size, 0.0);
    c = w.rgb + vec3<f32>(0.30, 0.33, 0.27) * (1.0 - w.a);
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
  // scratches on the print, a few frames each (the emulsion scraped: pale lines, green-edged): each
  // lives four frames, wanders sideways as the strip runs past the burr, and runs part of the frame
  let run = floor(e / 4.0);
  let age = e - run * 4.0;
  for (var q = 0; q < 2; q = q + 1) {
    let r = vec2<f32>(run, f32(q) * 17.0);
    if (hash2(r + vec2<f32>(0.0, 4.0)) < 0.18 && moving > 0.5) {
      let sx = s.size.x * (0.05 + 0.9 * hash2(r + vec2<f32>(0.0, 5.0)))
        + age * (hash2(r + vec2<f32>(0.0, 6.0)) - 0.5) * 6.0 * k
        + sin(px.y * 0.011 + run) * 2.5 * k + (hash2(vec2<f32>(e, f32(q) + 7.0)) - 0.5) * 1.5 * k;
      let y0 = s.size.y * hash2(r + vec2<f32>(0.0, 8.0)) * 0.7;
      let y1 = y0 + s.size.y * (0.15 + 0.5 * hash2(r + vec2<f32>(0.0, 9.0)));
      let inside = step(y0, px.y) * step(px.y, y1);
      let dd = abs(px.x - sx);
      c = mix(c, vec3<f32>(0.85, 0.95, 0.80), (1.0 - smoothstep(0.3 * k, 0.8 * k, dd)) * 0.5 * inside);
    }
  }
  // the projector's light falling off to the corners
  let v = (i.uv - 0.5) * vec2<f32>(1.0, 0.75);
  c = c * (1.0 - 0.45 * dot(v, v));
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
