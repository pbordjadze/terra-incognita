// The décor, painted once, as the film's were: drawn first in line, then coloured by hand in gouache, each
// field one flat colour laid in one go, the bands of sky and sea each their own colour with a drawn edge
// between them, a big flat sun, the clouds each a drawn shape, the sand's shells and pebbles drawn one by
// one. The gouache sits on board, so its tooth shows a little and the colour is a breath uneven where the
// brush went; nothing is shaded or blended. The palms and the far coast are drawn over it (shore.rs).
// u.p0: x the points' pixels, y the horizon (fraction of height), z the water's edge, w a seed.

// A flat field of gouache: its colour, a breath uneven, and the board's tooth.
fn gouache(c: vec3<f32>, px: vec2<f32>, ppp: f32) -> vec3<f32> {
  let streak = noise2(vec2<f32>(px.x / (46.0 * ppp), px.y / (9.0 * ppp))) - 0.5;
  let tooth = hash2(floor(px / (1.2 * ppp))) - 0.5;
  return c * (1.0 + streak * 0.035 + tooth * 0.022);
}

// Which of `n` bands a fraction `t` is in, its edge wavering as a drawn line does.
fn band(t: f32, n: f32, px: vec2<f32>, ppp: f32, seed: f32) -> f32 {
  let wob = (noise2(vec2<f32>(px.x / (140.0 * ppp) + seed, seed)) - 0.5) * 0.22;
  return clamp(floor(t * n + wob), 0.0, n - 1.0);
}

// How near a pixel is to a band's drawn edge (1 on the line).
fn edge_line(t: f32, n: f32, px: vec2<f32>, ppp: f32, seed: f32, px_per_t: f32) -> f32 {
  let wob = (noise2(vec2<f32>(px.x / (140.0 * ppp) + seed, seed)) - 0.5) * 0.22;
  let f = t * n + wob;
  let d = abs(f - round(f)) / n * px_per_t;
  return 1.0 - smoothstep(0.35 * ppp, 0.85 * ppp, d);
}

fn sky(px: vec2<f32>, ppp: f32, hor: f32) -> vec3<f32> {
  let h = u.size.y * hor;
  let t = clamp(px.y / h, 0.0, 1.0);
  // five bands, a deep turquoise overhead to the pale gold of the afternoon at the sea's edge
  let k = band(t, 5.0, px, ppp, 3.0);
  var cols = array<vec3<f32>, 5>(
    vec3<f32>(0.10, 0.45, 0.62), vec3<f32>(0.22, 0.60, 0.70), vec3<f32>(0.46, 0.74, 0.74),
    vec3<f32>(0.80, 0.85, 0.66), vec3<f32>(0.97, 0.86, 0.56));
  var col = cols[i32(k)];
  if (t < 0.98) { col = mix(col, col * 0.86, edge_line(t, 5.0, px, ppp, 3.0, h) * 0.8); }
  // the sun, low in the west: a flat disc, its line a deeper gold
  let sc = vec2<f32>(u.size.x * 0.20, h * 0.62);
  let sr = u.size.x * 0.085;
  let ds = length(px - sc);
  if (ds < sr) { col = vec3<f32>(1.0, 0.93, 0.62); }
  col = mix(col, vec3<f32>(0.90, 0.62, 0.22), 1.0 - smoothstep(0.5 * ppp, 1.2 * ppp, abs(ds - sr)));
  // the clouds: each a drawn shape of a few round lobes on a flat base, white, its underside a flat grey
  for (var c = 0; c < 3; c = c + 1) {
    let fc = f32(c);
    let base = (0.16 + 0.14 * fc) * h + hash2(vec2<f32>(fc, 1.0)) * 0.04 * h;
    let cx = (0.55 + 0.32 * (hash2(vec2<f32>(fc, 2.0)) - 0.5) + select(0.0, -0.45, c == 1)) * u.size.x;
    let span = (0.13 + 0.06 * hash2(vec2<f32>(fc, 3.0))) * u.size.x;
    var inside = -1e9;
    for (var j = 0; j < 4; j = j + 1) {
      let fj = f32(j);
      let o = fj / 3.0 - 0.5;
      let r = span * (0.34 - 0.26 * abs(o));
      let cc = vec2<f32>(cx + o * span * 1.5, base - r * 0.55);
      inside = max(inside, r - length(px - cc));
    }
    inside = min(inside, base - px.y);
    if (inside > -0.9 * ppp) {
      var w = vec3<f32>(0.99, 0.98, 0.93);
      if (px.y > base - span * 0.09) { w = vec3<f32>(0.80, 0.84, 0.86); }
      col = select(col, w, inside > 0.0);
      col = mix(col, vec3<f32>(0.52, 0.62, 0.70), 1.0 - smoothstep(0.3 * ppp, 0.9 * ppp, abs(inside)));
    }
  }
  return gouache(col, px, ppp);
}

