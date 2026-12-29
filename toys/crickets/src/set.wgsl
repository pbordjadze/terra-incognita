// The set behind the cel, as the Fleischer studio built its "setback" for the Stereoptical Process (1936):
// a modelled miniature set in pie-slice segments on a turntable twelve feet across, the camera level with it
// and the turntable's axis its vanishing point (the lens set for "an infinity of six feet"), the cel held
// upright in a frame between. As a character walks, the set behind the frame is turned a step, so the
// scenery moves past, the near part "more rapidly" than the far. Background lamps through turning light
// wheels light the models (the patent, US 2,054,414), so the one set shows dusk, moonlight and dawn; a sky
// card stands at the axis.
//
// What is modelled (units: the turntable's radius is 1, y up from its top): at the rim, nearest the camera, a
// bank of shrubs and vines, clump by clump, some tall and some cut low so the far set shows through; a
// split-rail fence row half way in, its posts leaning, a tangle of vines along it; toward the axis a low hill
// with an orchard, Ballou Hall on its top with its cupola and a few lit windows, and on the far side of the
// turn a farmhouse with its porch lamp. Each model is painted in gouache (the brush's mottling is on the
// model, so it turns with it), lit by the lamps, shadowed and hazed with distance; models are made smaller
// toward the axis than perspective alone would make them (the sets were "not built to scale").
//
// p0: the turntable's angle (radians), the night (0 dusk .. 1 late; past 1 the day), the drawing, pixels a point.
// p1: the lens's focal length (frame heights), the camera's height over the turntable, its place sideways,
//     the horizon (fraction of the frame's height from the top).

const AXIS: f32 = 1.12;
const TAU: f32 = 6.2831853;

fn fbm(p: vec2<f32>) -> f32 {
  return noise2(p) * 0.55 + noise2(p * 2.1 + 3.7) * 0.3 + noise2(p * 4.3 + 9.1) * 0.15;
}

// the gouache: a little mottling and the brush's direction
fn paint(c: vec3<f32>, q: vec2<f32>, streak: vec2<f32>) -> vec3<f32> {
  let m = (noise2(q * 70.0) - 0.5) * 0.08 + (noise2(q * streak) - 0.5) * 0.09;
  return c * (1.0 + m);
}

// the light wheels' colour through the night (background lamps)
fn wheel(n: f32) -> vec3<f32> {
  let dusk = vec3<f32>(1.05, 0.92, 0.95);
  let moon = vec3<f32>(0.86, 0.98, 1.25);
  let late = vec3<f32>(0.72, 0.84, 1.12);
  let dawn = vec3<f32>(1.30, 1.0, 1.04);
  let day = vec3<f32>(1.9, 1.8, 1.6);
  if (n < 1.0) {
    let a = smoothstep(0.0, 0.16, n);
    let b = smoothstep(0.6, 1.0, n);
    return mix(mix(dusk, moon, a), late, b);
  }
  let k = clamp((n - 1.0) / 0.13, 0.0, 1.0);
  if (k < 0.3) { return mix(late, dawn, k / 0.3); }
  if (k < 0.6) { return mix(dawn, day, (k - 0.3) / 0.3); }
  return mix(day, dusk, (k - 0.6) / 0.4);
}

