// The lamps on the set: the clay as the lens saw it (`tex`: r its nearness, gb which way it faces, a which
// clay) lit as an animator lights a tabletop, and exposed on colour reversal film. What comes from the
// process, not a filter:
//   the clay: each colour a plasticine of its own, matte, a little waxy only where the lamp glances off it;
//     the black male a black clay with a sheen at its edges; his breast shield a pressed piece of foil
//     whose three mirrors are the barbules' (Stavenga et al. 2011: yellow-orange square on, bluish at
//     about 30 degrees either side), so it flashes as he turns
//   the lamps: a warm spot from high on the left pooled on the court and the perch, a cool fill, and the
//     shadows the puppets throw on the floor behind them, read off the clay's height above the floor
//   the set's depth: the forest behind fades into a painted backdrop, sponged in misty greens
// p0: the floor's row maths (x: principal row px, y: pixels a metre at a metre, z: the camera's height, w:
// its pitch); p1.x: the G-buffer's scale against a 600 px wide one; p1.y: the lamp's flicker; p1.z: the
// principal column px; p1.w: the camera's z.

fn floor_h(py: f32) -> f32 {
  let v = -(py - u.p0.x) / u.p0.y;
  let s = sin(u.p0.w);
  let c = cos(u.p0.w);
  let dy = v * c - s;
  if (dy > -1e-4) { return 0.0; }
  let t = -u.p0.z / dy;
  return 1.0 - clamp((t - 0.25) / 5.0, 0.002, 0.998);
}

// the floor under a row: where the lens's ray through (px) meets the ground, as (x, z, its height value), or
// a height of 0 above the horizon
fn ground(px: vec2<f32>) -> vec3<f32> {
  let x = (px.x - u.p1.z) / u.p0.y;
  let v = -(px.y - u.p0.x) / u.p0.y;
  let s = sin(u.p0.w);
  let c = cos(u.p0.w);
  let dy = v * c - s;
  if (dy > -1e-4) { return vec3<f32>(0.0, -99.0, 0.0); }
  let t = -u.p0.z / dy;
  let z = u.p1.w + (-v * s - c) * t;
  return vec3<f32>(x * t, z, 1.0 - clamp((t - 0.25) / 5.0, 0.002, 0.998));
}

// the floor's clay: dark humus pressed flat with the thumb, and the court the bird swept bare
fn floor_col(w: vec3<f32>) -> vec3<f32> {
  let p = w.xy;
  let blot = noise2(p * 23.0) * 0.6 + noise2(p * 61.0) * 0.4;
  let humus = mix(vec3<f32>(0.13, 0.085, 0.05), vec3<f32>(0.22, 0.15, 0.08), blot);
  let edge = noise2(p * 9.0) * 0.12 + noise2(p * 30.0) * 0.05;
  let e = length(p / vec2<f32>(0.46, 0.3)) + edge - 0.06;
  let earth = mix(vec3<f32>(0.4, 0.22, 0.13), vec3<f32>(0.48, 0.29, 0.16), noise2(p * 40.0));
  // a low rim of earth pushed up where he sweeps it off
  let rim = smoothstep(0.86, 0.98, e) * (1.0 - smoothstep(0.98, 1.12, e));
  var c = mix(earth, humus, smoothstep(0.95, 1.05, e));
  c = mix(c, vec3<f32>(0.36, 0.22, 0.12), rim * 0.7);
  return c;
}

// the floor's facing: up, pressed by thumbs into small dents
fn floor_n(p: vec2<f32>) -> vec3<f32> {
  let d = vec2<f32>(noise2(p * 37.0 + vec2<f32>(3.0, 1.0)), noise2(p * 37.0 + vec2<f32>(9.0, 5.0))) - 0.5;
  return normalize(vec3<f32>(d.x * 0.5, -0.85 + d.y * 0.5, 0.55));
}

