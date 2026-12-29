// The background painting: a barranco of La Gomera seen from a ledge on one side, the far side across it
// with its terraces and houses, palms on the ravine's floor, the sea behind, painted once in gouache on
// board as a cel film's backgrounds were (the cels are laid over it on the camera stand). Only the light
// changes, from morning to dusk, as the day's messages go by.
// p0.x: the hour (0 morning .. 0.9 sunset .. 1 dusk, the sun gone into the sea and the lamps lit); p0.y: pixels a point; p0.z: the board's seed.

// a smooth step whose edges may run either way (Metal's own is undefined for reversed edges)
fn ss(a: f32, b: f32, x: f32) -> f32 {
  let t = clamp((x - a) / (b - a), 0.0, 1.0);
  return t * t * (3.0 - 2.0 * t);
}

fn fbm(p: vec2<f32>) -> f32 {
  var s = 0.0; var a = 0.5; var q = p;
  for (var k = 0; k < 4; k = k + 1) { s = s + a * noise2(q); q = q * 2.03 + vec2<f32>(3.1, 1.7); a = a * 0.5; }
  return s;
}

fn far_top(x: f32) -> f32 {
  // the far side's skyline: it climbs from the ravine's mouth on the left to a crest on the right
  let climb = pow(clamp((0.8 - x) / 0.8, 0.0, 1.0), 1.4) * 0.12;
  return 0.468 + climb + 0.012 * (fbm(vec2<f32>(x * 9.0, 2.0)) - 0.5) + max(x - 0.8, 0.0) * 0.03;
}
fn back_top(x: f32) -> f32 {
  // the next headland along the coast, hazier, rising behind on the left
  return 0.372 + 0.11 * pow(clamp(x / 0.75, 0.0, 1.0), 0.8) + 0.012 * (fbm(vec2<f32>(x * 6.0, 7.0)) - 0.5);
}
fn back2_top(x: f32) -> f32 {
  // and a nearer spur in front of it
  return 0.43 + 0.07 * pow(clamp(x / 0.6, 0.0, 1.0), 1.2) + 0.01 * (fbm(vec2<f32>(x * 9.0, 3.0)) - 0.5);
}
fn floor_y(x: f32) -> f32 {
  return 0.728 + 0.014 * sin(x * 6.0 + 1.0) + 0.03 * max(x - 0.6, 0.0);
}
fn ledge_y(x: f32) -> f32 {
  return 0.79 + 0.012 * x + 0.01 * (fbm(vec2<f32>(x * 7.0, 11.0)) - 0.5);
}

fn sdbox(p: vec2<f32>, b: vec2<f32>) -> f32 {
  let d = abs(p) - b;
  return length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0);
}
fn sdseg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
  let pa = p - a; let ba = b - a;
  let h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
  return length(pa - ba * h);
}

