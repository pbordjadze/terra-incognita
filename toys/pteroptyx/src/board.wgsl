// The board under the cel, painted once in gouache (the night sky, the far bank's line of trees, the river),
// and over it the cel's own base: a sheet of hospital X-ray film cleaned of its picture, blue-grey and never
// quite clear, scuffed and stained differently on every sheet, since every drawing is a new sheet.
// p0: the drawing, the dawn (0 night .. 1 day), pixels a point, the waterline's pixel row.
// p1: how much of the river is lit now (0..1), how far the far bank has moved past (pixels: the boat's way
// along the river), motion (0 with Reduce Motion), and how much a won river's light the water catches (0..1).
// The stars are spattered on: white gouache flicked from a brush, as a painter puts stars on a night board.

fn fbm(p: vec2<f32>) -> f32 {
  var a = 0.0; var w = 0.5; var q = p;
  for (var i = 0; i < 4; i = i + 1) { a = a + noise2(q) * w; q = q * 2.03 + vec2<f32>(7.1, 3.3); w = w * 0.5; }
  return a;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let d = u.p0.x;
  let dawn = u.p0.y;
  let k = u.p0.z;
  let water = u.p0.w;
  let lit = u.p1.x;
  let seed = 11.3;
  let bx = px.x + u.p1.y;
  let sheen = u.p1.w;
  let h = u.size.y;
  let y = px.y / h;
  let wy = water / h;
  // the sky: deep blue, lighter toward the bank; at dawn a grey light and a warmth low down
  let night_sky = mix(vec3<f32>(0.016, 0.022, 0.06), vec3<f32>(0.1, 0.12, 0.19), pow(smoothstep(0.0, wy, y), 1.6));
  let day_sky = mix(vec3<f32>(0.42, 0.46, 0.56), vec3<f32>(0.86, 0.66, 0.5), smoothstep(0.1, wy, y));
  var c = mix(night_sky, day_sky, dawn * dawn);
  // the gouache's strokes: broad, sideways, a little uneven
  let stroke = fbm(vec2<f32>(px.x / (90.0 * k), px.y / (14.0 * k)) + seed);
  c = c * (0.93 + 0.14 * stroke);
  // the stars, spattered: a few flecks to a hand's width, bigger and fewer toward the top, gone by day
  if (px.y < water) {
    let cell = floor(px / (9.0 * k));
    let hs = hash2(cell + vec2<f32>(3.1, 7.7));
    let up = 1.0 - smoothstep(0.05, wy * 0.95, y);
    if (hs > 0.968 - 0.02 * up) {
      let at = (cell + vec2<f32>(hash2(cell + 1.3), hash2(cell + 2.9))) * 9.0 * k;
      let r = (0.35 + 0.9 * pow(hash2(cell + 5.1), 3.0)) * k;
      // a fleck is never quite round
      let q = (px - at) * vec2<f32>(1.0, 1.0 + 0.6 * hash2(cell + 8.2));
      let fleck = 1.0 - smoothstep(r * 0.6, r, length(q));
      let bright = (0.4 + 0.6 * hash2(cell + 4.4)) * (0.45 + 0.55 * up);
      c = mix(c, vec3<f32>(0.78, 0.82, 0.9), fleck * bright * (1.0 - dawn) * (1.0 - dawn));
    }
  }
  // the far bank: a low line of mangrove crowns along the water
  let bank = water - (5.0 + 7.0 * fbm(vec2<f32>(bx / (60.0 * k) + seed * 3.0, seed)) + 4.0 * abs(sin(bx / (5.0 * k) + 3.0 * noise2(vec2<f32>(bx / (14.0 * k), seed))))) * k;
  let far_bank = mix(vec3<f32>(0.012, 0.02, 0.035), vec3<f32>(0.16, 0.18, 0.2), dawn * dawn);
  if (px.y > bank && px.y < water) { c = far_bank * (0.9 + 0.2 * stroke); }
  // the river: dark, in long flat strokes, its ripples catching the sky; brighter where the fireflies light it
  if (px.y >= water) {
    let depth = (px.y - water) / (h - water);
    let rip = fbm(vec2<f32>(bx / (60.0 * k), px.y / (3.0 * k) + d * 0.03 * u.p1.z));
    let river_night = mix(vec3<f32>(0.03, 0.045, 0.08), vec3<f32>(0.012, 0.02, 0.04), depth);
    let river_day = mix(vec3<f32>(0.5, 0.44, 0.38), vec3<f32>(0.3, 0.3, 0.3), depth);
    c = mix(river_night, river_day, dawn * dawn) * (0.75 + 0.5 * rip);
    c = c + vec3<f32>(0.05, 0.07, 0.02) * lit * (1.0 - depth) * smoothstep(0.55, 0.9, rip);
    // once the river is one, its water shines with every flash: long broken strokes of the light, the
    // brightest under the trees, the whole width of the river
    let band = 1.0 - smoothstep(0.0, 0.55, depth);
    let streak = smoothstep(0.42, 0.75, fbm(vec2<f32>(bx / (26.0 * k), px.y / (2.2 * k) + d * 0.05 * u.p1.z)));
    c = c + vec3<f32>(0.16, 0.2, 0.06) * sheen * lit * band * (0.3 + streak);
  }
  // at dawn a mist lies on the water and along the bank
  let mist_at = 1.0 - smoothstep(0.0, 0.09, abs(y - wy) - 0.01 * fbm(vec2<f32>(bx / (120.0 * k), 2.0)));
  let mist = mist_at * smoothstep(0.35, 0.9, fbm(vec2<f32>(bx / (200.0 * k) + d * 0.004 * u.p1.z, y * 9.0)));
  c = mix(c, vec3<f32>(0.78, 0.76, 0.74), mist * dawn * dawn * 0.55);
  // the board's paper
  c = c * (0.96 + 0.08 * hash2(floor(px / (2.0 * k))));
  // the cel: X-ray film base, blue-grey, its density uneven (washed by hand), different on every sheet
  let sheet = vec2<f32>(fract(d * 0.1371) * 300.0, fract(d * 0.0773) * 300.0);
  let mottle = fbm(px / (160.0 * k) + sheet);
  c = c * vec3<f32>(0.84, 0.9, 1.0) * (0.93 + 0.12 * mottle);
  // where the old emulsion did not quite wash away: faint pale stains
  let stain = smoothstep(0.72, 0.8, fbm(px / (55.0 * k) + sheet * 1.7));
  c = c + vec3<f32>(0.02, 0.025, 0.03) * stain;
  // scuffs on the sheet: a few fine straight scratches
  for (var i = 0; i < 3; i = i + 1) {
    let fi = f32(i);
    let a = hash2(vec2<f32>(d, fi)) * 6.283;
    let o = vec2<f32>(hash2(vec2<f32>(d, fi + 9.0)), hash2(vec2<f32>(fi, d + 3.0))) * u.size;
    let dir = vec2<f32>(cos(a), sin(a));
    let q = px - o;
    let along = dot(q, dir);
    let across = abs(dot(q, vec2<f32>(-dir.y, dir.x)));
    let len = (40.0 + 160.0 * hash2(vec2<f32>(fi, d))) * k;
    if (across < 0.45 * k && abs(along) < len) { c = c + vec3<f32>(0.035, 0.04, 0.05) * (1.0 - abs(along) / len); }
  }
  return vec4<f32>(c, 1.0);
}
