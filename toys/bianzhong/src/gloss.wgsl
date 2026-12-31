// The lacquer: the painted strokes (tex, premultiplied, on nothing) laid on a polished black ground, and
// the gloss over both. Lacquer is built up coat on coat and polished; the black ground is carbon black in
// lacquer over a wooden core, so where the light falls the grain of the wood shows faintly under it. The
// paint stands a little proud of the ground (lacquer and pigment are thick), so each stroke catches the
// light along its upper edge; the polished surface mirrors a soft window above.
// u.p0: time, points per pixel, motion (0 or 1), unused.

fn sq(x: f32) -> f32 { return x * x; }

fn grain(p: vec2<f32>) -> f32 {
  // a wooden core's grain: long fibres along x, wavering
  let q = vec2<f32>(p.x * 0.004, p.y * 0.09 + noise2(vec2<f32>(p.x * 0.002, p.y * 0.01)) * 3.0);
  return noise2(q) * 0.6 + noise2(q * 2.7) * 0.4;
}

fn paint_at(px: vec2<f32>) -> vec4<f32> {
  return textureSampleLevel(tex, samp, px / u.size, 0.0);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let ppp = max(u.p0.y, 1.0);
  let uv = px / u.size;
  // the ground: black, warm where it is thin
  let g = grain(px / ppp);
  var ground = vec3<f32>(0.030, 0.021, 0.016) + vec3<f32>(0.020, 0.011, 0.006) * g;
  // the paint, and its height: thick where its colour is full
  let c = paint_at(px);
  let d = 1.5 * ppp;
  let hx = paint_at(px + vec2<f32>(d, 0.0)).a - paint_at(px - vec2<f32>(d, 0.0)).a;
  let hy = paint_at(px + vec2<f32>(0.0, d)).a - paint_at(px - vec2<f32>(0.0, d)).a;
  // a stroke's brush ridges: fine lines along it, in the paint only
  let ridge = (noise2(px / ppp * vec2<f32>(0.9, 0.25)) - 0.5) * 0.10 * c.a;
  var col = ground * (1.0 - c.a) + c.rgb * (1.0 + ridge);
  // the window's light from above left: each stroke's lit edge
  let n = normalize(vec3<f32>(-hx * 1.6, -hy * 1.6, 1.0));
  let l = normalize(vec3<f32>(-0.35, -0.7, 0.62));
  let hlf = normalize(l + vec3<f32>(0.0, 0.0, 1.0));
  let spec = pow(max(dot(n, hlf), 0.0), 40.0);
  // the polished surface mirrors the window: a broad soft sheen, drifting slowly across the top
  let drift = u.p0.x * 0.006 * u.p0.z;
  let band = exp(-sq((uv.x * 0.8 + uv.y * 0.55 - 0.42 - 0.05 * sin(drift)) / 0.16));
  let sheen = band * 0.055 * (1.0 - 0.6 * uv.y);
  col = col + vec3<f32>(1.0, 0.94, 0.86) * (spec * 0.18 * (0.3 + c.a) + sheen);
  // the lacquer's own warmth over everything, and the edges dimmer
  let v = 1.0 - 0.35 * sq(length((uv - vec2<f32>(0.5, 0.45)) * vec2<f32>(1.1, 0.9)));
  col = col * v;
  return vec4<f32>(col, 1.0);
}
