// The print: each exposure of the stand on black-and-white negative, printed onto positive stock as a
// 1924 film reached the screen: the lens a little soft, the foil's highlights spreading a halo in the
// emulsion (halation), the print's curve (deep blacks, the whites held), silver grain new every frame, the
// lamp falling off to the corners, the frame weaving a hair in the gate, the exposure flickering a hair,
// now and then dust, and a fine scratch that runs down the print for a while and goes.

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

fn lum(uv: vec2<f32>) -> f32 {
  return dot(textureSampleLevel(src, lin, uv, 0.0).rgb, vec3<f32>(0.3, 0.59, 0.11));
}

fn speck(fc: vec2<f32>, k: f32, scale: f32) -> f32 {
  let d = p.exposure;
  let on = step(hash(vec2<f32>(d, k + 50.0)), 0.25);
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
  var l = lum(uv) * 0.6;
  l += lum(uv + vec2<f32>(px.x, 0.0)) * 0.1;
  l += lum(uv - vec2<f32>(px.x, 0.0)) * 0.1;
  l += lum(uv + vec2<f32>(0.0, px.y)) * 0.1;
  l += lum(uv - vec2<f32>(0.0, px.y)) * 0.1;
  // halation: light from the brightest pieces scattered back through the negative's base
  let r = 5.0 * scale * px;
  var halo = 0.0;
  for (var k = 0; k < 8; k++) {
    let a = f32(k) * 0.785398;
    let s = lum(uv + vec2<f32>(cos(a), sin(a)) * r);
    halo += max(s - 0.6, 0.0);
  }
  l = l + halo * 0.05;
  // the print's curve: a deep toe, the shoulder rolling the lights off
  var v = clamp(l, 0.0, 1.2);
  v = v * v * (3.0 - 2.0 * min(v, 1.0)) * 0.6 + v * 0.4;
  v = v * (1.0 + p.gate.z);
  // the projector's lamp, brightest in the middle
  let c = (fc.xy / p.size - 0.5) * vec2<f32>(1.0, 0.75);
  v = v * (1.0 - 0.32 * dot(c, c));
  // silver grain, new each frame, strongest in the mid-tones
  let gq = floor(fc.xy / max(1.0, scale * 0.45));
  let e = p.exposure;
  let g = hash(gq + vec2<f32>(e * 1.37, e * 0.71)) - 0.5;
  v = v + g * (0.025 + 0.12 * v * (1.0 - v));
  if (p.gate.w < 0.5) {
    // dust: dark on the print, light on the negative
    var dark = 0.0;
    var light = 0.0;
    for (var k = 0; k < 3; k++) {
      dark = max(dark, speck(fc.xy, f32(k), scale));
      light = max(light, speck(fc.xy, f32(k) + 20.0, scale * 0.8));
    }
    v = mix(v, 0.03, dark * 0.7);
    v = mix(v, 0.85, light * 0.45);
    // a scratch down the print: there for a run of frames, wandering a little, then gone
    let run = floor(e / 41.0);
    let sx = hash(vec2<f32>(run, 4.0)) * p.size.x + sin(fc.y * 0.004 + e * 0.3) * 2.0 * scale;
    let on = step(hash(vec2<f32>(run, 8.0)), 0.45);
    let line = 1.0 - smoothstep(0.3 * scale, 0.7 * scale, abs(fc.x - sx));
    v = mix(v, 0.8, line * on * 0.35);
  }
  v = clamp(v, 0.0, 1.0);
  // silver on a clear base, a breath warm under the arc
  let col = vec3<f32>(v, v * 0.985, v * 0.955);
  return vec4<f32>(col, 1.0);
}