// the sky card at the axis: painted night, the moon with an airbrushed halo, stars
fn sky(q: vec2<f32>, hz: f32, aspect: f32) -> vec3<f32> {
  let t = clamp(q.y / hz, 0.0, 1.0);
  var c = mix(vec3<f32>(0.035, 0.05, 0.15), vec3<f32>(0.17, 0.25, 0.37), pow(t, 1.5));
  c = paint(c, q, vec2<f32>(6.0, 60.0));
  // the moon up to the left of a wide frame; in a tall one up to the right, below the phone's words
  var m = vec2<f32>(-0.28 * aspect, hz * 0.30);
  if (aspect < 1.0) { m = vec2<f32>(0.26 * aspect, hz * 0.62); }
  let d = length(q - m);
  c = c + vec3<f32>(0.45, 0.55, 0.70) * 0.30 * exp(-d / 0.09) + vec3<f32>(0.2, 0.26, 0.36) * 0.25 * exp(-d / 0.35);
  let disc = 1.0 - smoothstep(0.050, 0.053, d);
  let face = vec3<f32>(0.99, 0.97, 0.86) * (0.92 + 0.08 * noise2(q * 90.0)) - vec3<f32>(0.10, 0.10, 0.06) * step(0.62, noise2((q - m) * 40.0 + 2.0));
  c = mix(c, face, disc);
  let g = 0.032;
  let cell = floor(q / g);
  let h = hash2(cell);
  if (h > 0.72 && q.y < hz - 0.03) {
    let o = (cell + vec2<f32>(hash2(cell + 1.3), hash2(cell + 7.1))) * g;
    let r = 0.0012 + 0.0028 * pow(hash2(cell + 4.0), 3.0);
    let s = 1.0 - smoothstep(r * 0.6, r, length(q - o));
    c = mix(c, vec3<f32>(0.95, 0.93, 0.82), s * (0.5 + 0.5 * hash2(cell + 2.0)));
  }
  return c;
}

// A ring of `n` cells round the axis: the cell a point (in the turntable's frame) is in, and the point in
// that cell's own frame (x along the ring, y up, z outward from the axis). Returns (x, y, z, id).
fn cell_of(q: vec3<f32>, n: f32) -> vec4<f32> {
  let w = TAU / n;
  let a = atan2(q.x, -q.z);
  let id = floor(a / w + 0.5);
  let b = id * w;
  let sb = sin(b);
  let cb = cos(b);
  let rad = q.x * sb - q.z * cb;
  let tan = q.x * cb + q.z * sb;
  return vec4<f32>(tan, q.y, rad, id - n * floor(id / n));
}

fn box(p: vec3<f32>, b: vec3<f32>) -> f32 {
  let d = abs(p) - b;
  return length(max(d, vec3<f32>(0.0))) + min(max(d.x, max(d.y, d.z)), 0.0);
}

// the ground modelled on the turntable: the meadow's swells, the hill toward the axis
fn ground_h(q: vec3<f32>) -> f32 {
  let r = length(q.xz);
  let a = atan2(q.x, -q.z);
  let hill = 0.115 * smoothstep(0.46, 0.04, r) * (0.62 + 0.38 * sin(2.0 * a + 0.7)) + 0.03 * smoothstep(0.5, 0.0, r) * sin(5.0 * a + 2.0) * smoothstep(0.0, 0.2, r);
  let swell = 0.006 * sin(a * 11.0 + r * 9.0) * sin(r * 21.0);
  return max(hill, 0.0) + swell;
}

// where the two buildings stand (their angles on the turntable, their distance from the axis)
const HALL_A: f32 = 0.35;
const HALL_R: f32 = 0.20;
const FARM_A: f32 = 3.3;
const FARM_R: f32 = 0.30;

// a building's own frame: x along the ring, y up from its foot, z outward
fn place(q: vec3<f32>, a: f32, r: f32) -> vec3<f32> {
  let sb = sin(a);
  let cb = cos(a);
  let rad = q.x * sb - q.z * cb - r;
  let tan = q.x * cb + q.z * sb;
  let foot = ground_h(vec3<f32>(sb * r, 0.0, -cb * r));
  return vec3<f32>(tan, q.y - foot, rad);
}

// Ballou Hall: a long block of three storeys, a low hipped roof and a cupola
fn hall(p: vec3<f32>) -> f32 {
  var d = box(p - vec3<f32>(0.0, 0.017, 0.0), vec3<f32>(0.040, 0.017, 0.012));
  let roof_y = p.y - 0.034;
  let roof = max(box(p - vec3<f32>(0.0, 0.040, 0.0), vec3<f32>(0.042, 0.006, 0.014)), (abs(p.z) * 0.7 + roof_y) - 0.008);
  d = min(d, roof);
  d = min(d, box(p - vec3<f32>(0.0, 0.050, 0.0), vec3<f32>(0.005, 0.007, 0.005)));
  d = min(d, length(p - vec3<f32>(0.0, 0.058, 0.0)) - 0.0055);
  return d;
}