fn sea(px: vec2<f32>, ppp: f32, hor: f32, shore: f32) -> vec3<f32> {
  let y0 = u.size.y * hor;
  let y1 = u.size.y * shore;
  // the bands narrow toward the horizon as the sea goes away
  let t = sqrt(clamp((px.y - y0) / (y1 - y0), 0.0, 1.0));
  let k = band(t, 5.0, px, ppp, 11.0);
  var cols = array<vec3<f32>, 5>(
    vec3<f32>(0.06, 0.24, 0.48), vec3<f32>(0.08, 0.36, 0.58), vec3<f32>(0.10, 0.50, 0.62),
    vec3<f32>(0.20, 0.64, 0.62), vec3<f32>(0.42, 0.76, 0.64));
  var col = cols[i32(k)];
  col = mix(col, col * 0.78, edge_line(t, 5.0, px, ppp, 11.0, y1 - y0) * 0.8);
  // the horizon's own drawn line
  col = mix(col, vec3<f32>(0.05, 0.16, 0.32), 1.0 - smoothstep(0.4 * ppp, 1.0 * ppp, abs(px.y - y0)));
  // the sun's path: short flat strokes of pale gold laid across the bands below it
  let sx = u.size.x * 0.20;
  let lane = floor((px.y - y0) / (3.2 * ppp));
  let hx = hash2(vec2<f32>(lane, 4.0));
  let reach = (0.03 + 0.05 * t) * u.size.x;
  let dx = abs(px.x - sx - (hx - 0.5) * reach) / max(reach * (0.35 + 0.4 * hash2(vec2<f32>(lane, 7.0))), 1.0);
  let row = fract((px.y - y0) / (3.2 * ppp));
  if (dx < 1.0 && row > 0.35 && row < 0.7 && hash2(vec2<f32>(lane, 9.0)) > 0.35) {
    col = vec3<f32>(0.98, 0.90, 0.62);
  }
  return gouache(col, px, ppp);
}

fn sand(px: vec2<f32>, ppp: f32, shore: f32) -> vec3<f32> {
  let y1 = u.size.y * shore;
  let t = clamp((px.y - y1) / (u.size.y - y1), 0.0, 1.0);
  // the wet sand at the sea's edge, one flat darker band; then the dry, its ochre deepening toward us
  let wet_edge = 0.045 + (noise2(vec2<f32>(px.x / (60.0 * ppp), 5.0)) - 0.5) * 0.02;
  var col = vec3<f32>(0.93, 0.74, 0.46);
  if (t > 0.42) { col = vec3<f32>(0.90, 0.68, 0.40); }
  if (t < wet_edge) { col = vec3<f32>(0.66, 0.56, 0.44); }
  let lt = (u.size.y - y1);
  col = mix(col, col * 0.8, 1.0 - smoothstep(0.35 * ppp, 0.9 * ppp, abs(t - wet_edge) * lt));
  // the shells and pebbles, each drawn: a small oval, its line, a flat colour
  let cell = 46.0 * ppp * (0.5 + t);
  let id = floor(px / cell);
  let hs = hash2(id + vec2<f32>(3.0, 17.0));
  if (hs > 0.82 && t > wet_edge + 0.02) {
    let c = (id + vec2<f32>(0.2 + 0.6 * hash2(id), 0.2 + 0.6 * hash2(id + 1.3))) * cell;
    let r = (0.9 + 1.0 * hash2(id + 2.1)) * ppp * (0.6 + t);
    let q = (px - c) / vec2<f32>(r * 1.5, r);
    let d = (length(q) - 1.0) * r;
    let shell = select(vec3<f32>(0.98, 0.93, 0.84), vec3<f32>(0.62, 0.52, 0.42), hs > 0.92);
    if (d < 0.0) { col = shell; }
    col = mix(col, vec3<f32>(0.42, 0.30, 0.20), 1.0 - smoothstep(0.25 * ppp, 0.7 * ppp, abs(d)));
  }
  return gouache(col, px, ppp);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let ppp = u.p0.x;
  let hor = u.p0.y;
  let shore = u.p0.z;
  let y = px.y / u.size.y;
  var col = vec3<f32>(0.0);
  if (y < hor) {
    col = sky(px, ppp, hor);
  } else if (y < shore + (noise2(vec2<f32>(px.x / (30.0 * ppp), 1.0)) - 0.5) * 0.004) {
    col = sea(px, ppp, hor, shore);
  } else {
    col = sand(px, ppp, shore);
  }
  return vec4<f32>(col, 1.0);
}
