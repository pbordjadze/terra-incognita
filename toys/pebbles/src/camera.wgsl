// The camera and the print projected: the print (`tex`, made once a drawing by `print.wgsl`) on
// black-and-white 35 mm, a frame at a time. What comes from the process, not a filter:
//   each exposure (p0.z) a little lighter or darker than the last (p0.w), as single frames are; the film
//     sitting a little differently in the gate each drawing (p1.xy); reversal stock's curve; its grain new
//     each frame; a speck of dirt now and then; the projector's fall-off at the corners
// p1.z: 1 for Reduce Motion (no weave, no flicker); p1.w: pixels a point.

fn hq(p: vec2<f32>) -> f32 {
  var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
  p3 = p3 + dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

fn backdrop(px0: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let still = u.p1.z;
  let ppp = max(u.p1.w, 1.0);
  let e = u.p0.z;
  let px = px0 + u.p1.xy * (1.0 - still);
  var lum = textureSampleLevel(tex, samp, px / size, 0.0).r;
  // the exposure, the stock's curve
  lum = clamp(lum * u.p0.w, 0.0, 1.0);
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.85);
  // grain, new each frame
  let cell = floor(px0 / (1.1 * ppp));
  let gr = hq(cell + vec2<f32>(e * 7.13, e * 3.31)) + hq(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.05 * (0.4 + 2.0 * lum * (1.0 - lum)) * (1.0 - 0.6 * still);
  // a speck of dirt now and then
  let hsp = hq(vec2<f32>(e * 0.37, 1.0));
  let at = vec2<f32>(hq(vec2<f32>(e, 2.0)), hq(vec2<f32>(4.0, e))) * size;
  let dd = length(px0 - at) / ((1.5 + 2.5 * hq(vec2<f32>(e, 7.0))) * ppp);
  lum = mix(lum, lum * 0.2, select(0.0, 1.0, hsp > 0.85) * clamp(1.5 - dd, 0.0, 1.0) * (1.0 - still));
  // the projector's fall-off
  let uv = px0 / size;
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.8)) * 1.25;
  lum = lum * (1.0 - 0.3 * vig * vig * vig);
  // the print's warm black-and-white under the projector's lamp
  let col = vec3<f32>(lum * 1.03, lum * 0.985, lum * 0.92) + vec3<f32>(0.012, 0.01, 0.008);
  return vec4<f32>(col, 1.0);
}
