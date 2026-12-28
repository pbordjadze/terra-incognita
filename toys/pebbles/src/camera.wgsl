// The camera over the table and the print: the set (`tex`: r each stone's light, g its height in px, a
// where a stone is) photographed on black-and-white 35 mm a frame at a time, and the print projected.
// What comes from the process, not a filter:
//   the ground: the table dressed as the moraine at Cape Royds, grey volcanic grit, low and high by a
//     little, so the melt fills the hollows first
//   the lamp: one lamp over the table to the upper left, its shadows found from the heights themselves
//     (a stone standing higher shades what lies lower beside it), and the dark where stones crowd
//   the melt: water standing at a level (p0.x, px), dark and still, the lamp's light lying on it, ripples
//     new in every exposure; the stones under it darkened and the edges wet
//   each exposure (p0.z) a little lighter or darker than the last (p0.w), as single frames are; the film
//     sitting a little differently in the gate (p1.xy); reversal stock's curve; its grain new each frame;
//     a speck of dirt now and then
// p0.y: a stone's size in px; p1.z: 1 for Reduce Motion (no weave, no flicker); p1.w: pixels a point.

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

fn ground_h(px: vec2<f32>, un: f32) -> f32 {
  let p = px / un;
  let n = nq(p * 0.09) * 0.6 + nq(p * 0.23 + vec2<f32>(7.0, 3.0)) * 0.3 + nq(p * 0.7) * 0.1;
  return (n - 0.62) * 1.9 * un;
}

fn ground_lum(px: vec2<f32>, un: f32) -> f32 {
  let p = px / un;
  // grit: fine and coarse grains of scoria
  let fine = nq(p * 3.1) * 0.5 + nq(p * 7.3) * 0.5;
  let coarse = nq(p * 1.2 + vec2<f32>(3.0, 9.0));
  var l = 0.56 + 0.16 * (fine - 0.5) + 0.12 * (coarse - 0.5);
  // a dark grain here and there, a pale one
  let speck = nq(p * 4.3 + vec2<f32>(5.0, 1.0));
  l = l - 0.14 * smoothstep(0.72, 0.9, speck) + 0.1 * smoothstep(0.3, 0.12, speck);
  // the ash's slow shifts of tone across the table
  let drift = nq(p * 0.045 + vec2<f32>(11.0, 2.0)) - 0.5;
  return l + 0.08 * drift;
}

fn height_at(q: vec2<f32>, un: f32) -> f32 {
  let s = textureSampleLevel(tex, samp, q / u.size, 0.0);
  return select(ground_h(q, un), s.g, s.a > 0.5);
}

fn backdrop(px0: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let still = u.p1.z;
  let ppp = max(u.p1.w, 1.0);
  let un = max(u.p0.y, 1.0);
  let e = u.p0.z;
  let px = px0 + u.p1.xy * (1.0 - still);
  let s = textureSampleLevel(tex, samp, px / size, 0.0);
  let on = s.a > 0.5;
  var h = ground_h(px, un);
  var lum = ground_lum(px, un);
  if (on) { h = s.g; lum = s.r; }

  // the lamp's shadows, marched toward it over the heights
  let l2 = normalize(LAMP.xy);
  let climb = LAMP.z / length(LAMP.xy);
  var lit = 1.0;
  let stepl = 0.32 * un;
  for (var k = 1; k <= 10; k = k + 1) {
    let d = f32(k) * stepl;
    let hq = height_at(px + l2 * d, un);
    let over = hq - (h + d * climb);
    lit = min(lit, 1.0 - 0.6 * smoothstep(0.0, 0.35 * un, over));
  }
  // where stones crowd round a low place the lamp reaches less
  var ring = 0.0;
  for (var k = 0; k < 4; k = k + 1) {
    let a = f32(k) * 1.5708 + 0.4;
    ring = ring + height_at(px + vec2<f32>(cos(a), sin(a)) * 0.9 * un, un);
  }
  let hollow = clamp((ring * 0.25 - h) / (1.2 * un), 0.0, 1.0);
  lum = lum * lit * (1.0 - 0.35 * hollow);

  // the melt water: still and dark over what it covers, the lamp lying on it in a broad soft light,
  // shivered by small ripples new each exposure; a wet dark edge where it has just been
  let level = u.p0.x;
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

  // the exposure, the stock's curve
  lum = clamp(lum * u.p0.w, 0.0, 1.0);
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.6);
  // grain, new each frame
  let cell = floor(px0 / (1.1 * ppp));
  let gr = hq(cell + vec2<f32>(e * 7.13, e * 3.31)) + hq(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.05 * (0.4 + 2.0 * lum * (1.0 - lum)) * (1.0 - 0.6 * still);
  // a speck of dirt now and then
  let hsp = hq(vec2<f32>(e * 0.37, 1.0));
  let at = vec2<f32>(hq(vec2<f32>(e, 2.0)), hq(vec2<f32>(4.0, e))) * size;
  let dd = length(px0 - at) / ((1.5 + 2.5 * hq(vec2<f32>(e, 7.0))) * ppp);
  lum = mix(lum, lum * 0.2, select(0.0, 1.0, hsp > 0.85) * clamp(1.5 - dd, 0.0, 1.0) * (1.0 - still));
  // the projector's fall-off
  let uv = px0 / size;
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.8)) * 1.25;
  lum = lum * (1.0 - 0.3 * vig * vig * vig);
  let col = vec3<f32>(lum, lum * 0.99, lum * 0.97) + vec3<f32>(0.01, 0.01, 0.01);
  return vec4<f32>(col, 1.0);
}