// a farmhouse with a gabled roof and a chimney
fn farm(p: vec3<f32>) -> f32 {
  var d = box(p - vec3<f32>(0.0, 0.012, 0.0), vec3<f32>(0.020, 0.012, 0.014));
  let roof = max(box(p - vec3<f32>(0.0, 0.030, 0.0), vec3<f32>(0.022, 0.010, 0.016)), abs(p.z) * 0.9 + (p.y - 0.024) - 0.010);
  d = min(d, roof);
  d = min(d, box(p - vec3<f32>(0.012, 0.036, 0.0), vec3<f32>(0.003, 0.008, 0.003)));
  return d;
}

// the orchard and the woods on the hill: round-crowned trees on trunks, one to a cell
fn trees(q: vec3<f32>) -> vec2<f32> {
  let c = cell_of(q, 22.0);
  let h = hash2(vec2<f32>(c.w, 3.0));
  let r0 = 0.16 + 0.20 * hash2(vec2<f32>(c.w, 5.0));
  let w = TAU / 22.0 * r0;
  let rad = min(0.012 + 0.014 * hash2(vec2<f32>(c.w, 7.0)), 0.4 * w);
  let sb = sin(c.w * TAU / 22.0);
  let cb = cos(c.w * TAU / 22.0);
  let foot = ground_h(vec3<f32>(sb * r0, 0.0, -cb * r0));
  let p = vec3<f32>(c.x, c.y - foot, c.z - r0);
  let crown = length((p - vec3<f32>(0.0, rad * 1.5 + 0.006, 0.0)) / vec3<f32>(1.0, 0.9, 1.0)) - rad;
  let trunk = max(length(p.xz) - 0.0018, abs(p.y - 0.006) - 0.006);
  // a few cells stand empty, and none near the two buildings
  let near = min(abs(c.w - floor(HALL_A / (TAU / 22.0) + 0.5)), 1.0);
  if (h < 0.3 || near < 0.5) { return vec2<f32>(0.05, 0.0); }
  // the crown's leaves modelled in lumps
  let lumps = 0.0018 * sin(p.x * 900.0) * sin(p.y * 870.0) * sin(p.z * 910.0);
  return vec2<f32>(min(crown * 0.9 + lumps, trunk), select(4.0, 3.0, crown < trunk));
}

// the split-rail fence half way out, and its tangle of vines
const FENCE_R: f32 = 0.56;
fn fence(q: vec3<f32>) -> vec2<f32> {
  let r = length(q.xz);
  let g = ground_h(q);
  let c = cell_of(q, 96.0);
  let lean = (hash2(vec2<f32>(c.w, 11.0)) - 0.5) * 0.25;
  let pp = vec3<f32>(c.x - (c.y - g) * lean, c.y - g, c.z - FENCE_R);
  let post = box(pp - vec3<f32>(0.0, 0.022, 0.0), vec3<f32>(0.0022, 0.022, 0.0022));
  let sag = 0.002 * sin(c.x * 80.0);
  let rail1 = length(vec2<f32>(r - FENCE_R, q.y - g - 0.016 - sag)) - 0.0022;
  let rail2 = length(vec2<f32>(r - FENCE_R, q.y - g - 0.034 + sag)) - 0.0022;
  let wood = min(post, min(rail1, rail2));
  // vines heaped along it, thick in some stretches and thin in others
  let v = cell_of(q, 48.0);
  let big = hash2(vec2<f32>(v.w, 13.0));
  let vr = 0.008 + 0.022 * big * big;
  let vp = vec3<f32>(v.x, v.y - g - vr * 0.5, (v.z - FENCE_R - 0.012) * 1.3);
  var vine = length(vp) - vr;
  vine = vine + 0.002 * sin(q.x * 700.0) * sin(q.y * 650.0) * sin(q.z * 720.0);
  if (wood < vine) { return vec2<f32>(wood, 5.0); }
  return vec2<f32>(vine * 0.85, 6.0);
}