// the day's light: (sky top, sky low, sun's light, shadow)
fn sky_top(h: f32) -> vec3<f32> {
  return mix(mix(vec3<f32>(0.33, 0.52, 0.74), vec3<f32>(0.36, 0.5, 0.72), ss(0.0, 0.7, h)),
             vec3<f32>(0.15, 0.15, 0.34), ss(0.75, 1.0, h));
}
fn sky_low(h: f32) -> vec3<f32> {
  return mix(mix(vec3<f32>(0.92, 0.88, 0.76), vec3<f32>(0.96, 0.84, 0.62), ss(0.3, 0.8, h)),
             vec3<f32>(0.97, 0.47, 0.3), ss(0.78, 0.97, h));
}
fn sun_light(h: f32) -> vec3<f32> {
  return mix(mix(vec3<f32>(1.0, 0.97, 0.9), vec3<f32>(1.02, 0.9, 0.74), ss(0.4, 0.8, h)),
             vec3<f32>(0.85, 0.55, 0.45), ss(0.8, 1.0, h));
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let h = clamp(u.p0.x, 0.0, 1.0);
  let ppp = max(u.p0.y, 1.0);
  let sd = u.p0.z;
  let X = px.x / size.x;
  let Y = px.y / size.y;
  let pt = px / ppp;
  // the brush: a gouache's streaks, laid along the land's lines, and the board's tooth
  let streak = noise2(vec2<f32>(pt.x * 0.05, pt.y * 0.9) + sd) - 0.5;
  let tooth = noise2(pt * 0.6 + sd * 3.0) - 0.5;
  let light = sun_light(h);
  let dusk = ss(0.8, 1.0, h);

  // the sky, in three or four flat washes graded into each other
  let hz = 0.405;
  var c = mix(sky_top(h), sky_low(h), pow(clamp(Y / hz, 0.0, 1.0), 1.6));
  // the sun: high in the morning, down to the sea on the right at dusk
  // and at dusk into it, red, its glow spread along the horizon
  let sun = vec2<f32>(mix(0.3, 0.86, h), mix(0.07, 0.418, pow(h, 1.6)));
  let ds = length((vec2<f32>(X, Y) - sun) * vec2<f32>(size.x / size.y, 1.0));
  c = c + vec3<f32>(1.0, 0.8, 0.5) * 0.25 * exp(-ds * 9.0) * (0.4 + h);
  let along = length((vec2<f32>(X, Y) - sun) * vec2<f32>(size.x / size.y * 0.35, 1.6));
  c = c + vec3<f32>(1.0, 0.45, 0.2) * 0.4 * exp(-along * 6.0) * dusk;
  let disc = mix(vec3<f32>(1.0, 0.97, 0.86), vec3<f32>(1.0, 0.5, 0.26), ss(0.78, 1.0, h));
  c = mix(c, disc, ss(0.024, 0.02, ds));
  // trade-wind cloud low over the sea, and a few high wisps
  let cl = fbm(vec2<f32>(X * 5.0, Y * 22.0) + vec2<f32>(sd, 0.0));
  let band = ss(0.31, 0.38, Y) * ss(hz + 0.005, 0.385, Y);
  let puff = ss(0.48, 0.62, cl) * band;
  c = mix(c, mix(vec3<f32>(0.98, 0.97, 0.93), vec3<f32>(1.0, 0.75, 0.62), ss(0.7, 1.0, h)) * mix(1.0, 0.8, dusk), puff * 0.85);
  // a fair-weather cloud or two, high on the left, painted in two tones
  let cq = vec2<f32>(X * 2.2, Y * 7.0);
  let cu = fbm(cq + vec2<f32>(sd * 0.3, 1.0)) - 0.5 * ss(0.0, 0.3, Y) - 0.4 * ss(0.45, 1.0, X);
  let cloud = ss(0.33, 0.38, cu) * ss(0.02, 0.07, Y) * ss(0.26, 0.16, Y);
  let lit_top = ss(0.26, 0.4, fbm(cq + vec2<f32>(sd * 0.3, 0.9)) - 0.5 * ss(0.0, 0.3, Y) - 0.4 * ss(0.45, 1.0, X));
  let ctone = mix(vec3<f32>(0.82, 0.84, 0.9), vec3<f32>(1.0, 0.98, 0.94), lit_top);
  c = mix(c, mix(ctone, vec3<f32>(1.0, 0.72, 0.6), ss(0.75, 1.0, h) * 0.6) * mix(1.0, 0.75, dusk), cloud * 0.8);
  let wisp = ss(0.55, 0.75, fbm(vec2<f32>(X * 3.0, Y * 30.0) + 9.0)) * ss(0.02, 0.1, Y) * ss(0.3, 0.15, Y);
  c = mix(c, vec3<f32>(1.0, 0.98, 0.94), wisp * 0.25);

  // the sea
  if (Y > hz) {
    let depth = clamp((Y - hz) / 0.08, 0.0, 1.0);
    var sea = mix(vec3<f32>(0.55, 0.66, 0.78), vec3<f32>(0.16, 0.33, 0.52), depth);
    sea = mix(sea, vec3<f32>(0.2, 0.18, 0.35), dusk * 0.6);
    let glint = ss(0.65, 0.95, noise2(vec2<f32>(pt.x * 0.5, pt.y * 3.0))) * exp(-abs(X - sun.x) * 12.0);
    sea = sea + mix(vec3<f32>(1.0, 0.85, 0.6), vec3<f32>(1.0, 0.5, 0.25), dusk) * glint * (0.35 + 0.5 * dusk) * (0.3 + h);
    c = sea;
  }

  // the headlands along the coast, in the haze: the further paler
  let bt = back_top(X);
  if (Y > bt) {
    let haze = mix(vec3<f32>(0.56, 0.62, 0.74), vec3<f32>(0.62, 0.58, 0.7), dusk);
    let lit = ss(0.0, 0.03, Y - bt);
    c = mix(haze * 1.05, haze * 0.9, lit) * mix(vec3<f32>(1.0), light, 0.35);
    c = c * (0.97 + 0.05 * streak);
  }
  let bt2 = back2_top(X);
  if (Y > bt2) {
    let k = fract((Y - bt2) * 120.0 + 0.5 * fbm(vec2<f32>(X * 7.0, Y * 30.0)));
    var spur = mix(vec3<f32>(0.46, 0.52, 0.5), vec3<f32>(0.4, 0.44, 0.48), ss(0.0, 0.05, Y - bt2));
    spur = mix(spur, spur * 0.88, ss(0.8, 0.95, k) * 0.7);
    c = spur * mix(vec3<f32>(1.0), light, 0.5) * (0.96 + 0.06 * streak);
    c = mix(c, vec3<f32>(0.3, 0.3, 0.48), dusk * 0.35);
  }

  // the far side of the ravine: a lit face of terraces, its rock above, the houses
  let ft = far_top(X);
  let fl = floor_y(X);
  if (Y > ft) {
    let t = clamp((Y - ft) / max(fl - ft, 0.02), 0.0, 1.0);
    let rock = mix(vec3<f32>(0.62, 0.5, 0.36), vec3<f32>(0.5, 0.48, 0.3), fbm(pt * 0.03 + sd));
    // terraces: walls along the slope, each step its own crop or fallow
    let k = t * 15.0 + 0.6 * fbm(vec2<f32>(X * 6.0, t * 3.0));
    let row = floor(k);
    let f = fract(k);
    let crop = hash2(vec2<f32>(row, floor(X * 6.0 + row * 0.37)));
    var field = mix(vec3<f32>(0.66, 0.6, 0.34), vec3<f32>(0.42, 0.52, 0.27), step(0.45, crop));
    field = mix(field, vec3<f32>(0.73, 0.62, 0.42), step(0.82, crop));
    let wall = ss(0.86, 0.97, f);
    field = mix(field, vec3<f32>(0.4, 0.33, 0.26), wall * 0.8);
    var face = mix(rock, field, ss(0.18, 0.3, t));
    // the face turns from the light toward the floor; shadow pools at the bottom
    face = face * mix(1.05, 0.72, t * t);
    c = face * light * (0.97 + 0.06 * streak);
    // the paint pooled at the skyline: a darker edge; at dusk the last light lies along it
    c = c * (1.0 - 0.18 * ss(0.004, 0.0, Y - ft));
    c = c + vec3<f32>(0.5, 0.25, 0.1) * ss(0.012, 0.0, Y - ft) * dusk;
  }
  // the near side's slope, under the ledge: its own terraces, in its own shadow
  if (Y > fl) {
    let s = clamp((Y - fl) / max(ledge_y(X) - fl, 0.01), 0.0, 1.0);
    let k = s * 5.0 + 0.5 * fbm(vec2<f32>(X * 5.0, s * 2.0) + 4.0);
    let row = floor(k);
    let crop = hash2(vec2<f32>(row + 11.0, floor(X * 5.0 + row * 0.53)));
    var near = mix(vec3<f32>(0.4, 0.42, 0.28), vec3<f32>(0.5, 0.4, 0.3), step(0.5, crop));
    near = mix(near, vec3<f32>(0.3, 0.25, 0.22), ss(0.85, 0.97, fract(k)) * 0.8);
    let shade = mix(vec3<f32>(0.78, 0.82, 1.0), light, 0.35) * mix(0.95, 0.7, s);
    c = near * shade * (0.95 + 0.08 * streak);
  }
  // the dry stream bed along the floor
  let bed = abs(Y - fl - 0.004 - 0.003 * sin(X * 40.0));
  c = mix(c, vec3<f32>(0.82, 0.78, 0.66) * light, ss(0.0025, 0.0005, bed) * step(0.06, X) * step(X, 0.7));

  // white houses with tiled roofs on the far face
  let ar = size.x / size.y;
  var hxs = array<f32, 6>(0.53, 0.58, 0.44, 0.67, 0.9, 0.36);
  var hys = array<f32, 6>(0.555, 0.57, 0.6, 0.53, 0.5, 0.63);
  var hws = array<f32, 6>(0.022, 0.016, 0.02, 0.015, 0.02, 0.016);
  // the lamps lit in their windows at dusk, painted on at the end over the evening's blue
  var lamps = 0.0;
  for (var i = 0; i < 6; i = i + 1) {
    let hx = hxs[i];
    let hy = hys[i];
    let hw = hws[i];
    let q = vec2<f32>((X - hx) * ar, Y - hy);
    let body = sdbox(q, vec2<f32>(hw * ar * 0.9, hw * 0.45));
    let roof = sdbox(q + vec2<f32>(0.0, hw * 0.55), vec2<f32>(hw * ar, hw * 0.16));
    let lit = select(0.82, 1.02, q.x < 0.0);
    c = mix(c, vec3<f32>(0.97, 0.94, 0.86) * light * lit, ss(0.0012, 0.0, body));
    c = mix(c, vec3<f32>(0.72, 0.36, 0.24) * light, ss(0.0012, 0.0, roof));
    let door = sdbox(q - vec2<f32>(hw * ar * 0.3, hw * 0.12), vec2<f32>(hw * ar * 0.12, hw * 0.3));
    c = mix(c, vec3<f32>(0.3, 0.24, 0.2), ss(0.0008, 0.0, door) * ss(0.0012, 0.0, body));
    let window = sdbox(q + vec2<f32>(hw * ar * 0.4, -hw * 0.02), vec2<f32>(hw * ar * 0.22, hw * 0.22));
    lamps = max(lamps, ss(0.0008, 0.0, window) * ss(0.25 + 0.1 * f32(i), 0.6 + 0.05 * f32(i), dusk));
  }

  // palms on the floor of the ravine: a leaning trunk, a crown of drooping fronds
  var bxs = array<f32, 6>(0.16, 0.24, 0.31, 0.47, 0.55, 0.62);
  var hts = array<f32, 6>(0.06, 0.075, 0.05, 0.07, 0.055, 0.045);
  var leans = array<f32, 6>(0.25, -0.1, 0.15, -0.2, 0.1, 0.3);
  for (var i = 0; i < 6; i = i + 1) {
    let bx = bxs[i];
    let ht = hts[i];
    let lean = leans[i];
    let base = vec2<f32>(bx * ar, floor_y(bx) + 0.008);
    let top = base + vec2<f32>(lean * ht * 0.5, -ht);
    let p = vec2<f32>(X * ar, Y);
    let trunk = sdseg(p, base, top) - 0.0022;
    var crown = 1.0;
    for (var f = 0; f < 7; f = f + 1) {
      let a = f32(f) / 7.0 * 6.283 + 0.4;
      let tip = top + vec2<f32>(cos(a) * ht * 0.5, abs(sin(a)) * ht * 0.22 - sin(a) * ht * 0.18 + ht * 0.08);
      let mid = (top + tip) * 0.5 - vec2<f32>(0.0, ht * 0.12);
      crown = min(crown, min(sdseg(p, top, mid), sdseg(p, mid, tip)) - 0.0018);
    }
    c = mix(c, vec3<f32>(0.42, 0.33, 0.24) * light, ss(0.0008, 0.0, trunk));
    let leaf = mix(vec3<f32>(0.22, 0.38, 0.2), vec3<f32>(0.32, 0.5, 0.25), hash2(vec2<f32>(f32(i), 3.0)));
    c = mix(c, leaf * light, ss(0.0008, 0.0, crown));
  }

  // the ledge you stand on: warm rock in front of you, cracked, with dry grass
  let lt = ledge_y(X);
  if (Y > lt) {
    let d = clamp((Y - lt) / 0.2, 0.0, 1.0);
    var rock = mix(vec3<f32>(0.6, 0.45, 0.32), vec3<f32>(0.36, 0.26, 0.2), d);
    let crack = ss(0.015, 0.0, abs(fbm(pt * 0.012 + sd * 2.0) - 0.5)) * ss(0.3, 0.7, noise2(pt * 0.01));
    rock = rock * (1.0 - 0.12 * crack) * (0.94 + 0.1 * fbm(pt * 0.05));
    c = rock * mix(vec3<f32>(0.9), light, 0.6);
    // the rim catches the light
    c = c + vec3<f32>(0.2, 0.15, 0.08) * ss(0.006, 0.0, Y - lt) * (1.0 - dusk);
  }
  let grass = ss(0.012, 0.0, abs(Y - lt + 0.004)) * ss(0.6, 0.8, noise2(vec2<f32>(pt.x * 0.9, 1.0)));
  c = mix(c, vec3<f32>(0.7, 0.62, 0.36) * light, grass * 0.7);

  // dusk deepens it all toward blue; the board's tooth over everything
  c = mix(c, c * vec3<f32>(0.5, 0.48, 0.82), dusk * 0.6 * ss(hz - 0.02, hz + 0.08, Y));
  c = mix(c, vec3<f32>(1.0, 0.78, 0.38), lamps);
  c = c * (1.0 + 0.05 * tooth);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
