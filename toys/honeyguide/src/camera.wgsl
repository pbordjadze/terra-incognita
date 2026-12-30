// The camera on the stand, taking the set: the backdrop behind everything is sacking stretched on a frame
// and painted with house paint (the sky's colours brushed on in broad strokes, the weave showing through),
// the floor sacking too, rucked where it lies; then the pieces on the table (`tex`, laid by set.wgsl).
// Each frame is a separate exposure under the stand's lamps: a little lighter or darker than the last
// (p0.y), the lamps' fall-off toward the corners.
// p0: frame number, exposure, 1 for Reduce Motion, pixels a point; p1: night (0..1), the day's hour
// (0..1), the floor's top and the horizon (fractions of the height).

fn weave(px: vec2<f32>, ppp: f32) -> f32 {
  // plain weave: warp threads up, weft across, each over one and under the next; jute's threads are
  // uneven, thicker and thinner along their length
  let per = 2.8 * ppp;
  let g = px / per;
  let c = floor(g);
  let fx = fract(g.x) - 0.5;
  let fy = fract(g.y) - 0.5;
  let over = abs((c.x + c.y) % 2.0);
  let tw = 0.75 + 0.5 * noise2(vec2<f32>(c.x * 0.9, g.y * 0.07));
  let tf = 0.75 + 0.5 * noise2(vec2<f32>(g.x * 0.07, c.y * 0.9 + 31.0));
  let warp = sqrt(max(1.0 - 4.0 * fx * fx / (tw * tw), 0.0));
  let weft = sqrt(max(1.0 - 4.0 * fy * fy / (tf * tf), 0.0));
  let up = mix(weft, warp, over);
  let under = mix(warp, weft, over) * 0.55;
  let v = max(up, under);
  return (0.8 + 0.2 * v) * (0.94 + 0.12 * noise2(c * vec2<f32>(0.23, 0.31)));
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
  let w = weave(px, ppp);
  // brushed on: broad strokes across, a little patchy
  let stroke = noise2(vec2<f32>(px.x / (140.0 * ppp), px.y / (12.0 * ppp))) * 0.6 + noise2(vec2<f32>(px.x / (40.0 * ppp), px.y / (5.0 * ppp))) * 0.4;
  let y = 1.0 - px.y / horizon;
  var base = sky(hour, y) * (0.93 + 0.1 * stroke) * w;
  // the floor: sacking laid over the table, rucked, darker where the lamp reaches less
  let fl = smoothstep(floor_y - 6.0 * ppp, floor_y + 6.0 * ppp, px.y);
  let ruck = noise2(vec2<f32>(px.x / (90.0 * ppp), px.y / (30.0 * ppp)));
  let soil = vec3<f32>(0.62, 0.5, 0.33) * (0.82 + 0.22 * ruck) * (1.0 - 0.25 * (px.y - floor_y) / max(size.y - floor_y, 1.0));
  base = mix(base, soil * weave(px * 0.8, ppp) * mix(vec3<f32>(1.0), vec3<f32>(0.3, 0.33, 0.5), u.p1.x * 0.85), fl);
  let laid = textureSample(tex, samp, px / size);
  var c = laid.rgb + base * (1.0 - laid.a);
  // the lamps: brighter in the middle of the table
  let q = px / size - vec2<f32>(0.5, 0.48);
  let fall = 1.0 - 0.38 * dot(q * vec2<f32>(1.3, 0.9), q * vec2<f32>(1.3, 0.9));
  c = c * fall * u.p0.y;
  // each frame its own exposure: the faintest grain of the stills camera
  let grain = (hash2(px + vec2<f32>(u.p0.x * 13.1, u.p0.x * 7.7)) - 0.5) * 0.025 * (1.0 - u.p0.z);
  c = c + vec3<f32>(grain);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
