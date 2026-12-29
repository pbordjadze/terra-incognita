// The set's flats, built once (and again when the screen changes shape): what a puppet studio would
// build and paint before the shooting starts and never touch again. Behind everything a painted
// backdrop, the sky and a far mountain in soft distemper; in front of it the Echowand itself, a relief
// flat of carved and plastered board, its limestone striped by water, its ledges set with little
// fir trees of bristle; at its foot cotton wool laid along the waterline for the morning mist.
// The lens is focused on the boatman, so all of this is a little soft (it is drawn at half size).
// Everything here is greys: the film is black and white.
//
// u.size: the target in px; u.k.x: the waterline's height on screen (s units, up); u.k.y: the seed of
// this set's paint (the same every time: a set is built once).

struct U { size: vec2<f32>, k: vec2<f32> };
@group(0) @binding(0) var<uniform> u: U;

fn sq(x: f32) -> f32 { return x * x; }

fn fbm(p: vec2<f32>) -> f32 {
  var a = 0.5;
  var q = p;
  var s = 0.0;
  for (var i = 0; i < 4; i = i + 1) {
    s = s + a * noise2(q);
    q = q * 2.03 + vec2<f32>(17.1, 3.7);
    a = a * 0.5;
  }
  return s;
}

// The wall's top edge: high at the right, falling to the left where the backdrop shows, with the
// fringe of bristle trees along it.
fn crest(x: f32) -> f32 {
  let ridge = 0.84 + 0.14 * smoothstep(-0.9, 0.5, x) + 0.05 * (fbm(vec2<f32>(x * 3.0, 0.5)) - 0.5);
  let trees = 0.028 * pow(noise2(vec2<f32>(x * 70.0, 2.0)), 3.0) + 0.012 * noise2(vec2<f32>(x * 160.0, 7.0));
  return ridge + trees;
}

// The carved relief of the rock face: height at a point (s units), for its light. Great buttresses and
// gullies running down it, fractures across them, and the plaster's lumps.
fn relief(p: vec2<f32>) -> f32 {
  let warp = vec2<f32>(0.25 * fbm(vec2<f32>(p.y * 1.5, 3.0)), 0.0);
  let pillars = fbm(vec2<f32>((p.x + warp.x) * 3.5, p.y * 0.45));
  let col = smoothstep(0.3, 0.7, pillars);
  let runnels = fbm(vec2<f32>(p.x * 26.0, p.y * 2.0));
  let crack = 1.0 - smoothstep(0.0, 0.05, abs(fract(p.y * 3.3 + 0.9 * fbm(vec2<f32>(p.x * 1.7, 9.0)) + 0.35 * p.x) - 0.5));
  return 0.4 * pillars + 0.35 * col + 0.22 * runnels - 0.08 * crack * step(0.45, noise2(vec2<f32>(p.x * 5.0, p.y * 3.0))) + 0.08 * fbm(p * 70.0);
}

fn shade(px: vec2<f32>) -> vec4<f32> {
  let half_h = u.size.y * 0.5;
  let s = vec2<f32>((px.x - u.size.x * 0.5) / half_h, -(px.y - half_h) / half_h);
  let yw = u.k.x;
  let top = crest(s.x);
  if (s.y > top) {
    // the painted backdrop: sky in thin distemper, brushed, and a far grey mountain
    var sky = 0.80 + 0.12 * (s.y - 0.7) - 0.05 * fbm(vec2<f32>(s.x * 3.0, s.y * 9.0));
    let peak = 0.84 + 0.13 * exp(-sq((s.x + 0.55) / 0.22)) + 0.025 * fbm(vec2<f32>(s.x * 6.0, 1.0));
    if (s.y < peak) {
      let snow = smoothstep(peak - 0.05, peak - 0.01, s.y) * step(0.5, fbm(vec2<f32>(s.x * 30.0, s.y * 12.0)) + 0.15);
      sky = mix(0.6 + 0.06 * fbm(s * 20.0), 0.86, snow * 0.7);
    }
    return vec4<f32>(vec3<f32>(sky), 1.0);
  }
  if (s.y < yw - 0.003) {
    // under the waterline the set has only the dark of the tank
    return vec4<f32>(vec3<f32>(0.04), 1.0);
  }
  // the wall: lit by the studio's key lamp from the upper left
  let e = 0.002;
  let h = relief(s);
  let hx = relief(s + vec2<f32>(e, 0.0)) - h;
  let hy = relief(s + vec2<f32>(0.0, e)) - h;
  let n = normalize(vec3<f32>(-hx / e * 0.035, -hy / e * 0.02, 1.0));
  let l = normalize(vec3<f32>(-0.55, 0.6, 0.58));
  let lit = 0.2 + 0.85 * max(dot(n, l), 0.0);
  // the limestone's paint: pale, with dark streaks run down from the ledges (black water stains)
  let streak = smoothstep(0.5, 0.75, fbm(vec2<f32>(s.x * 24.0 + 2.0 * fbm(vec2<f32>(s.y * 2.0, 1.0)), s.y * 0.7 + 3.0)));
  var albedo = 0.62 - 0.34 * streak - 0.12 * fbm(s * 5.0);
  // little firs of bristle stuck in clumps where the rock gives them a hold, and along the crest
  let green = smoothstep(0.55, 0.7, fbm(vec2<f32>(s.x * 6.0, s.y * 4.0) + 11.0)) + smoothstep(0.06, 0.0, top - s.y);
  let cell = vec2<f32>(s.x * 55.0, s.y * 30.0);
  let ci = floor(cell);
  let cf = fract(cell) - vec2<f32>(hash2(ci + 0.3), hash2(ci + 5.1)) * 0.5;
  let size = 0.6 + 0.9 * hash2(ci + vec2<f32>(u.k.y, 2.0));
  let tx = (cf.x - 0.25) / size;
  let ty = (cf.y + 0.1) / size;
  let has = step(0.35, hash2(ci + vec2<f32>(u.k.y, 0.0))) * clamp(green, 0.0, 1.0);
  let tree = has * step(0.0, ty) * step(ty, 0.9) * step(abs(tx), 0.22 * (0.9 - ty) + 0.02 * noise2(cell * 9.0));
  albedo = mix(albedo, 0.1 + 0.08 * noise2(s * 500.0), tree);
  // the wet foot of the rock and the forest's shadow under the crest
  albedo = albedo * mix(0.55, 1.0, smoothstep(yw, yw + 0.03, s.y));
  albedo = albedo * mix(0.7, 1.0, smoothstep(0.0, 0.08, top - s.y));
  var grey = albedo * lit;
  // the cotton wool along the waterline: puffs, brightest where the lamp catches their tops
  let m = fbm(vec2<f32>(s.x * 7.0, (s.y - yw) * 26.0));
  let band = 1.0 - smoothstep(0.0, 0.085, s.y - yw);
  let wool = smoothstep(0.42, 0.62, m * (0.5 + 0.7 * band)) * band;
  grey = mix(grey, 0.78 + 0.12 * fbm(s * 90.0), wool * 0.85);
  return vec4<f32>(vec3<f32>(grey), 1.0);
}
