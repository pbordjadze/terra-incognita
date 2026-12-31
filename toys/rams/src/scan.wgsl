// The scanner: each painted sheet laid face down on the glass and read back in, then put in its place over
// the held ground. What comes from the process, not a filter:
//   the paper: a heavy cold-pressed sheet, its tooth fixed to the sheet; gouache dries matte and lies in
//     the paper's hollows, so the tooth shows as a faint stipple of lighter peaks in the paint
//   the glass: a flat, even light, a little cool, with no fall-off; the scanner's slight softness
//   the sheet's paper where the paint missed: warm cream, the paper's own colour
// p0.xy: unused; p1.z: pixels a point.

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.z, 1.0);
  let paint = textureSample(tex, samp, px / size);
  let paper = vec3<f32>(0.86, 0.80, 0.68);
  var c = paint.rgb + paper * (1.0 - paint.a);

  // the paper's tooth, in points so it is the same paper on every screen
  let tp = px / ppp;
  let tooth = noise2(tp * 0.9) * 0.55 + noise2(tp * 0.33 + vec2<f32>(7.0, 3.0)) * 0.3 + noise2(tp * 0.08) * 0.15;
  let peak = smoothstep(0.55, 0.85, tooth);
  c = c * (0.965 + 0.07 * peak);
  // the scanner's light: flat and a touch cool
  c = c * vec3<f32>(0.985, 0.99, 1.0);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
