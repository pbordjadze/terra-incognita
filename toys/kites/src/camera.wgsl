// The rostrum camera and the print: the board and its cels photographed under two lamps a frame at a time,
// printed on colour positive and projected. p0: the frame's weave (px x, y), its exposure, its number.
// p1: pixels a point, still (Reduce Motion), the print's fade, unused.

fn sq(x: f32) -> f32 { return x * x; }

fn grain(px: vec2<f32>, frame: f32) -> f32 {
  let g = hash2(floor(px / 1.6) + vec2<f32>(frame * 17.0, frame * 31.0));
  return g - 0.5;
}

// a speck of dust on the print: dark, small, a few a frame, never the same place twice
fn dust(px: vec2<f32>, frame: f32, ppp: f32) -> f32 {
  var d = 0.0;
  for (var k = 0; k < 3; k = k + 1) {
    let s = vec2<f32>(frame * 1.37 + f32(k) * 9.1, frame * 0.71 + f32(k) * 4.3);
    let at = vec2<f32>(hash2(s), hash2(s + vec2<f32>(3.1, 7.7))) * u.size;
    let r = (0.6 + 1.4 * hash2(s + vec2<f32>(5.5, 1.1))) * ppp;
    let on = step(0.55, hash2(s + vec2<f32>(8.8, 2.2)));
    d = max(d, on * (1.0 - smoothstep(r * 0.5, r, length(px - at))));
  }
  return d;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let weave = u.p0.xy;
  let expo = u.p0.z;
  let frame = u.p0.w;
  let ppp = u.p1.x;
  let still = u.p1.y;
  let uv = (px - weave) / u.size;
  var c = textureSample(tex, samp, clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0))).rgb;
  // the two lamps: a little warmer and brighter toward the middle of the field
  let m = uv - vec2<f32>(0.5, 0.5);
  let lamp = 1.0 - 0.16 * sq(length(m * vec2<f32>(1.2, 0.9)));
  c = c * lamp * expo;
  // the colour positive: its dyes' curve (a soft toe and shoulder), warm, the blacks a touch lifted
  c = c / (vec3<f32>(1.0) + 0.12 * c) * 1.12;
  c = mix(c, c * vec3<f32>(1.03, 0.99, 0.93), 0.7);
  c = vec3<f32>(0.035, 0.025, 0.03) + c * 0.95;
  let lum = dot(c, vec3<f32>(0.3, 0.59, 0.11));
  c = mix(vec3<f32>(lum), c, 1.06);
  // the print's grain, finer than the cel's paint
  let g = grain(px, select(frame, 0.0, still > 0.5));
  c = c + g * 0.035;
  c = mix(c, vec3<f32>(0.12, 0.08, 0.07), dust(px, frame, ppp) * 0.75 * (1.0 - still));
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