fn clay(m: i32, n: vec3<f32>) -> vec3<f32> {
  switch m {
    case 1: { return vec3<f32>(0.055, 0.05, 0.058); }
    case 3: { return vec3<f32>(0.36, 0.2, 0.09); }
    case 4: { return vec3<f32>(0.58, 0.5, 0.34); }
    case 5: { return vec3<f32>(0.92, 0.9, 0.84); }
    case 6: { return vec3<f32>(0.2, 0.48, 0.98); }
    case 7: { return vec3<f32>(0.13, 0.11, 0.1); }
    case 8: { return vec3<f32>(0.5, 0.29, 0.16); }
    case 9: { return vec3<f32>(0.98, 0.82, 0.22); }
    case 10: { return vec3<f32>(0.24, 0.44, 0.1); }
    case 11: { return vec3<f32>(0.25, 0.17, 0.11); }
    case 12: { return vec3<f32>(0.2, 0.13, 0.08); }
    case 13: { return vec3<f32>(0.46, 0.52, 0.25); }
    case 14: { return vec3<f32>(0.17, 0.38, 0.13); }
    case 15: { return vec3<f32>(0.09, 0.2, 0.07); }
    case 20: { return vec3<f32>(0.25, 0.15, 0.08); }
    case 21: { return vec3<f32>(0.31, 0.21, 0.11); }
    case 22: { return vec3<f32>(0.19, 0.11, 0.06); }
    case 23: { return vec3<f32>(0.27, 0.23, 0.13); }
    case 24: { return vec3<f32>(0.4, 0.5, 0.13); }
    case 25: { return vec3<f32>(0.62, 0.52, 0.12); }
    default: { return vec3<f32>(0.3, 0.3, 0.3); }
  }
}

