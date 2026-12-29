// The black oilcloth and the paint on it. Industrial oilcloth: a cotton cloth coated in linseed-oil black,
// with a faint weave under its coat, a slight sheen, and here and there a crease. The paint (`tex`, laid by
// the brush) lies on it in one layer: where thin, the black shows through; where thick, it stands up and the
// courtyard's lamp catches its ridges. p0: ppp, time, the lamp's strength, still (1 when motion is reduced);
// p1: where the lamp hangs (0 to 1 across and down), and 1 when it is given.

fn weave(px: vec2<f32>, k: f32) -> f32 {
  let q = px / (2.6 * k);
  let a = sin(q.x * 3.14159) * sin(q.y * 3.14159);
  return a * 0.5 + 0.5;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let k = max(u.p0.x, 1.0);
  let uv = px / u.size;
  // the cloth: very nearly black, warm, its coat uneven at a large scale and its weave at a small one
  let blot = noise2(px / (90.0 * k)) * 0.6 + noise2(px / (23.0 * k)) * 0.4;
  var cloth = vec3<f32>(0.030, 0.027, 0.024) * (0.82 + 0.36 * blot);
  cloth = cloth * (0.93 + 0.1 * weave(px, k));
  // a crease where the cloth was folded on the shelf: a soft light ridge and its shadow
  let cr = abs(uv.y - 0.37 - 0.03 * sin(uv.x * 2.1));
  cloth = cloth + vec3<f32>(0.012, 0.011, 0.01) * exp(-cr * cr * 9000.0);
  // the lamp hangs over the middle of the table: its sheen on the oilcloth's coat
  // (p1.xy: where it hangs, over the end of the side to move, when p1.z says so)
  let at = select(vec2<f32>(0.55, 0.42), u.p1.xy, u.p1.z > 0.5);
  let d = (uv - at) * vec2<f32>(u.size.x / u.size.y, 1.0);
  let lamp = u.p0.z;
  let glow = exp(-dot(d, d) * 6.5) * lamp;
  cloth = cloth * (0.75 + 0.55 * glow) + vec3<f32>(0.018, 0.015, 0.011) * glow * (0.6 + 0.4 * blot);
  // the paint
  let paint = textureSample(tex, samp, uv);
  let e = vec2<f32>(1.0 / u.size.x, 1.0 / u.size.y) * 1.4;
  let ax = textureSample(tex, samp, uv + vec2<f32>(e.x, 0.0)).a - textureSample(tex, samp, uv - vec2<f32>(e.x, 0.0)).a;
  let ay = textureSample(tex, samp, uv + vec2<f32>(0.0, e.y)).a - textureSample(tex, samp, uv - vec2<f32>(0.0, e.y)).a;
  // the ridges of the paint, lit from the lamp above and to the left
  let relief = clamp(-(ax * 0.7 + ay * 0.7) * 0.9, -0.35, 0.35);
  // the end under the lamp warm and bright, the other in the room's dusk
  let shade = 0.64 + 0.48 * glow + relief * (0.5 + 0.5 * glow);
  var c = cloth * (1.0 - paint.a) + paint.rgb * shade;
  // the varnish's faint gloss on the paint where it is thick
  c = c + vec3<f32>(0.02, 0.018, 0.014) * paint.a * glow;
  return vec4<f32>(c, 1.0);
}
