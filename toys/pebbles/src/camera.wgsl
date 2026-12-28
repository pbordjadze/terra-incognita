// The camera over the table and the print: the set (`tex`: r each stone's light, g its height in px, a
// where a stone is) photographed on black-and-white 35 mm a frame at a time, and the print projected.
// What comes from the process, not a filter:
//   the ground: the table dressed as the moraine at Cape Royds, grey volcanic grit with old snow in the
//     hollows, low and high by a little, so the melt fills the hollows first
//   the lamp: one lamp over the table to the upper left, its shadows found from the heights themselves
//     (a stone standing higher shades what lies lower beside it), and the dark where stones crowd
//   the melt: water standing at a level (p0.x, px), dark and still, the lamp's light lying on it, ripples
//     new in every exposure; the stones under it darkened and the edges wet
//   each exposure (p0.z) a little lighter or darker than the last (p0.w), as single frames are; the film
//     sitting a little differently in the gate (p1.xy); reversal stock's curve; its grain new each frame;
//     a speck of dirt now and then
// p0.y: a stone's size in px; p1.z: 1 for Reduce Motion (no weave, no flicker); p1.w: pixels a point.

const LAMP: vec3<f32> = vec3<f32>(-0.5, -0.62, 0.6);

fn ground_h(px: vec2<f32>, un: f32) -> f32 {
  let p = px / un;
  let n = noise2(p * 0.09) * 0.6 + noise2(p * 0.23 + vec2<f32>(7.0, 3.0)) * 0.3 + noise2(p * 0.7) * 0.1;
  return (n - 0.62) * 1.9 * un;
}

fn ground_lum(px: vec2<f32>, un: f32) -> f32 {
  let p = px / un;
  // grit: fine and coarse grains of scoria
  let fine = noise2(p * 3.1) * 0.5 + noise2(p * 7.3) * 0.5;
  let coarse = noise2(p * 1.2 + vec2<f32>(3.0, 9.0));
  var l = 0.5 + 0.16 * (fine - 0.5) + 0.12 * (coarse - 0.5);
  // a dark grain here and there, a pale one
  let speck = noise2(p * 4.3 + vec2<f32>(5.0, 1.0));
  l = l - 0.14 * smoothstep(0.72, 0.9, speck) + 0.1 * smoothstep(0.3, 0.12, speck);
  // old snow lying in a few low places
  let snow = smoothstep(0.72, 0.8, noise2(p * 0.05 + vec2<f32>(11.0, 2.0)) * 0.75 + noise2(p * 0.37) * 0.25);
  return mix(l * 0.9, 0.78 + 0.06 * fine, snow * 0.75);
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

  // the melt water
  let level = u.p0.x;
  let deep = level - h;
  if (deep > 0.0) {
    let rip = noise2(px / (1.6 * un) + vec2<f32>(e * 0.13, e * 0.07)) - 0.5;
    let k = clamp(deep / (0.8 * un), 0.0, 1.0);
    let sheen = smoothstep(0.1, 0.45, rip + 0.25 * (1.0 - px.y / size.y));
    lum = mix(lum * 0.62, 0.18 + 0.5 * sheen, 0.35 + 0.4 * k);
  } else if (deep > -0.35 * un && level > -1.5 * un) {
    // the wet edge
    lum = lum * 0.78;
  }

  // the exposure, the stock's curve
  lum = clamp(lum * u.p0.w, 0.0, 1.0);
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.6);
  // grain, new each frame
  let cell = floor(px0 / (1.1 * ppp));
  let gr = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.05 * (0.4 + 2.0 * lum * (1.0 - lum)) * (1.0 - 0.6 * still);
  // a speck of dirt now and then
  let hsp = hash2(vec2<f32>(e * 0.37, 1.0));
  let at = vec2<f32>(hash2(vec2<f32>(e, 2.0)), hash2(vec2<f32>(4.0, e))) * size;
  let dd = length(px0 - at) / ((1.5 + 2.5 * hash2(vec2<f32>(e, 7.0))) * ppp);
  lum = mix(lum, lum * 0.2, select(0.0, 1.0, hsp > 0.85) * clamp(1.5 - dd, 0.0, 1.0) * (1.0 - still));
  // the projector's fall-off
  let uv = px0 / size;
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.8)) * 1.25;
  lum = lum * (1.0 - 0.3 * vig * vig * vig);
  let col = vec3<f32>(lum, lum * 0.99, lum * 0.97) + vec3<f32>(0.01, 0.01, 0.01);
  return vec4<f32>(col, 1.0);
}