// the painted backdrop behind the set: misty montane forest sponged on card
fn card(px: vec2<f32>) -> vec3<f32> {
  let uv = px / u.size;
  let sc = u.p1.x;
  let sponge = noise2(px / (9.0 * sc)) * 0.5 + noise2(px / (31.0 * sc)) * 0.35 + noise2(px / (90.0 * sc)) * 0.15;
  let top = vec3<f32>(0.62, 0.7, 0.62);
  let low = vec3<f32>(0.33, 0.42, 0.33);
  var c = mix(top, low, smoothstep(0.0, 0.5, uv.y));
  // darker trees sponged in, far off
  let trees = smoothstep(0.55, 0.75, noise2(vec2<f32>(px.x / (40.0 * sc), px.y / (300.0 * sc))));
  c = mix(c, c * 0.72, trees * 0.8);
  return c * (0.9 + 0.2 * sponge);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let dims = vec2<i32>(textureDimensions(tex));
  let ip = clamp(vec2<i32>(px), vec2<i32>(0, 0), dims - vec2<i32>(1, 1));
  let g = textureLoad(tex, ip, 0);
  var m = i32(round(g.a * 255.0 - 0.25));
  let sc = u.p1.x;
  // the spot's pool: brightest on the court and the perch
  let uv = px / u.size;
  let pool = exp(-pow(length((uv - vec2<f32>(0.47, 0.62)) * vec2<f32>(1.0, 1.3)), 2.0) * 2.4);
  let flick = u.p1.y;
  var gw = vec3<f32>(0.0, -99.0, 0.0);
  var h0 = g.r;
  var n = vec3<f32>(0.0, 0.0, 1.0);
  if (m == 0) {
    gw = ground(px);
    if (gw.y < -90.0) {
      let c = card(px) * (0.55 + 0.45 * pool) * flick;
      return vec4<f32>(c, 1.0);
    }
    h0 = gw.z;
    n = floor_n(gw.xy);
  } else {
    // clay below the floor (a trunk's foot sunk into it) is hidden by the floor
    let gg = ground(px);
    if (gg.y > -90.0 && h0 < gg.z - 0.0015) {
      gw = gg;
      h0 = gg.z;
      n = floor_n(gg.xy);
      m = 0;
    }
  }
  if (m != 0) {
    let nx = g.g * 2.0 - 1.0;
    let ny = g.b * 2.0 - 1.0;
    n = normalize(vec3<f32>(nx, ny, sqrt(max(1.0 - nx * nx - ny * ny, 0.02))));
  }
  let fl = floor_h(px.y);
  let rel0 = h0 - fl;
  // the key lamp, high on the left and in front (screen x right, y down, z toward the lens)
  let L = normalize(vec3<f32>(-0.5, -0.62, 0.6));
  let V = vec3<f32>(0.0, 0.0, 1.0);
  let H = normalize(L + V);
  // its shadows: walk toward the lamp across the picture; clay standing higher above its floor than the
  // lamp's ray hides it
  let dir = normalize(L.xy);
  let rise = 0.00055 / sc;
  var occ = 0.0;
  var dist = 2.0 * sc;
  for (var k = 0; k < 12; k = k + 1) {
    let q = clamp(vec2<i32>(px + dir * dist), vec2<i32>(0, 0), dims - vec2<i32>(1, 1));
    let gs = textureLoad(tex, q, 0);
    let ms = i32(round(gs.a * 255.0 - 0.25));
    if (ms != 0) {
      let rel = gs.r - floor_h(f32(q.y));
      // only clay standing near this point's own depth throws its shadow here
      let near = 1.0 - smoothstep(0.02, 0.06, abs(gs.r - h0));
      occ = max(occ, (rel - (rel0 + rise * dist) - 0.002) * near);
    }
    dist = dist * 1.32 + 1.5 * sc;
  }
  let shadow = 1.0 - 0.72 * smoothstep(0.0, 0.012, occ);
  // creases where pieces are pressed together
  var ao = 0.0;
  for (var k = 0; k < 6; k = k + 1) {
    let a = f32(k) * 1.0472;
    let o = vec2<f32>(cos(a), sin(a)) * 5.0 * sc;
    let q = clamp(vec2<i32>(px + o), vec2<i32>(0, 0), dims - vec2<i32>(1, 1));
    ao = ao + max(textureLoad(tex, q, 0).r - h0, 0.0);
  }
  let crease = 1.0 - clamp(ao * 9.0, 0.0, 0.45);
  let diff = max(dot(n, L), 0.0);
  let fill = 0.5 + 0.5 * n.y * -0.3 + 0.25 * max(dot(n, normalize(vec3<f32>(0.7, -0.2, 0.7))), 0.0);
  let lamp = vec3<f32>(1.0, 0.9, 0.76) * (0.45 + 0.75 * pool);
  let sky = vec3<f32>(0.2, 0.26, 0.3);
  var col: vec3<f32>;
  let nh = max(dot(n, H), 0.0);
  if (m == 2) {
    // the shield's three mirrors: square on it shines yellow-orange, tilted about 30 degrees blue
    // the light the shield answers: the spot, coming nearly from the lens's side of the set
    let Hk = normalize(normalize(vec3<f32>(-0.22, -0.4, 0.89)) + V);
    let th = acos(clamp(dot(n, Hk), -1.0, 1.0));
    let yel = exp(-pow(th / 0.26, 2.0));
    let blu = exp(-pow((th - 0.52) / 0.14, 2.0));
    // the canopy's light from above, in its mirrors too
    let Hs = normalize(vec3<f32>(0.0, -0.8, 0.6) + V);
    let ths = acos(clamp(dot(n, Hs), -1.0, 1.0));
    let ys = exp(-pow(ths / 0.25, 2.0)) * 0.35;
    let bs = exp(-pow((ths - 0.52) / 0.16, 2.0)) * 0.35;
    let gain = 1.15 * shadow * (0.45 + 0.75 * pool);
    col = vec3<f32>(0.03, 0.06, 0.03)
        + (yel * gain + ys) * vec3<f32>(0.9, 0.78, 0.12)
        + (blu * gain + bs) * vec3<f32>(0.08, 0.5, 0.85)
        + (0.5 * (yel + blu)) * vec3<f32>(0.2, 0.55, 0.1) * gain;
  } else {
    var base = clay(m, n);
    if (m == 0) { base = floor_col(gw); }
    col = base * (lamp * diff * shadow + sky * fill) * crease;
    // the clay's wax catching the lamp
    col = col + vec3<f32>(1.0, 0.93, 0.82) * pow(nh, 6.0) * 0.03 * shadow * (0.4 + pool);
    if (m == 1) {
      // black clay's sheen at its rim
      col = col + vec3<f32>(0.05, 0.05, 0.07) * pow(1.0 - n.z, 2.5) * (0.4 + 0.6 * pool);
    }
  }
  // the set's depth: far things fade toward the backdrop's mist
  let depth = 1.0 - h0;
  let mist = smoothstep(0.42, 0.98, depth);
  col = mix(col, card(px) * (0.55 + 0.45 * pool), mist * 0.85);
  return vec4<f32>(col * flick, 1.0);
}
