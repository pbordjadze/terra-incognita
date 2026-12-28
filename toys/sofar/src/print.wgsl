// The print (look.rs): the exposure as the camera's lens took it (drawn at half size, so a little soft),
// printed at full size on black-and-white stock: the stock's curve, a toe in the shadows and a shoulder in
// the lights; silver grain new every exposure, strongest in the mid-greys; the frame weaving in the gate;
// the lamps' flicker held to ±1.5% (WCAG 2.3.1, toy_kit::flashes); dust, white on the negative, black on
// the print; the corners' fall-off.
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

@fragment fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
  let fc = pos.xy;
  let size = p.a.xy;
  let d = p.a.z;
  let k = p.b.w;
  let uv = (fc + p.b.xy) / size;
  var v = textureSampleLevel(src, lin, uv, 0.0).r;
  let s = v * v * (3.0 - 2.0 * v);
  v = 0.02 + 0.96 * mix(v, s, 0.55);
  v = v * (1.0 + p.a.w);
  let gq = floor(fc / max(1.0, k * 0.5));
  let g = hash(gq + vec2<f32>(d * 1.37, d * 0.71)) + hash(gq * 1.7 + d) - 1.0;
  v = v + g * (0.03 + 0.14 * v * (1.0 - v)) * (1.0 - p.b.z * 0.6);
  if (p.b.z < 0.5) {
    var white = 0.0;
    var black = 0.0;
    for (var i = 0; i < 4; i++) {
      white = max(white, speck(fc, f32(i), k, d));
      black = max(black, speck(fc, f32(i) + 20.0, k * 0.8, d));
    }
    v = mix(v, 0.85, white * 0.7);
    v = mix(v, 0.04, black * 0.8);
  }
  v = clamp(v, 0.0, 1.0);
  return vec4<f32>(v * vec3<f32>(1.0, 0.99, 0.972), 1.0);
}
