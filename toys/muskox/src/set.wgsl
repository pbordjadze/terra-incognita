// The set, as a studio built it for a puppet film: a floor of cotton-wool snow under the lamps, trodden
// where the herd stands and where the wolves have run (`tex`: the tracks, red the trodden snow), and at the
// back a painted cloth: the winter sky low and gold over Dovrefjell's ridges, Snøhetta the broad white
// massif among them, brushed on canvas and a little out of focus. The camera is view.rs's (EYE, AT, WIDE and LOOK, kept the same here).
//
// p0: x time, y the film's frame, z the lamps' level (the payoff brightens them, a splice dips them), w still
// p1: x pixels a point, y the snow's sparkle, z the low sun's warmth

const EYE: vec3<f32> = vec3<f32>(0.0, 4.0, -7.2);
const AT: vec3<f32> = vec3<f32>(0.0, 0.0, 1.0);
const CLOTH: f32 = 15.5;
const TRACKS: f32 = 24.0;

fn fbm(p: vec2<f32>) -> f32 {
  var v = 0.0; var a = 0.5; var q = p;
  for (var i = 0; i < 4; i = i + 1) { v = v + a * noise2(q); q = q * 2.07 + vec2<f32>(1.7, 9.2); a = a * 0.5; }
  return v;
}

fn ray(px: vec2<f32>) -> vec3<f32> {
  let fwd = normalize(AT - EYE);
  let right = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), fwd));
  let up = cross(fwd, right);
  let f = min(u.size.x / 1.12, u.size.y / 2.1);
  let x = (px.x - u.size.x * 0.5) / f;
  let y = -(px.y - u.size.y * 0.70) / f;
  return normalize(fwd + right * x + up * y);
}

fn key_dir() -> vec3<f32> { return normalize(vec3<f32>(-0.55, 0.62, -0.38)); }

// the snow's height: lumps of cotton wool laid by hand, a finer fluff over them, and the trodden places
fn snow_h(g: vec2<f32>) -> f32 {
  let uv = g / TRACKS + vec2<f32>(0.5);
  let tr = textureSampleLevel(tex, samp, uv, 0.0).r;
  return 0.07 * fbm(g * 1.1) + 0.015 * noise2(g * 9.0) - 0.05 * tr;
}

fn floor_colour(g: vec2<f32>, dist: f32, px: vec2<f32>) -> vec3<f32> {
  let e = 0.04;
  let h = snow_h(g);
  let n = normalize(vec3<f32>(-(snow_h(g + vec2(e, 0.0)) - h) / e, 1.0, -(snow_h(g + vec2(0.0, e)) - h) / e));
  let uv = g / TRACKS + vec2<f32>(0.5);
  let tr = textureSampleLevel(tex, samp, uv, 0.0).r;
  let l = key_dir();
  let d = max(dot(n, l), 0.0);
  // the lamps' pool on the ring; the floor beyond falls off into the studio's dark
  let r = length(g - vec2<f32>(0.0, 0.6));
  let pool = 1.0 / (1.0 + (r / 9.0) * (r / 9.0) * (r / 9.0));
  let warm = u.p1.z;
  let key = mix(vec3<f32>(1.0, 0.95, 0.88), vec3<f32>(1.0, 0.86, 0.7), warm);
  let fill = vec3<f32>(0.42, 0.5, 0.68);
  var albedo = vec3<f32>(0.93, 0.94, 0.97) * (0.92 + 0.08 * noise2(g * 23.0));
  // trodden snow: packed, a little grey, its edges churned
  albedo = albedo * (1.0 - 0.16 * tr);
  var c = albedo * (key * (0.85 * d) * pool * u.p0.z + fill * (0.42 + 0.2 * n.y) * (0.55 + 0.45 * pool));
  // glitter: the salt and mica sprinkled for snow, catching the lamp
  let cell = floor(g * 38.0);
  let s = hash2(cell);
  let tw = step(0.9965, s) * pool * u.p1.y * (0.6 + 0.4 * sin(u.p0.x * 3.0 + s * 60.0));
  c = c + vec3<f32>(1.0, 0.97, 0.9) * tw * 1.4;
  return c;
}

// the painted cloth: sky, ridges, Snøhetta, brushed on canvas
fn ridge(x: f32) -> f32 {
  // a broad massif left of the middle, lower ridges either side, the brush's wobble along them
  let massif = 3.1 * exp(-((x + 2.5) * (x + 2.5)) / 30.0) + 0.9 * exp(-((x + 5.5) * (x + 5.5)) / 3.0);
  let peaks = 0.55 * exp(-((x + 1.4) * (x + 1.4)) / 1.2) + 0.4 * exp(-((x - 6.0) * (x - 6.0)) / 8.0);
  return 1.6 * (1.3 + massif + peaks + 0.35 * fbm(vec2<f32>(x * 0.35, 1.0)) + 0.6 * exp(-((x - 9.0) * (x - 9.0)) / 20.0));
}

