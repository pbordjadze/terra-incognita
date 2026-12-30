// The camera and the print: the set as 35 mm colour film saw it, a frame at a time at 24 a second. The
// lens a little soft, the lamps' highlights haloed warm in the emulsion, the print's blacks lifted and its
// colours warm, the grain new each frame, the gate's small weave, the lamps' flicker, the corners darker.
//
// p0: x the frame's number, y its flicker, z the exposure (a splice dips it, the payoff opens it), w still
// p1: x pixels a point

fn grab(uv: vec2<f32>) -> vec3<f32> { return textureSampleLevel(tex, samp, uv, 0.0).rgb; }

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let fr = u.p0.x;
  let moving = 1.0 - u.p0.w;
  // the gate's weave: the frame sits a little differently each time
  let weave = (vec2<f32>(hash2(vec2<f32>(fr, 3.1)), hash2(vec2<f32>(fr, 7.7))) - 0.5) * 0.9 * u.p1.x * moving;
  let uv = (px + weave) / u.size;
  let o = u.p1.x / u.size;
  var c = grab(uv) * 0.5 + (grab(uv + vec2<f32>(o.x, 0.0)) + grab(uv - vec2<f32>(o.x, 0.0)) + grab(uv + vec2<f32>(0.0, o.y)) + grab(uv - vec2<f32>(0.0, o.y))) * 0.125;
  // halation: the brightest light spreads in the emulsion, warm
  var glow = vec3<f32>(0.0);
  for (var i = 0; i < 6; i = i + 1) {
    let a = f32(i) * 1.047 + 0.3;
    let s = grab(uv + vec2<f32>(cos(a), sin(a)) * o * 7.0);
    glow = glow + max(s - vec3<f32>(0.82), vec3<f32>(0.0));
  }
  c = c + glow * vec3<f32>(0.5, 0.28, 0.16) * 0.35;
  c = c * u.p0.z * u.p0.y;
  // the print: a soft toe, warm, the greens held back
  let luma = dot(c, vec3<f32>(0.3, 0.59, 0.11));
  c = mix(vec3<f32>(luma), c, 0.9);
  c = c * vec3<f32>(1.03, 1.0, 0.94);
  c = c / (1.0 + 0.18 * c);
  c = vec3<f32>(0.035, 0.03, 0.04) + c * 0.98;
  // grain, coarser in the shadows
  let g = hash2(floor(px / max(u.p1.x * 0.9, 1.0)) + vec2<f32>(fr * 13.7, fr * 3.3)) - 0.5;
  c = c + g * (0.05 - 0.025 * luma) * (0.4 + 0.6 * moving);
  // the corners
  let q = px / u.size - vec2<f32>(0.5);
  c = c * (1.0 - 0.55 * dot(q * vec2<f32>(1.1, 0.8), q * vec2<f32>(1.1, 0.8)));
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
