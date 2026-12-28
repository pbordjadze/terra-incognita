// The live-action plate: the forest floor under the bunya pines and the rainforest, as Gross's crew shot
// the bush for Dot's backgrounds, a camera on location looking down at leaf litter. Made once a screen
// (into its own layer, at half the screen's pixels, as a projected print is softer than the cels laid
// on it): three depths of fallen leaves, each leaf a pointed blade with its midrib, the deeper ones in
// the shade of the ones above, twigs across them, a cushion of moss where the floor meets the log at
// each end. What moves in the shot (the sun's flecks through the canopy, the grain) is the camera's.
// p0.x: plate pixels a point.

fn rot(v: vec2<f32>, a: f32) -> vec2<f32> {
  let c = cos(a);
  let s = sin(a);
  return vec2<f32>(c * v.x + s * v.y, -s * v.x + c * v.y);
}

fn litter_colour(h: f32, k: f32) -> vec3<f32> {
  // rainforest litter, as it browns: fresh olive, ochre, rust, dark brown, grey-tan, pale and dry
  var c = vec3<f32>(0.50, 0.36, 0.18);
  if (h < 0.12) { c = vec3<f32>(0.36, 0.37, 0.17); }
  else if (h < 0.32) { c = vec3<f32>(0.56, 0.39, 0.19); }
  else if (h < 0.50) { c = vec3<f32>(0.46, 0.24, 0.12); }
  else if (h < 0.66) { c = vec3<f32>(0.26, 0.17, 0.10); }
  else if (h < 0.82) { c = vec3<f32>(0.50, 0.44, 0.34); }
  else { c = vec3<f32>(0.66, 0.54, 0.37); }
  return c * (0.85 + 0.3 * k);
}

// One depth of leaves at `scale` points a leaf: the colour of the leaf over q (alpha 1) or nothing.
fn leaves(q: vec2<f32>, scale: f32, seed: f32) -> vec4<f32> {
  let cell = floor(q / scale);
  var best = vec4<f32>(0.0);
  var top = -1.0;
  for (var j = -1; j <= 1; j = j + 1) {
    for (var i = -1; i <= 1; i = i + 1) {
      let c = cell + vec2<f32>(f32(i), f32(j));
      let h0 = hash2(c + vec2<f32>(seed, seed * 1.7));
      let h1 = hash2(c * 1.31 + vec2<f32>(seed * 3.1, 7.0));
      let h2 = hash2(c * 0.77 + vec2<f32>(11.0, seed * 5.3));
      let h3 = hash2(c * 2.13 + vec2<f32>(seed * 0.7, 2.0));
      let centre = (c + vec2<f32>(h0, h1)) * scale;
      let len = scale * (0.55 + 0.45 * h2);
      let wid = len * (0.24 + 0.22 * h3);
      let v = rot(q - centre, h1 * 6.2831);
      let x = v.x / len;
      // a pointed blade: widest a little toward the stalk
      let prof = wid * (1.0 - x * x) * (1.0 - 0.25 * x);
      if (abs(x) < 1.0 && abs(v.y) < prof && h0 > 0.12 && h3 > top) {
        top = h3;
        let across = abs(v.y) / max(prof, 1e-3);
        var col = litter_colour(fract(h0 * 7.3 + h2), h1);
        // the midrib and a few side veins, the leaf's edge curling darker
        let rib = 1.0 - smoothstep(0.0, 0.07, across);
        let side = 1.0 - smoothstep(0.0, 0.10, abs(fract((x + across * 0.6) * 4.0) - 0.5));
        col = col * (1.0 - 0.28 * rib) * (1.0 - 0.06 * side * (1.0 - rib));
        col = col * (1.0 - 0.38 * smoothstep(0.62, 1.0, across));
        // a stalk past the blade's base
        best = vec4<f32>(col, 1.0);
      }
      let stalk = abs(v.y) < len * 0.025 && v.x < -len && v.x > -len * 1.2;
      if (stalk && h0 > 0.12 && h3 > top) {
        top = h3;
        best = vec4<f32>(litter_colour(fract(h0 * 7.3 + h2), h1) * 0.6, 1.0);
      }
    }
  }
  return best;
}

fn twigs(q: vec2<f32>, scale: f32) -> f32 {
  let cell = floor(q / scale);
  var dark = 0.0;
  for (var j = -1; j <= 1; j = j + 1) {
    for (var i = -1; i <= 1; i = i + 1) {
      let c = cell + vec2<f32>(f32(i), f32(j));
      let h0 = hash2(c + vec2<f32>(41.0, 3.0));
      if (h0 > 0.55) {
        let centre = (c + vec2<f32>(hash2(c + 5.0), hash2(c + 9.0))) * scale;
        let v = rot(q - centre, hash2(c + 13.0) * 6.2831);
        let len = scale * (0.4 + 0.5 * hash2(c + 17.0));
        let bend = 0.04 * v.x * v.x / len;
        let w = 1.1 + 1.3 * hash2(c + 21.0);
        if (abs(v.x) < len && abs(v.y - bend) < w) {
          dark = max(dark, 1.0 - abs(v.y - bend) / w * 0.5);
        }
      }
    }
  }
  return dark;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let k = max(u.p0.x, 0.25);
  let q = px / k;
  // the humus under it all
  var col = vec3<f32>(0.16, 0.11, 0.07) * (0.8 + 0.4 * noise2(q * 0.08));
  let deep = leaves(q + vec2<f32>(13.0, 7.0), 15.0, 1.0);
  if (deep.a > 0.0) { col = deep.rgb * 0.62; }
  let mid = leaves(q, 24.0, 2.0);
  if (mid.a > 0.0) { col = mid.rgb * 0.80; }
  let tw = twigs(q, 70.0);
  col = mix(col, vec3<f32>(0.20, 0.13, 0.08), tw * 0.85);
  let near = leaves(q + vec2<f32>(5.0, 19.0), 36.0, 3.0);
  if (near.a > 0.0) { col = near.rgb; }
  // a little contact shade where an upper leaf lies on another
  let lift = leaves(q + vec2<f32>(2.0, 3.0), 36.0, 3.0).a;
  col = col * (1.0 - 0.18 * lift * (1.0 - near.a));
  // moss on the logs at each end of the floor
  let along = px.y / u.size.y;
  let edge = 1.0 - smoothstep(0.0, 0.06, min(along, 1.0 - along));
  let moss = edge * smoothstep(0.35, 0.7, noise2(q * 0.11) * 0.6 + noise2(q * 0.5) * 0.4 + edge * 0.3);
  col = mix(col, vec3<f32>(0.28, 0.36, 0.12) * (0.7 + 0.5 * noise2(q * 0.9)), moss);
  // the canopy's open sky, broad and soft, as the location's light was
  let sky = 0.82 + 0.3 * noise2(q * 0.006 + vec2<f32>(3.0, 1.0));
  return vec4<f32>(col * sky, 1.0);
}
