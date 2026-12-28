// The print: each exposure of the stand as 35 mm colour negative printed on positive stock, as a
// Brazilian feature of 1972 was. The lens a little soft; the print's curve (a toe in the shadows, a
// shoulder in the lights, colours a touch denser and warmer than the stand's); dye-cloud grain, new each
// exposure, a little different in each layer; the lamp's fall-off to the corners; the frame weaving in
// the gate; the lamp flickering a little; dust on the print now and then, black, a frame at a time.
// p0: weave (x, y px), flicker, exposure; p1: pixels a point, motion (0 with Reduce Motion).

fn hh(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }

fn dust(px: vec2<f32>, e: f32, k: f32, s: f32) -> f32 {
  let on = step(hh(vec2<f32>(e, k + 50.0)), 0.18);
  let c = vec2<f32>(hh(vec2<f32>(e, k)), hh(vec2<f32>(k, e + 3.0))) * u.size;
  let r = (0.6 + 1.8 * hh(vec2<f32>(e + k, 9.0))) * s;
  let d = length((px - c) * vec2<f32>(1.0, 0.6 + 0.8 * hh(vec2<f32>(k, e))));
  return on * (1.0 - smoothstep(r * 0.5, r, d));
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let ppp = max(u.p1.x, 1.0);
  let e = u.p0.w;
  let uv = (px + u.p0.xy) / u.size;
  let o = vec2<f32>(0.6 * ppp, 0.0) / u.size;
  let o2 = vec2<f32>(0.0, 0.6 * ppp) / u.size;
  var c = textureSampleLevel(tex, samp, uv, 0.0).rgb * 0.6;
  c = c + (textureSampleLevel(tex, samp, uv + o, 0.0).rgb + textureSampleLevel(tex, samp, uv - o, 0.0).rgb
         + textureSampleLevel(tex, samp, uv + o2, 0.0).rgb + textureSampleLevel(tex, samp, uv - o2, 0.0).rgb) * 0.1;
  // the print's curve, per layer
  let s = c * c * (3.0 - 2.0 * c);
  c = mix(c, s, 0.45);
  c = c * vec3<f32>(1.04, 0.985, 0.88) + vec3<f32>(0.016, 0.008, 0.012);
  c = c * (1.0 + u.p0.z);
  // the lamp's fall-off
  let r = (px / u.size - 0.5) * vec2<f32>(1.0, 0.7);
  c = c * (1.0 - 0.28 * dot(r, r));
  // grain: dye clouds a pixel or two across, new each exposure, strongest in the mid tones
  let gs = max(1.0, ppp * 0.5);
  let gq = floor(px / gs);
  let m = u.p1.y;
  let g = vec3<f32>(hh(gq + e * 1.37), hh(gq * 1.31 + e * 0.71 + 4.0), hh(gq * 0.87 + e * 1.11 + 9.0)) - 0.5;
  let gm = hh(floor(px / (gs * 2.0)) + e * 2.3) - 0.5;
  let mid = c * (1.0 - c);
  c = c + (g * 0.07 + gm * 0.05) * (0.25 + 2.2 * mid);
  // dust: a speck or two, one exposure each
  var black = 0.0;
  for (var k = 0; k < 3; k++) {
    black = max(black, dust(px, e, f32(k), ppp));
  }
  c = mix(c, vec3<f32>(0.06, 0.05, 0.05), black * 0.8 * m);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