// the bank of shrubs and vines at the rim, in two staggered rows of clumps, some cut low for a clearing
fn bank(q: vec3<f32>) -> f32 {
  var d = 1.0;
  for (var k = 0; k < 2; k = k + 1) {
    let n = 54.0;
    let off = f32(k) * 0.5 * TAU / n;
    let sb = sin(off);
    let cb = cos(off);
    let qq = vec3<f32>(q.x * cb + q.z * sb, q.y, -q.x * sb + q.z * cb);
    let c = cell_of(qq, n);
    let id = c.w + f32(k) * 100.0;
    // a slow swell along the ring: stretches of tall bank, and clearings
    let ring = sin(c.w * TAU / n * 3.0 + f32(k)) * 0.5 + 0.5;
    let tall = ring * ring * (0.6 + 0.4 * hash2(vec2<f32>(id, 2.0)));
    let r0 = 0.88 + 0.06 * f32(k) + 0.03 * (hash2(vec2<f32>(id, 4.0)) - 0.5);
    let w = TAU / n * r0;
    let rad = min(0.011 + 0.019 * tall, 0.55 * w);
    let p = vec3<f32>(c.x, c.y - rad * (0.3 + 0.6 * tall), c.z - r0);
    d = min(d, length(p / vec3<f32>(1.3, 1.0 + 0.5 * tall, 1.0)) - rad);
  }
  // modelled leaves: the surface broken into lumps
  return d * 0.8 + 0.003 * sin(q.x * 380.0) * sin(q.y * 410.0) * sin(q.z * 395.0);
}

// The set in the turntable's frame: (distance, which model)
//   1 ground, 2 the hall, 3 tree crown, 4 trunk, 5 fence wood, 6 fence vines, 7 bank, 8 farmhouse
fn map(q: vec3<f32>) -> vec2<f32> {
  var best = vec2<f32>((q.y - ground_h(q)) * 0.8, 1.0);
  let r = length(q.xz);
  if (r < 0.44) {
    let t = trees(q);
    if (t.x < best.x) { best = t; }
    let h = hall(place(q, HALL_A, HALL_R));
    if (h < best.x) { best = vec2<f32>(h, 2.0); }
    let f = farm(place(q, FARM_A, FARM_R));
    if (f < best.x) { best = vec2<f32>(f, 8.0); }
  } else {
    best.x = min(best.x, max(0.44 - r, 0.0) + 0.02);
    if (r > FENCE_R - 0.06 && r < FENCE_R + 0.06) {
      let f = fence(q);
      if (f.x < best.x) { best = f; }
    } else {
      best.x = min(best.x, abs(r - FENCE_R) - 0.05);
    }
    if (r > 0.8) {
      let b = bank(q);
      if (b < best.x) { best = vec2<f32>(b, 7.0); }
    } else {
      best.x = min(best.x, 0.8 - r + 0.01);
    }
  }
  return best;
}

// the camera's space to the turntable's: the axis stands AXIS ahead, turned by the angle
fn table(p: vec3<f32>, turn: f32) -> vec3<f32> {
  let x = p.x;
  let z = p.z - AXIS;
  let s = sin(turn);
  let c = cos(turn);
  return vec3<f32>(c * x - s * z, p.y, s * x + c * z);
}

fn normal(q: vec3<f32>) -> vec3<f32> {
  let e = 0.0012;
  let k = vec2<f32>(1.0, -1.0);
  return normalize(k.xyy * map(q + k.xyy * e).x + k.yyx * map(q + k.yyx * e).x + k.yxy * map(q + k.yxy * e).x + k.xxx * map(q + k.xxx * e).x);
}

