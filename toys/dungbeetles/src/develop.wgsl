// The plate, developed and laid on a light box (plate.rs): the exposure each pixel got (the sky's in red,
// packed as E / (1 + E); the balls' trails and the veld in green; the beetles, balls, pile and the ink marks
// now in blue) through the emulsion's characteristic curve (Hurter and Driffield: density against the log of
// exposure, a toe, a straight line and a shoulder), its silver grain, the réseau's impressed lines, and the
// cloud that kept the sky's light off it. A negative: what got most light is darkest.
//
// u.p0: the cloud's middle and half-sizes (pixels); u.p1.x its angle, .y pixels a point, .z the réseau's
// spacing (pixels), .w whether a cloud is up.

fn sq(x: f32) -> f32 { return x * x; }

// a cumulus seen from below: lobes heaped along its path, billowed at the edge (in its own units, its
// half-sizes 1); x the signed distance to its edge (negative inside), y how deep inside
const LOBES = array<vec3<f32>, 7>(
  vec3<f32>(-0.58, 0.08, 0.40), vec3<f32>(-0.22, -0.12, 0.50), vec3<f32>(0.18, 0.04, 0.55),
  vec3<f32>(0.56, -0.10, 0.40), vec3<f32>(0.02, 0.30, 0.36), vec3<f32>(-0.36, -0.34, 0.28),
  vec3<f32>(0.40, 0.30, 0.30));

fn cloud(px: vec2<f32>) -> vec2<f32> {
  if (u.p1.w < 0.5) { return vec2<f32>(1.0, 0.0); }
  let a = u.p1.x;
  let q = px - u.p0.xy;
  let n = vec2<f32>((q.x * cos(a) + q.y * sin(a)) / u.p0.z, (-q.x * sin(a) + q.y * cos(a)) / u.p0.w);
  var d = 10.0;
  for (var i = 0; i < 7; i = i + 1) {
    let l = LOBES[i];
    let e = length(n - l.xy) - l.z;
    // a smooth union, so the lobes heap rather than overlap
    let h = clamp(0.5 + 0.5 * (d - e) / 0.12, 0.0, 1.0);
    d = mix(d, e, h) - 0.12 * h * (1.0 - h);
  }
  // its edge billowed at three sizes, the finest small and sharp, as a cumulus's cauliflower edge is
  let k = 1.0 / (40.0 * u.p1.y);
  d = d + (noise2(px * k) - 0.5) * 0.10 + (noise2(px * k * 3.1 + 5.0) - 0.5) * 0.05
    + (noise2(px * k * 9.0 + 11.0) - 0.5) * 0.02;
  return vec2<f32>(d, clamp(-d / 0.35, 0.0, 1.0));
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
  let cl = cloud(px);
  // a crisp edge: the cloud's limb is a few points wide, whatever its size
  let edge = 2.5 * u.p1.y / max(min(u.p0.z, u.p0.w), 1.0);
  let c = smoothstep(edge, -edge, cl.x);
  // the cloud hid the sky's light; its underside caught the town's, most where it is thick, in billows,
  // and its thin edge caught a little more where the light came through
  let billow = 0.6 * noise2(px / (34.0 * u.p1.y)) + 0.4 * noise2(px / (13.0 * u.p1.y) + 7.0);
  let lit = 0.10 + 0.55 * cl.y * billow + 0.12 * exp(-sq(cl.x / 0.012));
  sky = sky * (1.0 - c * 0.96) + c * lit;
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