fn cloth(p: vec2<f32>, px: vec2<f32>) -> vec3<f32> {
  let warm = u.p1.z;
  // the sky: gold low down, rose, then the winter blue-grey; brushed in long strokes
  let k = clamp((p.y - 1.0) / 9.0, 0.0, 1.0);
  let stroke = fbm(vec2<f32>(p.x * 0.18, p.y * 1.6));
  var sky = mix(vec3<f32>(0.98, 0.83, 0.6), vec3<f32>(0.86, 0.66, 0.62), smoothstep(0.0, 0.35, k));
  sky = mix(sky, vec3<f32>(0.46, 0.53, 0.66), smoothstep(0.25, 0.95, k));
  sky = mix(sky, vec3<f32>(0.62, 0.62, 0.68), 0.25 * (1.0 - warm));
  sky = sky * (0.93 + 0.12 * stroke);
  // painted clouds: low bands catching the sun underneath
  let cl = smoothstep(0.55, 0.75, fbm(vec2<f32>(p.x * 0.12 + 3.0, p.y * 0.9)) + 0.15 * sin(p.y * 1.3));
  sky = mix(sky, vec3<f32>(0.99, 0.86, 0.72) * (0.85 + 0.15 * stroke), cl * smoothstep(3.5, 6.0, p.y) * 0.55);
  let top = ridge(p.x);
  var c = sky;
  if (p.y < top) {
    // the snowfields: lit to the left, in blue shadow to the right of each brushed fold
    let fold = fbm(vec2<f32>(p.x * 0.9, p.y * 0.6) + vec2<f32>(4.0, 0.0));
    let slope = ridge(p.x + 0.15) - ridge(p.x - 0.15);
    let lit = clamp(0.55 - slope * 1.6 + (fold - 0.5) * 0.9, 0.0, 1.0);
    let sun = mix(vec3<f32>(0.98, 0.9, 0.84), vec3<f32>(1.0, 0.82, 0.68), warm);
    let shade = vec3<f32>(0.5, 0.56, 0.74);
    c = mix(shade, sun, lit);
    // rock where the snow won't lie: brushed dark streaks down the steep folds
    let rock = smoothstep(0.62, 0.8, fbm(vec2<f32>(p.x * 2.2, p.y * 0.7) + vec2<f32>(9.0, 2.0))) * smoothstep(0.4, 1.5, top - p.y);
    c = mix(c, vec3<f32>(0.3, 0.29, 0.33), rock * 0.6);
    // the nearer ridge, lower and bluer
    let near = 0.6 + 1.6 * fbm(vec2<f32>(p.x * 0.22, 7.0)) + 0.5 * sin(p.x * 0.4 + 1.0);
    if (p.y < near) {
      let nl = clamp(0.5 + (fbm(vec2<f32>(p.x * 1.3, p.y * 0.8)) - 0.5) * 1.4 - (near - p.y) * 0.15, 0.0, 1.0);
      c = mix(vec3<f32>(0.52, 0.58, 0.74), vec3<f32>(0.93, 0.88, 0.86), nl);
    }
    // the brushed edge against the sky
    c = mix(sky, c, smoothstep(0.0, 0.06, top - p.y + 0.04 * (noise2(vec2<f32>(p.x * 8.0, 0.0)) - 0.5)));
  }
  // the canvas under the paint
  let weave = 0.5 + 0.5 * sin(px.x * 1.9 / max(u.p1.x, 1.0)) * sin(px.y * 1.9 / max(u.p1.x, 1.0));
  c = c * (0.965 + 0.05 * weave);
  return c * (0.82 + 0.18 * u.p0.z);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let d = ray(px);
  var col = vec3<f32>(0.0);
  var hit_floor = false;
  var g = vec2<f32>(0.0);
  var dist = 0.0;
  if (d.y < -1e-4) {
    dist = -EYE.y / d.y;
    let p = EYE + d * dist;
    g = p.xz;
    hit_floor = p.z < CLOTH;
  }
  let tc = (CLOTH - EYE.z) / max(d.z, 1e-4);
  let cp = EYE + d * tc;
  let back = cloth(cp.xy, px);
  if (hit_floor) {
    col = floor_colour(g, dist, px);
    // where the floor meets the cloth: the cove, softened with a drift of painted mist
    let seam = smoothstep(CLOTH - 4.0, CLOTH, g.y);
    col = mix(col, back * 0.95 + vec3<f32>(0.04), seam);
  } else {
    col = back;
  }
  return vec4<f32>(col, 1.0);
}
