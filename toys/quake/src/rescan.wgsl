// rescan: a black-and-white camera pointed at the tube (its lens's halo round the bright traces, its tube's
// own 525-line raster, a little grain), then the colorizer: the camera's signal cut into levels, each keyed
// to a colour.
@group(0) @binding(1) var tube: texture_2d<f32>;

fn at(p: vec2<f32>) -> f32 {
  let s = vec2<i32>(u.screen.xy) - vec2<i32>(1);
  return textureLoad(tube, clamp(vec2<i32>(p), vec2<i32>(0), s), 0).r;
}

fn halo(p: vec2<f32>, r: f32) -> f32 {
  var h = 0.0;
  for (var i = 0; i < 8; i++) {
    let a = f32(i) * 0.785398 + 0.3;
    h += at(p + vec2<f32>(cos(a), sin(a)) * r);
  }
  return h / 8.0;
}

// the colorizer's keys: the faint black-level traces a deep blue, the ground green, the bright city a warm
// white, the lines thrown hardest a red
fn key(l: f32) -> vec3<f32> {
  if (l < 0.16) { return vec3<f32>(0.10, 0.16, 0.62); }
  if (l < 0.60) { return vec3<f32>(0.16, 0.86, 0.58); }
  if (l < 0.85) { return vec3<f32>(1.00, 0.86, 0.52); }
  return vec3<f32>(1.00, 0.36, 0.24);
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let ppp = u.screen.z;
  let p = fc.xy;
  let core = at(p) * 0.6 + (at(p + vec2<f32>(1.0, 0.0)) + at(p - vec2<f32>(1.0, 0.0))) * 0.2;
  let near = halo(p, 2.2 * ppp);
  let far = halo(p, 6.5 * ppp);
  var l = core + 0.22 * near + 0.10 * far;
  // the camera's own raster: 525 lines down the picture, faint
  let row = fc.y / u.screen.y * 525.0;
  l *= 0.9 + 0.1 * cos(row * 6.2831853);
  // the tube's grain, new each frame
  let g = hash(fc.xy + vec2<f32>(u.screen.w * 61.0, u.screen.w * 17.0)) - 0.5;
  l = max(l + g * 0.035 * min(l * 4.0, 1.0), 0.0);
  // the level decides the key; how bright it is in its key follows the signal
  let c = key(l) * clamp(l * 2.2, 0.0, 1.0);
  // the edges of the camera's field fall off
  let q = (fc.xy / u.screen.xy - 0.5) * 2.0;
  let vig = 1.0 - 0.22 * dot(q * q, vec2<f32>(0.6, 0.35));
  return vec4<f32>(c * vig, 1.0);
}