fn shadow(q: vec3<f32>, l: vec3<f32>) -> f32 {
  var s = 1.0;
  var t = 0.006;
  for (var i = 0; i < 14; i = i + 1) {
    let h = map(q + l * t).x;
    s = min(s, 10.0 * h / t);
    t = t + clamp(h, 0.006, 0.05);
    if (s < 0.02 || t > 0.5) { break; }
  }
  return clamp(s, 0.0, 1.0);
}

// each model's paint, in its own place on the turntable (so the brushwork turns with it)
fn colour(id: f32, q: vec3<f32>) -> vec3<f32> {
  let r = length(q.xz);
  if (id < 1.5) {
    // the meadow painted on the turntable: grey-green swells, the brush's short strokes of grass
    var c = mix(vec3<f32>(0.13, 0.22, 0.17), vec3<f32>(0.06, 0.12, 0.09), smoothstep(0.3, 0.9, r));
    c = c * (0.85 + 0.3 * noise2(q.xz * 30.0));
    let blades = noise2(vec2<f32>(atan2(q.x, -q.z) * 260.0, r * 60.0));
    c = c * (0.85 + 0.25 * blades);
    // the hill's grass lighter, moonlit
    c = mix(c, vec3<f32>(0.16, 0.24, 0.20), smoothstep(0.45, 0.15, r));
    return paint(c, q.xz, vec2<f32>(200.0, 10.0));
  }
  if (id < 2.5) {
    // the hall's brick, under its dark roof
    let p = place(q, HALL_A, HALL_R);
    var c = paint(vec3<f32>(0.36, 0.22, 0.17), q.xz, vec2<f32>(40.0, 90.0));
    if (p.y > 0.034) { c = vec3<f32>(0.14, 0.15, 0.18); }
    if (p.y > 0.043) { c = vec3<f32>(0.80, 0.78, 0.70); }
    return c;
  }
  if (id < 3.5) {
    let h = hash2(vec2<f32>(floor(atan2(q.x, -q.z) / (TAU / 22.0) + 0.5), 9.0));
    return paint(mix(vec3<f32>(0.07, 0.17, 0.10), vec3<f32>(0.13, 0.22, 0.10), h), q.xz + q.y, vec2<f32>(90.0, 90.0));
  }
  if (id < 4.5) { return vec3<f32>(0.18, 0.12, 0.08); }
  if (id < 5.5) { return paint(vec3<f32>(0.36, 0.30, 0.24), q.xz + q.y, vec2<f32>(300.0, 30.0)); }
  if (id < 6.5) { return paint(vec3<f32>(0.08, 0.18, 0.10), q.xz + q.y, vec2<f32>(120.0, 120.0)); }
  if (id < 7.5) {
    let lv = noise2(vec2<f32>(atan2(q.x, -q.z) * 120.0, q.y * 140.0));
    return paint(vec3<f32>(0.05, 0.13, 0.08) * (0.7 + 0.6 * lv), q.xz + q.y, vec2<f32>(80.0, 80.0));
  }
  let p = place(q, FARM_A, FARM_R);
  var c = paint(vec3<f32>(0.78, 0.74, 0.64), q.xz, vec2<f32>(20.0, 200.0));
  if (p.y > 0.024) { c = vec3<f32>(0.22, 0.12, 0.10); }
  return c;
}

