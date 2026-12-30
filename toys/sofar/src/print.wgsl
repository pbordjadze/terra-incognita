// The bench and the print (look.rs), after R. W. Wood's sound-wave photographs (1899-1900), Toepler's
// method: the illuminating spark's light passes the test field (scene.wgsl), fills the circle of a large
// lens and is brought to a point, where a knife edge cuts most of it off. Light the field's density has
// bent one way passes the edge, the other way is cut: so a slope of density shows light on one side and
// shade on the other, and a sound wave "a circle of light and shade". The camera's focus a little off
// the field adds the shadowgraph's part (the second derivative: a thin bright and dark seam on every
// wave). What is opaque is black, its edge picked out by the light it diffracts past the knife; a spark
// in the field shines by itself. Outside the lens's circle no light comes.
// Then the plate: each spark is one exposure, under 1/50,000 s, so nothing blurs; the dry plate's curve,
// its grain new every exposure, the spark a shade brighter or dimmer each time (held to ±1.5%, WCAG
// 2.3.1, toy_kit::flashes); the plates printed in order on a film strip and projected, weaving a little
// in the gate, with dust.
// p.a: size (px), exposure, flicker; p.b: weave (px), steady, px a point.

struct P { a: vec4<f32>, b: vec4<f32> };
@group(0) @binding(0) var<uniform> p: P;
@group(0) @binding(1) var lin: sampler;
@group(0) @binding(2) var src: texture_2d<f32>;

@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4<f32> {
  let q = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  return vec4<f32>(q, 0.0, 1.0);
}

fn hash(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }

fn speck(fc: vec2<f32>, k: f32, scale: f32, d: f32) -> f32 {
  let on = step(hash(vec2<f32>(d, k + 50.0)), 0.35);
  let c = vec2<f32>(hash(vec2<f32>(d, k)), hash(vec2<f32>(k, d + 3.0))) * p.a.xy;
  let r = (0.7 + 2.0 * hash(vec2<f32>(d + k, 9.0))) * scale;
  return on * (1.0 - smoothstep(r * 0.6, r, length(fc - c)));
}

// The knife edge's direction (across it the light is cut), and how much of the spark's image it leaves.
const KNIFE: vec2<f32> = vec2<f32>(0.6, -0.8);
const LEFT: f32 = 0.22;
// How far a slope of density moves the spark's image at the knife, against the image's height.
const SEA_BEND: f32 = 2.6;
const AIR_BEND: f32 = 3.2;
// The camera's focus a little off the field: how much of the shadowgraph's seam shows.
const DEFOCUS: f32 = 0.45;

@fragment fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
  let fc = pos.xy;
  let size = p.a.xy;
  let d = p.a.z;
  let k = p.b.w;
  let uv = (fc + p.b.xy) / size;
  let texel = 1.0 / vec2<f32>(textureDimensions(src));
  let c = textureSampleLevel(src, lin, uv, 0.0);
  let ex = textureSampleLevel(src, lin, uv + vec2<f32>(texel.x, 0.0), 0.0);
  let wx = textureSampleLevel(src, lin, uv - vec2<f32>(texel.x, 0.0), 0.0);
  let ny = textureSampleLevel(src, lin, uv + vec2<f32>(0.0, texel.y), 0.0);
  let sy = textureSampleLevel(src, lin, uv - vec2<f32>(0.0, texel.y), 0.0);
  // the slopes of density (per scene pixel), and their curvature
  let sea_g = vec2<f32>(ex.r - wx.r, ny.r - sy.r) * 0.5;
  let air_g = vec2<f32>(ex.a - wx.a, ny.a - sy.a) * 0.5;
  let air_l = ex.a + wx.a + ny.a + sy.a - 4.0 * c.a;
  // the light past the knife
  let bend = dot(sea_g * SEA_BEND + air_g * AIR_BEND, KNIFE);
  var v = clamp(LEFT + bend, 0.0, 1.0);
  v = v * (1.0 - DEFOCUS * clamp(air_l * 3.0, -1.0, 1.0));
  // opaque: black, but its edge diffracts light past the knife
  let op_g = length(vec2<f32>(ex.g - wx.g, ny.g - sy.g));
  v = v * (1.0 - c.g) + 0.55 * clamp(op_g, 0.0, 1.0);
  // what shines by itself
  v = v + c.b;
  // the circle of the lens, and the bright ring of its rim's diffraction
  let mid = size * vec2<f32>(0.5, 0.5);
  let rad = 0.5 * max(size.y * 0.96, size.x * 0.75);
  let rr = length(fc - mid) / rad;
  v = v * (1.0 - smoothstep(0.985, 1.0, rr)) * (1.0 - 0.18 * rr * rr);
  v = v + 0.1 * exp(-abs(rr - 0.992) * rad / (1.5 * k));
  // the spark's light this exposure
  v = v * 0.85 * (1.0 + p.a.w);
  // the dry plate and the print: a toe in the shadows, a shoulder in the lights
  let s = clamp(v, 0.0, 1.0);
  v = 0.015 + 0.97 * mix(s, s * s * (3.0 - 2.0 * s), 0.5);
  let gq = floor(fc / max(1.0, k * 0.5));
  let g = hash(gq + vec2<f32>(d * 1.37, d * 0.71)) + hash(gq * 1.7 + d) - 1.0;
  v = v + g * (0.025 + 0.12 * v * (1.0 - v)) * (1.0 - p.b.z * 0.6);
  if (p.b.z < 0.5) {
    var white = 0.0;
    var black = 0.0;
    for (var i = 0; i < 4; i++) {
      white = max(white, speck(fc, f32(i), k, d));
      black = max(black, speck(fc, f32(i) + 20.0, k * 0.8, d));
    }
    v = mix(v, 0.8, white * 0.6);
    v = mix(v, 0.03, black * 0.8);
  }
  v = clamp(v, 0.0, 1.0);
  // (a silver print's warm black)
  return vec4<f32>(v * vec3<f32>(1.0, 0.985, 0.955), 1.0);
}
