// The print: each exposure of the stand as 35 mm colour negative printed onto positive film, the way a
// 1964 short reached the screen: the lens a little soft, the print's curve (a toe in the shadows, the
// lights held back), its dye clouds of grain new every exposure, the stand's lamps falling off to the
// corners, the frame weaving a little in the gate, the exposure flickering a hair, now and then dust.

struct P { size: vec2<f32>, ppp: f32, exposure: f32, gate: vec4<f32> };
@group(0) @binding(0) var<uniform> p: P;
@group(0) @binding(1) var src: texture_2d<f32>;
@group(0) @binding(2) var lin: sampler;

@vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

fn hash(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }

fn speck(fc: vec2<f32>, k: f32, scale: f32) -> f32 {
  let d = p.exposure;
  let on = step(hash(vec2<f32>(d, k + 50.0)), 0.3);
  let c = vec2<f32>(hash(vec2<f32>(d, k)), hash(vec2<f32>(k, d + 3.0))) * p.size;
  let r = (0.7 + 2.0 * hash(vec2<f32>(d + k, 9.0))) * scale;
  let e = length((fc - c) * vec2<f32>(1.0, 0.7 + 0.6 * hash(vec2<f32>(k, d))));
  return on * (1.0 - smoothstep(r * 0.6, r, e));
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let scale = p.size.x / 400.0;
  let px = 1.0 / p.size;
  let uv = (fc.xy + p.gate.xy) * px;
  // the lens: a touch soft
  var c = textureSample(src, lin, uv).rgb * 0.6;
  c += textureSample(src, lin, uv + vec2<f32>(px.x, 0.0)).rgb * 0.1;
  c += textureSample(src, lin, uv - vec2<f32>(px.x, 0.0)).rgb * 0.1;
  c += textureSample(src, lin, uv + vec2<f32>(0.0, px.y)).rgb * 0.1;
  c += textureSample(src, lin, uv - vec2<f32>(0.0, px.y)).rgb * 0.1;
  // the print's curve, each dye layer its own, a little warm in the lights
  let s = c * c * (3.0 - 2.0 * c);
  c = 0.02 + 0.96 * mix(c, s, 0.35);
  c = c * vec3<f32>(1.02, 1.0, 0.95);
  c = c * (1.0 + p.gate.z);
  // the lamps over the stand: brightest in the middle
  let r = (fc.xy / p.size - 0.5) * vec2<f32>(1.0, 0.7);
  c = c * (1.0 - 0.28 * dot(r, r));
  // grain: dye clouds a pixel or two across, new each exposure, strongest in the mid-tones
  let gq = floor(fc.xy / max(1.0, scale * 0.5));
  let e = p.exposure;
  let g = vec3<f32>(
    hash(gq + vec2<f32>(e * 1.37, e * 0.71)),
    hash(gq * 1.3 + vec2<f32>(e * 0.53, 2.0)),
    hash(gq * 1.7 + vec2<f32>(3.0, e * 0.91))) - 0.5;
  let lum = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  c = c + (g * 0.5 + (g.x + g.y + g.z) * 0.25) * (0.03 + 0.1 * lum * (1.0 - lum));
  // dust: on the print, dark; on the negative, light; not when the reader asked for stillness
  var dark = 0.0;
  var light = 0.0;
  if (p.gate.w < 0.5) {
    for (var k = 0; k < 3; k++) {
      dark = max(dark, speck(fc.xy, f32(k), scale));
      light = max(light, speck(fc.xy, f32(k) + 20.0, scale * 0.8));
    }
  }
  c = mix(c, vec3<f32>(0.05, 0.04, 0.05), dark * 0.7);
  c = mix(c, vec3<f32>(0.95, 0.93, 0.85), light * 0.5);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
