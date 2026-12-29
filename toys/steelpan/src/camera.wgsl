// The camera: each drawing photographed on 16 mm colour stock. The gate weaves a little from shot to shot
// (each frame is a new placing of the film; D'Avino's set was lit and shot again after every painting), the
// bulb's light breathes, the grain is new each frame, and the print is warm and dense in its blacks.
// p0: the weave (px), the frame's number, the flicker; p1.x: still (reduce motion), p1.y: pixels a point.

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let still = u.p1.x;
  let q = px + u.p0.xy * (1.0 - still);
  let uv = clamp(q / u.size, vec2<f32>(0.0), vec2<f32>(1.0));
  var c = textureSampleLevel(tex, samp, uv, 0.0).rgb;
  // the print: a gentle S, the blacks dense, the colours a touch warm and saturated
  let l = dot(c, vec3<f32>(0.3, 0.59, 0.11));
  c = mix(vec3<f32>(l), c, 1.12);
  c = c * vec3<f32>(1.03, 1.0, 0.94);
  c = c * c * (3.0 - 2.0 * c);
  c = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
  // the light's breath, and the lens's fall-off at the corners
  c *= u.p0.w;
  let v = (px / u.size - 0.5) * vec2<f32>(1.0, u.size.y / u.size.x);
  c *= 1.0 - 0.28 * dot(v, v);
  // grain: new every frame, in clumps a couple of points across
  let gp = floor(px / max(u.p1.y * 0.9, 1.0));
  let g = hash2(gp + vec2<f32>(u.p0.z * 7.31, u.p0.z * 3.17)) - 0.5;
  c += g * 0.055 * (1.0 - still * 0.6) * (0.4 + 0.6 * (1.0 - l));
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
