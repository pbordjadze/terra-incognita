// The stand shot on 16 mm colour reversal film and projected: the lamps' colour (warm at dawn; a deep blue
// filter for the night, as day-for-night was shot), a lens a little soft, the reversal stock's steep curve
// and saturated dyes, its grain three dye layers deep and new every frame, the frame weaving in the gate,
// the exposure flickering a little as a hand-set stand's did, dust (dark on a reversal original), now and
// then a fine scratch through the emulsion showing green.

struct P {
  size: vec2<f32>,
  ppp: f32,
  drawing: f32,
  // the lamps' colour and exposure
  lamp: vec4<f32>,
  // the weave (x, y px), the flicker, a scratch's x (px, below 0 none)
  gate: vec4<f32>,
};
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
  let d = p.drawing;
  let on = step(hash(vec2<f32>(d, k + 50.0)), 0.35);
  let c = vec2<f32>(hash(vec2<f32>(d, k)), hash(vec2<f32>(k, d + 3.0))) * p.size;
  let r = (0.7 + 2.2 * hash(vec2<f32>(d + k, 9.0))) * scale;
  let e = length((fc - c) * vec2<f32>(1.0, 0.7 + 0.6 * hash(vec2<f32>(k, d))));
  return on * (1.0 - smoothstep(r * 0.6, r, e));
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let scale = p.size.x / 400.0;
  let uv = (fc.xy + p.gate.xy) / p.size;
  let px = 1.0 / p.size;
  // the lens: the picture and a little of its neighbours
  var c = textureSample(src, lin, uv).rgb * 0.64;
  c += (textureSample(src, lin, uv + vec2<f32>(px.x, 0.0)).rgb + textureSample(src, lin, uv - vec2<f32>(px.x, 0.0)).rgb
      + textureSample(src, lin, uv + vec2<f32>(0.0, px.y)).rgb + textureSample(src, lin, uv - vec2<f32>(0.0, px.y)).rgb) * 0.09;
  // the lamps and the filter
  c = c * p.lamp.rgb * p.lamp.a * (1.0 + p.gate.z);
  // reversal stock: a steep curve, deep blacks, the dyes a little richer than the page
  let l = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  c = mix(vec3<f32>(l), c, 1.18);
  c = clamp(c, vec3<f32>(0.0), vec3<f32>(1.2));
  c = c * c * (3.0 - 2.0 * c) * 0.55 + c * 0.45;
  // the light falling off to the corners
  let r = (fc.xy / p.size - 0.5) * vec2<f32>(1.0, 0.7);
  c = c * (1.0 - 0.42 * dot(r, r));
  // grain: three dye layers, clumps a pixel or two across, new each frame
  let gq = floor(fc.xy / max(1.0, scale * 0.5));
  let d = p.drawing;
  let g = vec3<f32>(
    hash(gq + vec2<f32>(d * 1.37, d * 0.71)),
    hash(gq * 1.13 + vec2<f32>(d * 0.53, 7.0 + d)),
    hash(gq * 0.87 + vec2<f32>(3.0 + d * 1.91, d))
  ) - 0.5;
  let lum = dot(c, vec3<f32>(0.33));
  c = c + g * (0.05 + 0.16 * lum * (1.0 - lum));
  // dust: dark specks on the reversal original
  var dust = 0.0;
  for (var k = 0; k < 4; k++) {
    dust = max(dust, speck(fc.xy, f32(k), scale));
  }
  c = mix(c, vec3<f32>(0.03, 0.025, 0.02), dust * 0.8);
  if (p.gate.w > 0.0) {
    let sx = p.gate.w + 1.5 * scale * sin(fc.y * 0.01 + d);
    let line = 1.0 - smoothstep(0.3 * scale, 0.8 * scale, abs(fc.x - sx));
    c = mix(c, vec3<f32>(0.35, 0.75, 0.45), line * 0.35);
  }
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}

@fragment fn fs_blit(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  return textureLoad(src, vec2<i32>(fc.xy), 0);
}
