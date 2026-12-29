// The stand shot on black-and-white negative and printed, at a silent film's sixteen frames a second: the
// negative's grey read one cell a pixel through a lens a little soft, then the positive's curve, its grain
// new each frame, the lamp's fall-off to the corners, the frame weaving in the gate, the hand-cranked
// exposure flickering (kept to ±1.5%: more, changing sixteen times a second, counts as flashes), dust white
// and black, now and then a scratch.
// p.a: the weave (x, y px), the flicker, a scratch's x (px, below 0 none).

@fragment fn fs_surface(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  // (a cell may be more than a pixel on a tall phone: the film's grid is held to 2048 along its long side)
  let c = vec2<i32>(floor(fc.xy * p.cell));
  let m = vec2<i32>(textureDimensions(src)) - 1;
  let s = textureLoad(src, clamp(c, vec2<i32>(0), m), 0).rgb;
  let n = textureLoad(src, clamp(c + vec2<i32>(1, 0), vec2<i32>(0), m), 0).rgb
        + textureLoad(src, clamp(c - vec2<i32>(1, 0), vec2<i32>(0), m), 0).rgb
        + textureLoad(src, clamp(c + vec2<i32>(0, 1), vec2<i32>(0), m), 0).rgb
        + textureLoad(src, clamp(c - vec2<i32>(0, 1), vec2<i32>(0), m), 0).rgb;
  let g = 0.6 * s + 0.1 * n;
  return vec4<f32>(dot(g, vec3<f32>(0.3333)), 0.0, 0.0, 1.0);
}

fn speck(fc: vec2<f32>, k: f32, scale: f32) -> f32 {
  let d = p.drawing;
  let on = step(hash(vec2<f32>(d, k + 50.0)), 0.4);
  let c = vec2<f32>(hash(vec2<f32>(d, k)), hash(vec2<f32>(k, d + 3.0))) * p.size;
  let r = (0.8 + 2.4 * hash(vec2<f32>(d + k, 9.0))) * scale;
  let e = length((fc - c) * vec2<f32>(1.0, 0.7 + 0.6 * hash(vec2<f32>(k, d))));
  return on * (1.0 - smoothstep(r * 0.6, r, e));
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let scale = max(p.size.x, p.size.y) / 700.0;
  let uv = (fc.xy + p.a.xy) / (p.grid * p.cell);
  var v = textureSample(src, lin, uv).r;
  let s = v * v * (3.0 - 2.0 * v);
  v = 0.03 + 0.94 * mix(v, s, 0.7);
  v = v * (1.0 + p.a.z);
  let r = (fc.xy / p.size - 0.5) * vec2<f32>(1.0, 0.8);
  v = v * (1.0 - 0.38 * dot(r, r));
  let gq = floor(fc.xy / max(1.0, scale * 0.5));
  let g = hash(gq + vec2<f32>(p.drawing * 1.37, p.drawing * 0.71)) + hash(gq * 1.7 + p.drawing) - 1.0;
  v = v + g * (0.035 + 0.16 * v * (1.0 - v));
  var white = 0.0;
  var black = 0.0;
  for (var k = 0; k < 4; k++) {
    white = max(white, speck(fc.xy, f32(k), scale));
    black = max(black, speck(fc.xy, f32(k) + 20.0, scale * 0.8));
  }
  v = mix(v, 0.8, white * 0.7);
  v = mix(v, 0.04, black * 0.8);
  if (p.a.w > 0.0) {
    let sx = p.a.w + 1.5 * scale * sin(fc.y * 0.01 + p.drawing);
    let ln = 1.0 - smoothstep(0.4 * scale, 0.9 * scale, abs(fc.x - sx));
    v = mix(v, 0.75, ln * 0.35);
  }
  v = clamp(v, 0.0, 1.0);
  return vec4<f32>(v * vec3<f32>(1.0, 0.985, 0.955), 1.0);
}
