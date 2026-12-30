// The farm's land as the wet plate took it: the sky burnt out white (collodion saw only blue, and the sky
// is all blue), far hills pale with their haze, the near fields dark in their strips along the slopes, a
// woodlot's crowns, and the barnyard's packed earth. Exposures (0 black, 1 white) in red; no dye.

struct U { a: vec4<f32>, b: vec4<f32>, c: vec4<f32>, d: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;

@vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

fn h1(x: f32) -> f32 { return fract(sin(x * 127.1) * 43758.5453); }
fn h2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn n1(x: f32) -> f32 {
  let i = floor(x); let f = fract(x); let w = f * f * (3.0 - 2.0 * f);
  return mix(h1(i), h1(i + 1.0), w);
}
fn n2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(h2(i), h2(i + vec2(1.0, 0.0)), w.x), mix(h2(i + vec2(0.0, 1.0)), h2(i + vec2(1.0, 1.0)), w.x), w.y);
}

// the view ray of a pixel, in the world
fn ray(px: vec2<f32>) -> vec3<f32> {
  let yaw = u.c.w; let pitch = u.d.x; let f = u.d.y;
  let sy = sin(yaw); let cy = cos(yaw); let sp = sin(pitch); let cp = cos(pitch);
  let fwd = vec3<f32>(sy * cp, sp, cy * cp);
  let right = vec3<f32>(cy, 0.0, -sy);
  let up = vec3<f32>(-sy * sp, cp, -cy * sp);
  let x = (px.x - u.d.z) / f;
  let y = -(px.y - u.d.w) / f;
  return normalize(fwd + right * x + up * y);
}

// a ridge's height above the yard (metres) round the view, by azimuth
fn ridge(a: f32, k: f32, seed: f32) -> f32 {
  let s = seed * 3.1 + k * 17.0;
  let r = n1(a * (3.0 + k) + s) * 0.65 + n1(a * (9.0 + 2.0 * k) + s * 1.7) * 0.25 + n1(a * 31.0 + s) * 0.1;
  return mix(16.0, 70.0 + 40.0 * k, r);
}

// strips farmed along the contour: a tone by where on the slope, the hedgerows between
fn strips(q: vec2<f32>, seed: f32) -> f32 {
  let v = q.y + 6.0 * sin(q.x * 0.013 + seed) + 3.0 * n1(q.x * 0.04);
  let band = floor(v / 7.0);
  let crop = h1(band + seed * 11.0);
  // corn and tobacco dark, wheat and stubble light, hay between
  var t = select(select(0.6, 0.34, crop < 0.66), 0.24, crop < 0.33);
  let edge = abs(fract(v / 7.0) - 0.5);
  t = mix(t, 0.12, smoothstep(0.47, 0.5, edge) * step(0.4, h1(band * 3.0 + floor(q.x / 40.0))));
  // the rows in the crops
  t *= 0.9 + 0.1 * sin(v * 5.0);
  return t;
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let px = fc.xy;
  let d = ray(px);
  let cam = u.c.xyz;
  let seed = u.a.w;
  let dusk = u.b.x;
  let yard = -1.9;
  let above = cam.y - yard;
  let az = atan2(d.x, d.z);
  let el = d.y / max(length(d.xz), 1e-4);
  var tone = 0.0;
  var haze = 0.0;
  // the ground, near: the yard and the field beyond the fence
  let t_ground = select(1e9, (yard - cam.y) / d.y, d.y < 0.0);
  let p = cam + d * t_ground;
  let dist = t_ground;
  // the woodlot behind, the hills beyond
  let wood_d = 260.0;
  let crowns = 0.72 + 0.28 * sqrt(abs(sin(az * (48.0 + 40.0 * n1(az * 2.0)) + 5.0 * n1(az * 11.0))));
  let wood = (6.0 + 20.0 * smoothstep(0.3, 0.7, n1(az * 4.0 + seed)) * crowns);
  let wood_e = (wood - above) / wood_d;
  if (dist < 120.0) {
    // packed earth, wheel ruts, grass at the edges, the fence's posts' line
    let g = n2(p.xz * 0.7) * 0.5 + n2(p.xz * 3.0) * 0.3 + n2(p.xz * 11.0) * 0.2;
    let grass = smoothstep(14.0, 30.0, length(p.xz - vec2<f32>(2.0, 8.0)) + 6.0 * n2(p.xz * 0.1));
    tone = mix(0.5 + 0.18 * g, 0.24 + 0.12 * g, grass);
    haze = dist / 900.0;
  } else if (dist < wood_d) {
    tone = strips(vec2<f32>(p.x * 2.0, p.z), seed);
    haze = dist / 700.0;
  } else if (el < wood_e) {
    // crowns, rounded, each tree a little lit on its sun side
    let q = vec2<f32>(az * 220.0, el * 400.0);
    let c = n2(q * 0.6) * 0.6 + n2(q * 2.2) * 0.4;
    tone = 0.1 + 0.16 * c;
    haze = 0.33;
  } else {
    var done = false;
    for (var k = 0; k < 3; k++) {
      let kd = f32(k);
      let dd = 900.0 * pow(2.2, kd);
      let e = (ridge(az, kd, seed) - above) / dd;
      if (!done && el < e) {
        let q = vec2<f32>(az * dd, (e - el) * dd * 4.0);
        tone = strips(q, seed + kd * 5.0);
        // a farmstead or a tree line here and there
        let spot = n2(vec2<f32>(az * dd * 0.02, (e - el) * dd * 0.08));
        tone = mix(tone, 0.12, smoothstep(0.78, 0.82, spot));
        haze = 0.45 + 0.17 * kd;
        done = true;
      }
    }
    if (!done) {
      // the sky: white where the plate saw it, a little less high up, the faintest clouds
      let hi = clamp(el * 1.6, 0.0, 1.0);
      tone = 0.97 - 0.1 * hi + 0.02 * n2(vec2<f32>(az * 6.0, el * 14.0));
      haze = 0.0;
    }
  }
  let hz = clamp(haze, 0.0, 0.85);
  tone = mix(tone, 0.92, hz);
  tone = tone * (1.0 - 0.45 * dusk);
  return vec4<f32>(clamp(tone, 0.0, 1.0), 0.5, 0.5, 1.0);
}
