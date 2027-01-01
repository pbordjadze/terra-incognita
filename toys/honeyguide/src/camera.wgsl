// The camera on its rig, taking the set: behind everything a board with plasticine smeared over it for the
// sky, pushed on in short strokes with the thumb, a few mixes laid in bands from the horizon up and worked
// into each other where they meet; the ground in front built up in clay too, scored with a comb and
// pressed with the end of a tool; then the pieces on the set (`tex`, laid by set.wgsl). Each frame is a
// separate exposure under the studio's hot lamps: a little lighter or darker than the last (p0.y), the
// lamps' fall-off toward the corners, the faint grain of the negative.
// p0: frame number, exposure, 1 for Reduce Motion, pixels a point; p1: night (0..1), the day's hour
// (0..1), the floor's top and the horizon (fractions of the height).

// The thumb's strokes: each a short smear, pushed sideways, overlapping the last like scales. Returns the
// slope of the clay where it was pushed (for the lamp) and which stroke this is (its own mix).
fn thumbed(px: vec2<f32>, ppp: f32, size: f32) -> vec3<f32> {
  let cell = size * ppp;
  let g = px / cell;
  let c = floor(g);
  var best = -1.0;
  var slope = vec2<f32>(0.0);
  var id = 0.0;
  for (var dy = -1; dy <= 1; dy = dy + 1) {
    for (var dx = -1; dx <= 1; dx = dx + 1) {
      let cc = c + vec2<f32>(f32(dx), f32(dy));
      let h = hash2(cc);
      let centre = cc + vec2<f32>(hash2(cc + 3.7), hash2(cc + 8.1));
      let a = (hash2(cc + 1.3) - 0.5) * 0.7;
      let d = g - centre;
      let along = cos(a) * d.x + sin(a) * d.y;
      let across = -sin(a) * d.x + cos(a) * d.y;
      // a stroke: an oval smear, deep where the thumb went in and thinning where it lifted
      let len = 0.95 + 0.4 * hash2(cc + 5.9);
      let wid = 0.45 + 0.2 * hash2(cc + 7.7);
      let wob = 0.12 * (noise2(vec2<f32>(along * 3.0, h * 17.0)) - 0.5);
      let e = (along / len) * (along / len) + ((across + wob) / wid) * ((across + wob) / wid);
      if (e < 1.0 && h > best) {
        best = h;
        id = hash2(cc + 11.0);
        let u = clamp(0.5 + 0.5 * along / len, 0.0, 1.0);
        let lip = smoothstep(0.75, 1.0, e);
        let push = (1.0 - u) * 0.5 - 0.15;
        slope = vec2<f32>(cos(a) * push - sin(a) * across * 0.6, sin(a) * push + cos(a) * across * 0.6) + normalize(d + vec2<f32>(1e-4)) * lip * 0.5;
      }
    }
  }
  return vec3<f32>(slope, id);
}

fn sky(u_: f32, y: f32) -> vec3<f32> {
  let day_top = vec3<f32>(0.56, 0.68, 0.76);
  let day_low = vec3<f32>(0.9, 0.86, 0.74);
  let dawn_top = vec3<f32>(0.5, 0.5, 0.62);
  let dawn_low = vec3<f32>(0.98, 0.74, 0.52);
  let dusk_top = vec3<f32>(0.36, 0.3, 0.44);
  let dusk_low = vec3<f32>(0.98, 0.56, 0.3);
  let night_top = vec3<f32>(0.07, 0.09, 0.18);
  let night_low = vec3<f32>(0.14, 0.15, 0.26);
  let morning = smoothstep(0.0, 0.06, u_);
  let warm = smoothstep(0.86, 0.95, u_);
  let late = smoothstep(0.95, 1.0, u_);
  let early = 1.0 - smoothstep(0.0, 0.025, u_);
  var top = mix(dawn_top, day_top, morning);
  var low = mix(dawn_low, day_low, morning);
  top = mix(top, dusk_top, warm);
  low = mix(low, dusk_low, warm);
  let dark = max(late, early);
  top = mix(top, night_top, dark);
  low = mix(low, night_low, dark);
  return mix(low, top, clamp(y, 0.0, 1.0));
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p0.w, 1.0);
  let hour = u.p1.y;
  let floor_y = u.p1.z * size.y;
  let horizon = u.p1.w * size.y;
  // the sky: a few mixes of clay in bands, each band's strokes its own mix, blended by hand at the joins
  let th = thumbed(px, ppp, 30.0);
  let y = 1.0 - px.y / horizon;
  let bands = 7.0;
  let band = floor(clamp(y, 0.0, 1.0) * bands + 0.9 * (th.z - 0.5));
  let yb = clamp((band + 0.5) / bands, 0.0, 1.0);
  var clay = sky(hour, mix(yb, y, 0.45)) * (0.96 + 0.06 * th.z);
  // a second, finer pass of the thumb over the first
  let fine = thumbed(px + vec2<f32>(17.0, 9.0) * ppp, ppp, 12.0);
  var slope = th.xy * 0.45 + fine.xy * 0.2;
  // the ground: clay built up and scored with a comb across, pressed with a tool's end here and there
  let fl = smoothstep(floor_y - 4.0 * ppp, floor_y + 4.0 * ppp, px.y);
  let wav = 6.0 * ppp * noise2(vec2<f32>(px.x / (120.0 * ppp), px.y / (60.0 * ppp)));
  let score = sin((px.y + wav) / (5.0 * ppp) * 6.2832);
  let dent_c = floor(px / (22.0 * ppp));
  let dent_f = fract(px / (22.0 * ppp)) - 0.5;
  let dent = step(0.8, hash2(dent_c)) * smoothstep(0.25, 0.1, length(dent_f));
  let soil = vec3<f32>(0.66, 0.46, 0.28) * (0.9 + 0.12 * noise2(px / (40.0 * ppp))) * (1.0 - 0.22 * (px.y - floor_y) / max(size.y - floor_y, 1.0));
  let night_tint = mix(vec3<f32>(1.0), vec3<f32>(0.3, 0.33, 0.5), u.p1.x * 0.85);
  clay = mix(clay, soil * night_tint * (1.0 - 0.25 * dent), fl);
  slope = mix(slope, vec2<f32>(0.0, score * 0.3) + normalize(dent_f + vec2<f32>(1e-4)) * dent * 0.6, fl);
  // the lamp on the clay: from the upper left, as the studio's key
  let n = normalize(vec3<f32>(slope, 1.0));
  let lit = 0.78 + 0.3 * dot(n, normalize(vec3<f32>(-0.4, 0.5, 1.0)));
  let base = clay * lit;
  let laid = textureSample(tex, samp, px / size);
  var c = laid.rgb + base * (1.0 - laid.a);
  // the lamps: brighter in the middle of the set
  let q = px / size - vec2<f32>(0.5, 0.5);
  let fall = 1.0 - 0.42 * dot(q * vec2<f32>(1.3, 0.9), q * vec2<f32>(1.3, 0.9));
  c = c * fall * u.p0.y;
  // each frame its own exposure: the faint grain of the negative
  let grain = (hash2(px + vec2<f32>(u.p0.x * 13.1, u.p0.x * 7.7)) - 0.5) * 0.03 * (1.0 - u.p0.z);
  c = c + vec3<f32>(grain);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
