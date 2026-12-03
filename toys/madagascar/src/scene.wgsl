// The scene behind the trees, in its natural colours (the plate makes the photograph of it): a bright sky,
// the gallery forest's far wall of leaves at about 28 m, and the open red sand in the low sun, a sandy track
// running away from us, dappled under the trees at the sides, littered with tamarind leaves and pods.
// p0: horizon (px), lens (px a metre at 1 m), eye height (m), centre x (px). p1: pixels a point.

fn fbm(q: vec2<f32>) -> f32 {
  var s = 0.0; var a = 0.5; var p = q;
  for (var i = 0; i < 4; i = i + 1) { s = s + a * noise2(p); p = p * 2.03 + vec2<f32>(5.2, 1.3); a = a * 0.5; }
  return s;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let hor = u.p0.x;
  let f = u.p0.y;
  let eye = u.p0.z;
  let cx = u.p0.w;
  let k = u.p1.x;
  let sky_top = vec3<f32>(0.58, 0.72, 0.92);
  let sky_low = vec3<f32>(0.82, 0.86, 0.90);
  // the far wall of the forest, 28 m off: its top a ragged line of crowns 11-16 m up
  let zf = 28.0;
  let xw = (px.x - cx) * zf / f;
  let top_h = 11.0 + 4.5 * fbm(vec2<f32>(xw * 0.18, 3.0)) + 1.5 * noise2(vec2<f32>(xw * 0.9, 7.0));
  let wall_top = hor - f * (top_h - eye) / zf;
  if (px.y < hor) {
    let sky = mix(sky_top, sky_low, clamp(px.y / max(hor, 1.0), 0.0, 1.0));
    if (px.y < wall_top) {
      return vec4<f32>(sky, 1.0);
    }
    // leaves, with the sky showing through near the top; the low sun catching some on the left
    let yw = eye + (hor - px.y) * zf / f;
    let leaf = fbm(vec2<f32>(xw * 1.6, yw * 2.2));
    let edge = clamp((px.y - wall_top) / (40.0 * k), 0.0, 1.0);
    var c = mix(vec3<f32>(0.10, 0.15, 0.07), vec3<f32>(0.28, 0.38, 0.17), smoothstep(0.55, 0.8, leaf) * 0.8);
    // trunks at its foot, in shade
    let tcell = floor(xw * 0.4);
    let tx = fract(xw * 0.4);
    let there = step(0.45, hash2(vec2<f32>(tcell, 2.0)));
    let tc = 0.25 + 0.5 * hash2(vec2<f32>(tcell, 5.0));
    let tw = 0.03 + 0.05 * hash2(vec2<f32>(tcell, 9.0));
    if (there > 0.5 && yw < 3.0 + 4.0 * hash2(vec2<f32>(tcell, 4.0)) && abs(tx - tc - (yw - 1.0) * 0.02) < tw) { c = vec3<f32>(0.13, 0.11, 0.10); }
    let hole = smoothstep(0.46, 0.52, fbm(vec2<f32>(xw * 2.4, yw * 3.1) + 11.0)) * (1.0 - edge * 0.6) * smoothstep(1.0, 6.0, yw);
    c = mix(c, sky, hole);
    return vec4<f32>(c, 1.0);
  }
  // the ground: where this pixel's ray meets it
  let dy = max(px.y - hor, 0.5);
  let z = f * eye / dy;
  let x = (px.x - cx) * z / f;
  let g = vec2<f32>(x, z);
  // red sand, rippled and trodden
  let grain = fbm(g * vec2<f32>(3.0, 3.0));
  var sand = mix(vec3<f32>(0.70, 0.44, 0.30), vec3<f32>(0.82, 0.55, 0.39), grain);
  // the track: paler, two wheel ruts, running away from us a little off centre
  let tx = x - 0.25 - 0.08 * z;
  let track = 1.0 - smoothstep(1.1, 1.6, abs(tx));
  sand = mix(sand, vec3<f32>(0.86, 0.66, 0.50), track * 0.55);
  let rut = (1.0 - smoothstep(0.05, 0.16, abs(abs(tx) - 0.62))) * track;
  sand = mix(sand, sand * 0.78, rut * (0.6 + 0.4 * noise2(g * 4.0)));
  // dappled shade under the crowns at the sides, deeper further from the track
  let side = smoothstep(0.30 * z + 0.2, 0.30 * z + 1.6, abs(x));
  let dapple = smoothstep(0.42, 0.58, fbm(g * 0.9 + vec2<f32>(3.0, 0.0)));
  let shade = max(side * (0.35 + 0.65 * dapple), smoothstep(16.0, 26.0, z) * 0.85);
  sand = sand * (1.0 - 0.62 * shade);
  // fallen leaves and pods, dark specks thicker under the trees
  let cell = floor(g * 9.0);
  let h = hash2(cell);
  if (h > 0.985 - 0.02 * side) {
    let o = (vec2<f32>(hash2(cell + 3.1), hash2(cell + 7.7)) + cell) / 9.0;
    let d = length((g - o) * vec2<f32>(1.0, 1.8));
    if (d < 0.012 + 0.01 * hash2(cell + 1.0)) { sand = sand * 0.6; }
  }
  // the air's haze toward the far wall
  sand = mix(sand, vec3<f32>(0.55, 0.52, 0.48), smoothstep(10.0, 28.0, z) * 0.35);
  return vec4<f32>(sand, 1.0);
}
