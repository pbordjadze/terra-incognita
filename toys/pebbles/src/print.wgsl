// The print: what the camera over the table records, made once a drawing from the set (`tex`: r the
// surface's light, g its height in px). What comes from the process:
//   the lamp: one lamp over the table to the upper left, its shadows found from the heights themselves
//     (a stone standing higher shades what lies lower beside it), and the dark where stones crowd
//   the melt: water standing at a level (p0.x, px), dark over what it covers, the farmhouse window over
//     the table mirrored in it and broken by ripples new in every drawing; the edge wet
//   the iris: as a round's result stands the lamp is drawn in to a pool over the dry nest (p0.w, p1.x its
//     middle in px; p1.y its radius; p1.z how far closed), the rest of the table sinking into the dark
//   the coming melt: before the water rises, a wash creeping in from the table's edges (p1.w, how far in,
//     px), shallow, filling the grit's hollows first, dark and wet with its own shine
// p0.y: a stone's size in px; p0.z: the drawing.

const LAMP: vec3<f32> = vec3<f32>(-0.5, -0.62, 0.45);

// a hash without sine (steady at large arguments on every GPU), and value noise on it
fn hq(p: vec2<f32>) -> f32 {
  var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
  p3 = p3 + dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}
fn nq(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hq(i), hq(i + vec2(1.0, 0.0)), w.x), mix(hq(i + vec2(0.0, 1.0)), hq(i + vec2(1.0, 1.0)), w.x), w.y);
}

fn height_at(q: vec2<f32>) -> f32 {
  return textureSampleLevel(tex, samp, q / u.size, 0.0).g;
}

fn backdrop(px0: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let un = max(u.p0.y, 1.0);
  let e = u.p0.z;
  let px = px0;
  let s = textureSampleLevel(tex, samp, px / size, 0.0);
  let h = s.g;
  var lum = s.r;

  // the lamp's shadows, marched toward it over the heights
  let l2 = normalize(LAMP.xy);
  let climb = LAMP.z / length(LAMP.xy);
  var lit = 1.0;
  // (far enough that a tall nest's shadow is longer than a low one's, so its height reads from above)
  let stepl = 0.44 * un;
  for (var k = 1; k <= 14; k = k + 1) {
    let d = f32(k) * stepl;
    let hq = height_at(px + l2 * d);
    let over = hq - (h + d * climb);
    lit = min(lit, 1.0 - 0.68 * smoothstep(0.0, 0.35 * un, over));
  }
  // where stones crowd round a low place the lamp reaches less
  var ring = 0.0;
  for (var k = 0; k < 4; k = k + 1) {
    let a = f32(k) * 1.5708 + 0.4;
    ring = ring + height_at(px + vec2<f32>(cos(a), sin(a)) * 0.9 * un);
  }
  let hollow = clamp((ring * 0.25 - h) / (1.2 * un), 0.0, 1.0);
  lum = lum * lit * (1.0 - 0.35 * hollow);

  // the melt water: still and dark over what it covers, the lamp lying on it in a broad soft light,
  // shivered by small ripples new each exposure; a wet dark edge where it has just been
  let edge = min(min(px.x, size.x - px.x), min(px.y, size.y - px.y));
  let front = u.p1.w - edge;
  let washed = select(-1.0e4, mix(-0.4, 0.55, clamp(front / (3.0 * un), 0.0, 1.0)) * un, front > 0.0);
  let level = max(u.p0.x, washed);
  let deep = level - h;
  if (deep > 0.0) {
    let k = clamp(deep / (1.5 * un), 0.0, 1.0);
    let ph = fract(e * 0.0137) * 40.0;
    let rp = px / (2.4 * un);
    // the ripples' slope, from two drifting layers of small waves
    let gx = nq(rp + vec2<f32>(ph + 0.35, 0.0)) - nq(rp + vec2<f32>(ph - 0.35, 0.0))
           + 0.5 * (nq(rp * 2.3 + vec2<f32>(0.35, -ph)) - nq(rp * 2.3 + vec2<f32>(-0.35, -ph)));
    let gy = nq(rp + vec2<f32>(ph, 0.35)) - nq(rp + vec2<f32>(ph, -0.35))
           + 0.5 * (nq(rp * 2.3 + vec2<f32>(0.0, 0.35 - ph)) - nq(rp * 2.3 + vec2<f32>(0.0, -0.35 - ph)));
    // the farmhouse window over the table, mirrored in the water and broken by the ripples
    let uv = px / size + vec2<f32>(gx, gy) * 0.035;
    let win = smoothstep(-0.05, 0.16, uv.x) * smoothstep(0.68, 0.45, uv.x) * smoothstep(-0.04, 0.16, uv.y) * smoothstep(0.55, 0.3, uv.y);
    let bars = 1.0 - 0.8 * smoothstep(0.012, 0.0, abs(uv.x - 0.32)) - 0.8 * smoothstep(0.012, 0.0, abs(uv.y - 0.27));
    let sheen = win * bars * 0.17 + 0.05 + 0.12 * clamp(gx + gy, 0.0, 1.0);
    lum = lum * mix(0.82, 0.55, k) + sheen * (0.35 + 0.65 * k);
    // the meniscus at the water's edge catches the light
    lum = lum + 0.1 * smoothstep(0.12 * un, 0.0, deep);
  } else if (deep > -0.3 * un && level > -1.5 * un) {
    lum = lum * 0.8;
  }
  // the wash soaks the grit it has crept over: darker the further in from its front
  lum = lum * (1.0 - 0.22 * clamp(front / (2.5 * un), 0.0, 1.0) * step(h, 0.6 * un));

  // the iris over the dry nest: a soft pool of the lamp's light, the rest of the table dark
  let close = clamp(u.p1.z, 0.0, 1.0);
  if (close > 0.0) {
    let r = max(u.p1.y, 1.0);
    let off = length(px - vec2<f32>(u.p0.w, u.p1.x)) / r;
    let pool = 1.0 - smoothstep(0.75, 1.25, off);
    lum = lum * mix(1.0, mix(0.24, 1.12, pool), close);
  }
  return vec4<f32>(lum, lum, lum, 1.0);
}
