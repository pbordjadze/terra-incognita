// The plate, developed and laid on a light box (plate.rs): the exposure each pixel got (the sky's in red,
// packed as E / (1 + E); the balls' trails and the veld in green; the beetles, balls, pile and the ink marks
// now in blue) through the emulsion's characteristic curve (Hurter and Driffield: density against the log of
// exposure, a toe, a straight line and a shoulder), its silver grain, the réseau's impressed lines, and the
// cloud that kept the sky's light off it. A negative: what got most light is darkest.
//
// u.p0: the cloud's middle and half-sizes (pixels); u.p1.x its angle, .y pixels a point, .z the réseau's
// spacing (pixels), .w whether a cloud is up.

fn sq(x: f32) -> f32 { return x * x; }

fn cloud(px: vec2<f32>) -> f32 {
  if (u.p1.w < 0.5) { return 0.0; }
  let a = u.p1.x;
  let q = px - u.p0.xy;
  let x = (q.x * cos(a) + q.y * sin(a)) / u.p0.z;
  let y = (-q.x * sin(a) + q.y * cos(a)) / u.p0.w;
  let wob = (noise2(px / (60.0 * u.p1.y)) - 0.5) * 0.35 + (noise2(px / (17.0 * u.p1.y)) - 0.5) * 0.12;
  let r = length(vec2<f32>(x, y)) + wob;
  return clamp(1.0 - (r - 0.55) / 0.45, 0.0, 1.0);
}

// density from exposure: a logistic in log10 E (fog 0.08, most 2.6)
fn density(e: f32) -> f32 {
  let x = log2(max(e, 1e-4)) * 0.30103;
  return 0.08 + 2.5 / (1.0 + exp(-3.1 * (x - 0.05)));
}

fn reseau(px: vec2<f32>) -> f32 {
  let s = u.p1.z;
  let q = (px - u.size * 0.5) / s;
  let d = min(abs(fract(q.x + 0.5) - 0.5), abs(fract(q.y + 0.5) - 0.5)) * s;
  let w = 0.45 * u.p1.y;
  return exp(-sq(d / w));
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let t = textureSampleLevel(tex, samp, px / u.size, 0.0);
  let packed = min(t.r, 0.995);
  var sky = packed / (1.0 - packed);
  let c = cloud(px);
  // the cloud hid the sky's light; its underside caught a little of the town's
  let lit = 0.04 + 0.16 * (0.65 * noise2(px / (46.0 * u.p1.y)) + 0.35 * noise2(px / (19.0 * u.p1.y) + 7.0));
  sky = sky * (1.0 - c * 0.93) + c * lit;
  let e = sky + t.g * 1.6 + t.b * 7.0 + reseau(px) * 0.8;
  var d = density(e);
  // the silver's grain: finer on the Special Rapid plates, clumping most in the middle tones
  let g = noise2(px * 0.62) * 0.6 + hash2(floor(px)) * 0.4;
  d = d * (0.9 + 0.2 * g) + 0.05 * (g - 0.5);
  // a few pinholes in the emulsion, and the light box's uneven opal glass
  let pc = floor(px / (9.0 * u.p1.y));
  let pq = (px / (9.0 * u.p1.y) - pc - 0.5) * 9.0;
  let pin = step(0.9985, hash2(pc)) * smoothstep(1.1, 0.5, length(pq));
  d = d * (1.0 - pin * 0.85);
  let m = px / u.size - 0.5;
  let lamp = 1.0 - 0.18 * dot(m, m) + 0.03 * (noise2(px / (240.0 * u.p1.y)) - 0.5);
  let glass = vec3<f32>(0.905, 0.895, 0.845) * lamp;
  // the silver image a hair warm: blue is held back most
  let tr = exp(-d * 2.302585 * vec3<f32>(1.0, 1.03, 1.08));
  return vec4<f32>(glass * tr, 1.0);
}
