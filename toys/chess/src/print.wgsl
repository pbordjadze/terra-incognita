// The rostrum camera's black-and-white 16 mm, printed (toy_kit::film). Each exposure of the table is read
// as the grey the negative saw (one cell a pixel) through a lens a touch soft, then printed: the
// positive's curve, grain new every exposure, the lamps falling off to the corners, the frame weaving in
// the gate, the lamps' slight flicker, dust now and then. p.a: the weave (x, y px), the flicker, and
// whether to hold still (1: Reduce Motion: no weave, no new grain).

@fragment fn fs_surface(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  // a cell is `p.cell` px of the scene (more than one where the screen is long for the texture's limit)
  let uv = fc.xy * p.cell / p.size;
  let e = vec2<f32>(p.cell, p.cell) / p.size;
  let s = textureSample(src, lin, uv).rgb;
  let n = textureSample(src, lin, uv + vec2<f32>(e.x, 0.0)).rgb
        + textureSample(src, lin, uv - vec2<f32>(e.x, 0.0)).rgb
        + textureSample(src, lin, uv + vec2<f32>(0.0, e.y)).rgb
        + textureSample(src, lin, uv - vec2<f32>(0.0, e.y)).rgb;
  let g = 0.68 * s + 0.08 * n;
  // panchromatic stock: the greys as the eye has them
  return vec4<f32>(dot(g, vec3<f32>(0.3, 0.59, 0.11)), 0.0, 0.0, 1.0);
}

fn speck(fc: vec2<f32>, k: f32, scale: f32, d: f32) -> f32 {
  let on = step(hash(vec2<f32>(d, k + 50.0)), 0.3);
  let c = vec2<f32>(hash(vec2<f32>(d, k)), hash(vec2<f32>(k, d + 3.0))) * p.size;
  let r = (0.7 + 2.0 * hash(vec2<f32>(d + k, 9.0))) * scale;
  let e = length((fc - c) * vec2<f32>(1.0, 0.6 + 0.8 * hash(vec2<f32>(k, d))));
  return on * (1.0 - smoothstep(r * 0.5, r, e));
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let scale = p.size.x / 400.0;
  let uv = (fc.xy + p.a.xy) / (p.grid * p.cell);
  var v = textureSample(src, lin, uv).r;
  // the print: the base's fog under the shadows, a soft shoulder in the lights
  let s = v * v * (3.0 - 2.0 * v);
  v = 0.04 + 0.92 * mix(v, s, 0.55);
  v = v * (1.0 + p.a.z);
  let r = (fc.xy / p.size - 0.5) * vec2<f32>(1.0, 0.7);
  v = v * (1.0 - 0.28 * dot(r, r));
  // grain: new each exposure (held while still), strongest in the mid-greys
  let d = select(p.drawing, 1.0, p.a.w > 0.5);
  let gq = floor(fc.xy / max(1.0, scale * 0.5));
  let g = hash(gq + vec2<f32>(d * 1.37, d * 0.71)) + hash(gq * 1.7 + d) - 1.0;
  v = v + g * (0.035 + 0.12 * v * (1.0 - v));
  var white = 0.0;
  var black = 0.0;
  for (var k = 0; k < 3; k++) {
    white = max(white, speck(fc.xy, f32(k), scale, d));
    black = max(black, speck(fc.xy, f32(k) + 20.0, scale * 0.8, d));
  }
  v = mix(v, 0.9, white * 0.6);
  v = mix(v, 0.06, black * 0.7);
  v = clamp(v, 0.0, 1.0);
  // a neutral print, a breath warm in the lights
  return vec4<f32>(v * vec3<f32>(1.0, 0.99, 0.965), 1.0);
}