// the lit windows: Ballou Hall's few, the farmhouse's porch lamp
fn glow(id: f32, q: vec3<f32>) -> vec3<f32> {
  if (id > 1.5 && id < 2.5) {
    let p = place(q, HALL_A, HALL_R);
    if (p.z < 0.0105 || p.y > 0.032) { return vec3<f32>(0.0); }
    let wx = (p.x + 0.036) / 0.072 * 9.0;
    let wy = (p.y - 0.004) / 0.028 * 3.0;
    if (wx < 0.0 || wx > 9.0 || wy < 0.0 || wy > 3.0) { return vec3<f32>(0.0); }
    let cw = floor(vec2<f32>(wx, wy));
    let f = fract(vec2<f32>(wx, wy));
    let lit = step(0.55, hash2(cw + 11.0));
    let pane = step(0.28, f.x) * step(f.x, 0.72) * step(0.2, f.y) * step(f.y, 0.8);
    return vec3<f32>(1.0, 0.78, 0.42) * pane * lit * 1.4;
  }
  if (id > 7.5) {
    let p = place(q, FARM_A, FARM_R);
    let lamp = length(p - vec3<f32>(-0.008, 0.010, 0.014));
    return vec3<f32>(1.0, 0.80, 0.45) * (1.0 - smoothstep(0.0015, 0.0035, lamp)) * 2.0;
  }
  return vec3<f32>(0.0);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let turn = u.p0.x;
  let n = u.p0.y;
  let f = max(u.p1.x, 0.2);
  let eye = u.p1.y;
  let side = u.p1.z;
  let hz = u.p1.w;
  // the lens shifted so the horizon (the axis) stands at hz: the camera itself looks level
  let sx = (px.x - u.size.x * 0.5) / u.size.y;
  let sy = (px.y - u.size.y * hz) / u.size.y;
  let dir = normalize(vec3<f32>(sx, -sy, f));
  let o = vec3<f32>(side, eye, 0.0);
  let lamp = wheel(n);
  // the sky card at the axis, painted; it hardly moves
  let card = vec2<f32>(sx, sy + hz) + vec2<f32>(turn * 0.03, 0.0);
  var c = sky(card, hz, u.size.x / u.size.y) * lamp;
  // march from the cel's frame to the sky card
  var t = 0.08 / dir.z;
  let far = (AXIS + 0.02) / dir.z;
  var hit = false;
  var id = 0.0;
  var q = vec3<f32>(0.0);
  for (var i = 0; i < 72; i = i + 1) {
    let p = o + dir * t;
    if (p.y > 0.24 && dir.y > 0.0) { break; }
    q = table(p, turn);
    let m = map(q);
    if (m.x < 0.0008 * t) { hit = true; id = m.y; break; }
    t = t + m.x;
    if (t > far) { break; }
  }
  if (hit) {
    let nrm = normal(q);
    // the background lamps stand high to the left of the camera; the moon's light from behind
    let lw = normalize(vec3<f32>(-0.55, 0.75, 0.35));
    let lt = table(o + lw, turn) - table(o, turn);
    let back = table(o + normalize(vec3<f32>(0.3, 0.5, 1.0)), turn) - table(o, turn);
    let base = colour(id, q);
    let sh = shadow(q + nrm * 0.002, lt);
    let diff = max(dot(nrm, lt), 0.0) * sh;
    let amb = 0.45 + 0.3 * nrm.y;
    let rim = pow(max(dot(nrm, -back), 0.0), 3.0) * 0.0 + pow(1.0 - max(dot(nrm, -dir), 0.0), 3.0) * 0.25;
    var col = base * (amb + 1.5 * diff) + vec3<f32>(0.16, 0.20, 0.28) * rim * sh;
    // the haze: the far models greyed toward the sky card, as the lamps fall away from them
    let haze = smoothstep(0.25, 1.15, t);
    col = mix(col, vec3<f32>(0.11, 0.16, 0.24), haze * 0.55);
    // the lens at its "six-foot infinity": the near rim's models are a little dark and soft
    col = col * (0.75 + 0.25 * smoothstep(0.1, 0.4, t));
    c = col * lamp + glow(id, q);
  }
  // the lamps' pool: brightest up left, falling away
  let pool = 1.0 - 0.22 * length((px / u.size - vec2<f32>(0.3, 0.25)) * vec2<f32>(1.0, 0.8));
  c = c * pool;
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
