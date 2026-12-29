// The bay painted onto the glass, one drawing at a time, over what was there: a few sweeps of the hand
// (`hand_at`) wipe the last drawing where they pass and lay this one in their own marks (`marks`, along the
// forms: the shore, the channel), and elsewhere the old drawing stays, breathed on, so every drawing still
// holds traces of the ones before, as Miailhe's plates do.
// p0: the drawing's number, pixels a point, the moon's age (0 to 1 of its month), the lights in the Mount.
// p1: how much of the last drawing a stroke wipes, the sea's level (m), motion (0 with Reduce Motion),
//     the night (0 to 1).
// The field, a cell each: the ground (m), the water over it (m; below zero on dry sand, `Bay::surface`), its
// quicksand (0 to 1), the water's edge creeping in (0 to 1). The view's numbers are view.rs's.

const YH: f32 = 0.2;
const VN: f32 = 0.3;
const VF: f32 = 8.0;
const P: f32 = 1.3;
const SX: f32 = 0.16;
const SXV: f32 = 0.22;
const UC: f32 = 0.55;
const U0: f32 = -9.0;
const U1: f32 = 9.0;
const V0: f32 = -0.6;
const V1: f32 = 8.0;
const MU: f32 = 0.35;
const MV: f32 = 5.8;

// The hand's strokes this drawing: a few long sweeps of the rag or the finger across the plate, each wiping
// what was under it and laying the paint again in its own direction. `hand_at` finds the stroke a point lies in
// (how firmly, 0 outside any), and leaves its direction and seed here for the marks `marks` lays.
var<private> hand_dir: vec2<f32> = vec2<f32>(1.0, 0.0);
var<private> hand_seed: f32 = 0.0;
// the way the forms run where a point lies (along the shore, the channel, the sand's slope), and how surely
var<private> form_dir: vec2<f32> = vec2<f32>(1.0, 0.0);
var<private> form_sure: f32 = 0.0;
// how much of a point is water (0 to 1), as `ground` found it
var<private> water: f32 = 0.0;
const STROKES: i32 = 9;

fn hand_at(px: vec2<f32>, k: f32) -> f32 {
  let n = u.p0.x;
  let sz = u.size;
  var best = 0.0;
  for (var i = 0; i < STROKES; i = i + 1) {
    let fi = f32(i);
    let h = vec2<f32>(n * 7.13 + fi * 1.71, fi * 3.7 + n * 0.37);
    // most sweeps go over the bay, where things move; the sky gets one now and then
    let c = vec2<f32>(hash2(h) * sz.x, mix(YH * 1.1, 1.0, hash2(h + 1.3)) * sz.y);
    // laid along the bay's lines, near level, as a hand sweeps across a plate before it
    let ang = (hash2(h + 2.9) - 0.5) * 0.8;
    let dir = vec2<f32>(cos(ang), sin(ang));
    let len = (0.28 + 0.4 * hash2(h + 4.1)) * sz.x;
    let wid = (0.03 + 0.05 * hash2(h + 5.3)) * sz.y;
    let d = px - c;
    let along = dot(d, dir);
    let t = along / len;
    // the sweep bends, as an arm's does
    let across = dot(d, vec2<f32>(-dir.y, dir.x)) - (hash2(h + 6.7) - 0.5) * 2.4 * wid * t * t * 4.0;
    // its edge ragged, the stroke thinning to its tail
    let rag = noise2(vec2<f32>(along / (11.0 * k), fi * 7.0 + n * 0.11)) - 0.5;
    let w = wid * (1.0 - 0.45 * clamp(t + 0.5, 0.0, 1.0));
    // rounded at its ends, as a stick's or a finger's stroke is
    let over = max(abs(t) - 0.5, 0.0) * len;
    let r = length(vec2<f32>(over, across)) / w;
    let inside = smoothstep(1.0, 0.72, r + rag * 0.5);
    if (inside > best) {
      best = inside;
      hand_dir = dir;
      hand_seed = fract(n * 0.131 + fi * 0.377) * 97.0;
    }
  }
  return best;
}

// The marks a stroke leaves, laid along it: the pastel's (or the finger's) drag, long and narrow, some darker
// where the stick pressed, some lighter where it skipped. 1 where it leaves the paint as it was.
fn marks(px: vec2<f32>, k: f32) -> vec3<f32> {
  // along the forms where they are plain, else the way the hand swept
  var d = hand_dir;
  if (form_sure > 0.0) {
    let f = select(form_dir, -form_dir, dot(form_dir, hand_dir) < 0.0);
    d = normalize(mix(hand_dir, f, form_sure) + vec2<f32>(1e-4, 0.0));
  }
  let q = vec2<f32>(dot(px, d), dot(px, vec2<f32>(-d.y, d.x))) / k;
  // the stick's ridges wander as the hand does
  let m = noise2(vec2<f32>(q.x / 34.0, q.y / 2.2 + 1.5 * noise2(vec2<f32>(q.x / 90.0, hand_seed))) + hand_seed);
  let m2 = noise2(vec2<f32>(q.x / 80.0, q.y / 4.0) + hand_seed * 1.7 + 31.0);
  let l = 0.95 + 0.1 * m - 0.1 * smoothstep(0.64, 0.86, m2) + 0.06 * smoothstep(0.68, 0.9, 1.0 - m2);
  // each sweep with its own stick: a little warmer or cooler than the last
  let tint = vec3<f32>(1.0) + (vec3<f32>(hash2(vec2<f32>(hand_seed, 1.0)), hash2(vec2<f32>(hand_seed, 2.0)), hash2(vec2<f32>(hand_seed, 3.0))) - 0.5) * vec3<f32>(0.05, 0.035, 0.06);
  return tint * l;
}

fn fbm(p: vec2<f32>) -> f32 {
  return noise2(p) * 0.55 + noise2(p * 2.1 + 3.1) * 0.3 + noise2(p * 4.3 + 7.7) * 0.15;
}

// the Mount against the sky, from the north, as from Genêts, painted in a few strokes: the granite rising
// steep out of the sand, wooded low on its western side; the town and its ramparts low on the eastern (left);
// above the rock the abbey's sheer walls (the Merveille's buttressed north face), the church's long roof on
// the summit, its square tower and the spire with the archangel. Half-widths at a height (x across from the
// spire, y up from the foot, in shares of the height to the spire's tip): the rock rises 92 m of the
// spire's 170 and more above the sea; the Merveille stands three storeys.
fn mount_rock(y: f32, west: bool) -> f32 {
  return select(0.72, 0.64, west) * pow(max(1.0 - y / 0.6, 0.0), 0.8);
}
// the buildings as a few blocks, unevenly placed, as they stand: the Merveille's tall buttressed block on
// the north-west (right), the abbey's lodgings lower on the east, older halls below them on both sides.
// Each is (x from, x to, y from, y to); `mount_blocks` is how much of a point lies in one (0 to 1), and how
// near that block's top the point is (0 at the top), for the roofs.
fn mount_block(x: f32, y: f32, b: vec4<f32>) -> vec2<f32> {
  // painted by hand: the walls not quite plumb, the roofs not quite level
  let xh = x + 0.012 * (noise2(vec2<f32>(y * 38.0, b.x * 9.0)) - 0.5);
  let yh = y + 0.008 * (noise2(vec2<f32>(x * 30.0, b.w * 9.0)) - 0.5);
  let e = min(min(xh - b.x, b.y - xh), min(yh - b.z, b.w - yh));
  return vec2<f32>(smoothstep(-0.007, 0.007, e), b.w - yh);
}
fn mount_blocks(x: f32, y: f32) -> vec2<f32> {
  // in any block; and under the tallest it is in, how far below that block's top
  var best = vec2<f32>(0.0, 0.0);
  let bs = array<vec4<f32>, 5>(
    vec4<f32>(-0.06, 0.29, 0.24, 0.555),
    vec4<f32>(-0.3, -0.03, 0.27, 0.47),
    vec4<f32>(-0.42, -0.2, 0.19, 0.37),
    vec4<f32>(0.2, 0.37, 0.2, 0.41),
    vec4<f32>(-0.19, 0.19, 0.5, 0.592),
  );
  for (var i = 0; i < 5; i = i + 1) {
    let m = mount_block(x, y, bs[i]);
    best.x = max(best.x, m.x);
    if (m.x > 0.5) { best.y = max(best.y, m.y); }
  }
  return best;
}
fn mount_church(y: f32) -> f32 {
  var c = 0.0;
  // the nave's long roof, its gables sloping in
  if (y >= 0.585 && y < 0.625) { c = 0.165; }
  if (y >= 0.625 && y < 0.67) { c = 0.18 - (y - 0.625) * 1.4; }
  // the square tower over the crossing, its pinnacles
  if (y < 0.775) { c = max(c, 0.05); }
  if (y >= 0.775 && y < 0.795) { c = max(c, 0.058); }
  // the spire, and the archangel at its tip
  if (y >= 0.775 && y < 0.975) { c = max(c, 0.034 * (1.0 - (y - 0.775) / 0.2) + 0.003); }
  if (y >= 0.975 && y < 1.0) { c = max(c, 0.007); }
  return c;
}
// the town on the eastern slope (roofs stepping up) and the ramparts round its foot (round towers)
fn mount_town(x: f32, y: f32) -> f32 {
  if (x > 0.0) { return 0.0; }
  let roofs = 0.84 - y * 1.9 + 0.025 * step(0.5, fract(y * 26.0));
  let towers = 0.88 + 0.035 * smoothstep(0.6, 0.9, abs(fract(-x * 3.3) * 2.0 - 1.0));
  var e = 0.0;
  if (y < 0.24) { e = roofs; }
  if (y < 0.075) { e = max(e, towers - y * 0.6); }
  return e;
}
// how much of a point is the Mount (0 to 1, its edge soft as paint)
fn mount_shape(q: vec2<f32>) -> f32 {
  let x = q.x + 0.02;
  let y = q.y;
  if (y < -0.05 || y > 1.0) { return 0.0; }
  let west = x > 0.0;
  let jag = 0.01 * sin(x * 37.0) + 0.007 * sin(x * 91.0 + 1.0);
  var e = mount_rock(y - jag, west);
  e = max(e, mount_church(y));
  e = max(e, mount_town(x, y));
  if (y < 0.035) { e = max(e, mount_rock(0.0, west) * 1.04 + 0.015 * sin(x * 40.0) - y * 1.6); }
  // its foot rubbed into the sand, unevenly, not cut along a line
  let foot = smoothstep(-0.045, 0.03, y + 0.012 * sin(x * 29.0) + 0.008 * sin(x * 71.0 + 2.0));
  return max(smoothstep(-0.006, 0.006, e - abs(x)), mount_blocks(x, y).x) * foot;
}

fn sky(px: vec2<f32>, y: f32, k: f32) -> vec3<f32> {
  let t = clamp(y / YH, 0.0, 1.0);
  var c = mix(vec3<f32>(0.56, 0.58, 0.66), vec3<f32>(0.97, 0.84, 0.62), pow(t, 1.2));
  c = mix(c, vec3<f32>(0.93, 0.70, 0.58), smoothstep(0.55, 1.0, t) * 0.25);
  // long pastel strokes of cloud
  let s = fbm(vec2<f32>(px.x / (220.0 * k), px.y / (26.0 * k)));
  c = mix(c, vec3<f32>(0.99, 0.91, 0.78), smoothstep(0.5, 0.8, s) * 0.6 * (1.0 - t * 0.4));
  c = mix(c, vec3<f32>(0.42, 0.45, 0.55), smoothstep(0.62, 0.85, fbm(px / (90.0 * k) + 11.0)) * 0.25);
  return c;
}

fn moon(px: vec2<f32>, c: vec3<f32>) -> vec3<f32> {
  let o = vec2<f32>(u.size.x * 0.2, u.size.y * 0.085);
  let r = u.size.y * 0.024;
  let q = (px - o) / r;
  let d = length(q);
  // its halo
  var out = c + vec3<f32>(0.10, 0.09, 0.07) * exp(-d * d * 0.35) * 0.8;
  if (d > 1.0) { return out; }
  let th = u.p0.z * 6.2831853;
  let edge = cos(th) * sqrt(max(1.0 - q.y * q.y, 0.0));
  var lit = 0.0;
  if (th < 3.14159265) { lit = smoothstep(-0.06, 0.06, q.x - edge); } else { lit = smoothstep(-0.06, 0.06, -edge - q.x); }
  let mare = fbm(q * 2.2 + 5.0);
  let bright = mix(vec3<f32>(0.99, 0.96, 0.86), vec3<f32>(0.86, 0.84, 0.76), smoothstep(0.5, 0.7, mare));
  let dark = mix(c, vec3<f32>(0.35, 0.38, 0.46), 0.6);
  return mix(out, mix(dark, bright, lit), smoothstep(1.0, 0.92, d));
}

// the field's cell under a point of the screen (no wobble)
fn cell_at(px: vec2<f32>) -> vec2<f32> {
  let h = u.size.y;
  let v = VF - pow(max((px.y / h - YH) / (1.0 - YH), 0.0), 1.0 / P) * (VF - VN);
  let uu = (px.x - u.size.x * 0.5) / (h * SX / (1.0 + SXV * v)) + UC;
  return vec2<f32>((uu - U0) / (U1 - U0) * u.grid.x, (v - V0) / (V1 - V0) * u.grid.y);
}

// the water and the ground's lie, for the way the marks run: a painter lays them along the forms
fn form_at(px: vec2<f32>, k: f32) {
  let e = 6.0 * k;
  let w = vec4<f32>(0.0, 1.0, 0.4, 0.0);
  let gx = dot(fld(cell_at(px + vec2<f32>(e, 0.0))) - fld(cell_at(px - vec2<f32>(e, 0.0))), w);
  let gy = dot(fld(cell_at(px + vec2<f32>(0.0, e))) - fld(cell_at(px - vec2<f32>(0.0, e))), w);
  let g = vec2<f32>(gx, gy);
  let l = length(g);
  if (l > 1e-4) {
    form_dir = vec2<f32>(-g.y, g.x) / l;
    form_sure = smoothstep(0.05, 0.3, l);
  }
}

fn ground(px: vec2<f32>, k: f32) -> vec4<f32> {
  let h = u.size.y;
  let y = px.y / h;
  let v = VF - pow(max((y - YH) / (1.0 - YH), 0.0), 1.0 / P) * (VF - VN);
  let kx = h * SX / (1.0 + SXV * v);
  let uu = (px.x - u.size.x * 0.5) / kx + UC;
  // the cell read a little off where it lies, as a hand paints an edge, never on the grid's lines
  let wob = vec2<f32>(fbm(vec2<f32>(uu * 6.0, v * 9.0)) - 0.5, fbm(vec2<f32>(uu * 6.0 + 17.0, v * 9.0)) - 0.5) * 1.3;
  let cell = vec2<f32>((uu - U0) / (U1 - U0) * u.grid.x, (v - V0) / (V1 - V0) * u.grid.y) + wob;
  let f = fld(cell);
  let z = f.x;
  let depth = f.y;
  let quick = f.z;
  let edge = f.w;
  let sea = u.p1.y;
  // the pastel's strokes, laid across the bay, and the hand's darker ones over them
  let st = fbm(vec2<f32>(uu * 9.0, v * 30.0));
  let fine = noise2(vec2<f32>(px.x / (5.0 * k), px.y / (1.6 * k)));
  let dash = smoothstep(0.62, 0.8, noise2(vec2<f32>(uu * 40.0, v * 160.0)));
  // dry sand: ochre to a pinkish grey; damp sand lower down darker and violet
  let dry = mix(vec3<f32>(0.80, 0.62, 0.40), vec3<f32>(0.86, 0.74, 0.58), st);
  let damp_amt = clamp(1.0 - (z - sea - 0.1) / 1.4, 0.0, 1.0) * 0.8 + clamp((3.6 - z) / 3.0, 0.0, 1.0) * 0.35;
  var c = mix(dry, vec3<f32>(0.52, 0.47, 0.50), damp_amt * (0.55 + 0.45 * st));
  c = mix(c, c * vec3<f32>(0.72, 0.64, 0.6), dash * 0.2);
  // the salt meadows on the shores, grazed green
  let meadow = smoothstep(6.0, 6.8, z) * select(1.0, 0.0, z > 40.0 || (v > 4.6 && v < 6.8));
  c = mix(c, mix(vec3<f32>(0.36, 0.42, 0.22), vec3<f32>(0.52, 0.55, 0.30), st), meadow);
  // the sky caught in the wet sand, in streaks
  let gloss = damp_amt * smoothstep(0.55, 0.75, fbm(vec2<f32>(uu * 3.0, v * 70.0)));
  c = mix(c, vec3<f32>(0.90, 0.86, 0.76), gloss * 0.4);
  // near water the sand is soaked and dark: a painted rim along every channel and the sea's edge
  let near = max(max(fld(cell + vec2<f32>(2.2, 0.0)).y, fld(cell - vec2<f32>(2.2, 0.0)).y), max(fld(cell + vec2<f32>(0.0, 2.2)).y, fld(cell - vec2<f32>(0.0, 2.2)).y));
  c = mix(c, vec3<f32>(0.38, 0.34, 0.36), smoothstep(0.03, 0.4, near) * smoothstep(0.1, 0.0, depth) * 0.3);
  // the sand the ebb has just left: soaked, darker, the sky shining in it
  let left = step(0.999, edge) * smoothstep(-0.02, -0.12, depth) * (1.0 - meadow);
  c = mix(c, vec3<f32>(0.47, 0.43, 0.46), left * 0.55);
  c = mix(c, vec3<f32>(0.86, 0.84, 0.80), left * smoothstep(0.5, 0.8, fbm(vec2<f32>(uu * 3.0, v * 40.0))) * 0.3);
  // quicksand: soaked sand that shines under a darker skin
  let qk = smoothstep(0.2, 0.5, quick);
  c = mix(c, vec3<f32>(0.42, 0.37, 0.40), qk * 0.75);
  c = mix(c, vec3<f32>(0.80, 0.80, 0.78), qk * smoothstep(0.6, 0.8, fbm(vec2<f32>(uu * 14.0, v * 50.0))) * 0.35);
  // the water: river and sea, deep blue-green, the sky's light running in strokes along it
  if (depth > 0.02) {
    let deep = clamp(depth / 3.0, 0.0, 1.0);
    var w = mix(vec3<f32>(0.42, 0.52, 0.54), vec3<f32>(0.12, 0.26, 0.34), deep);
    let flow = fbm(vec2<f32>(uu * 2.5 + u.p0.x * 0.03, v * 45.0));
    w = mix(w, vec3<f32>(0.88, 0.86, 0.78), smoothstep(0.6, 0.85, flow) * 0.3);
    // the water running: the rivers out to the sea (west, to the right) until the flood reaches them, then
    // the flood in up the channels (east, to the left), the deeper the faster; streaks of light drawn a little
    // further on at each drawing
    let sea_in = smoothstep(0.9, 0.99, edge);
    let fd = select(form_dir, -form_dir, (form_dir.x > 0.0) == (sea_in > 0.5));
    let al = dot(px, fd) / k;
    let ac = dot(px, vec2<f32>(-fd.y, fd.x)) / k;
    let pace = mix(0.035, 0.05 + 0.08 * deep, sea_in);
    let run = noise2(vec2<f32>(al / 40.0 - u.p0.x * pace, ac / 2.4));
    w = mix(w, vec3<f32>(0.9, 0.9, 0.84), smoothstep(0.62, 0.84, run) * 0.42 * smoothstep(0.05, 0.3, depth));
    // the flood's front in a channel (the bore, the mascaret of the big tides): where the sea's edge creeps
    // up the river's water, a broken line of white water running inland
    let bore = smoothstep(0.03, 0.25, edge) * (1.0 - smoothstep(0.75, 0.97, edge)) * smoothstep(0.05, 0.2, depth);
    let churn = noise2(vec2<f32>(ac / 3.0 + u.p0.x * 0.7, al / 9.0));
    w = mix(w, vec3<f32>(0.96, 0.95, 0.9), bore * (0.45 + 0.4 * churn));
    water = smoothstep(0.02, 0.12, depth);
    w = mix(w, w * 0.8, dash * 0.3);
    c = mix(c, w, smoothstep(0.02, 0.12, depth));
  }
  // the sea's edge: a line of foam, broken
  // the sea's edge: a line of foam along where the water meets the sand (the signed water crosses zero
  // between the cells, so it runs smooth), laid in broken strokes that the hand puts down a little
  // differently at each drawing
  let shore = 1.0 - smoothstep(0.0, 0.09, abs(depth - 0.03));
  let hand = noise2(vec2<f32>(uu * 34.0 + fract(u.p0.x * 0.13) * 50.0, v * 110.0));
  let foam = shore * smoothstep(0.05, 0.4, edge) * (0.45 + 0.55 * smoothstep(0.3, 0.7, hand));
  c = mix(c, vec3<f32>(0.97, 0.95, 0.88), clamp(foam * (0.6 + 0.4 * st), 0.0, 1.0) * 0.85);
  // the far shore past the bay, its polders and hedges
  if (v > VF - 0.35) {
    let hedge = smoothstep(0.45, 0.7, fbm(vec2<f32>(px.x / (30.0 * k), px.y / (6.0 * k))));
    c = mix(vec3<f32>(0.52, 0.56, 0.50), vec3<f32>(0.32, 0.36, 0.36), hedge);
    // poplars, dark dabs along the polders
    let tree = smoothstep(0.62, 0.9, fbm(vec2<f32>(px.x / (9.0 * k), px.y / (14.0 * k))));
    c = mix(c, vec3<f32>(0.30, 0.34, 0.33), tree * 0.6 * smoothstep(VF - 0.35, VF - 0.2, v));
  }
  // the wet flats mirror the sky, the more the wetter
  let sky_low = mix(vec3<f32>(0.95, 0.86, 0.66), vec3<f32>(0.62, 0.66, 0.72), clamp((y - YH) * 2.2, 0.0, 1.0));
  c = mix(c, sky_low, damp_amt * 0.22 + 0.25 * smoothstep(0.02, 0.1, depth));
  // the far bay pales into the haze
  c = mix(c, vec3<f32>(0.86, 0.80, 0.70), pow(clamp(v / VF, 0.0, 1.0), 1.6) * 0.4);
  return vec4<f32>(c * (0.97 + 0.06 * fine), clamp(damp_amt + smoothstep(0.02, 0.1, depth), 0.0, 1.0));
}

fn lights(px: vec2<f32>, b: vec2<f32>, s: f32, c: vec3<f32>) -> vec3<f32> {
  let n = i32(u.p0.w);
  var out = c;
  for (var i = 0; i < 60; i = i + 1) {
    if (i >= n) { break; }
    let fi = f32(i);
    // windows up the town and the abbey's walls, in turn
    let ly = 0.08 + 0.52 * hash2(vec2<f32>(fi, 4.1));
    let lx = (hash2(vec2<f32>(fi, 1.7)) - 0.6) * 0.9 * (1.0 - ly / 0.6);
    let o = b + vec2<f32>(lx, -ly) * s;
    let d = length(px - o) / (0.012 * s);
    out = out + vec3<f32>(1.0, 0.78, 0.38) * exp(-d * d) * 0.9;
  }
  return out;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let k = u.p0.y;
  let h = u.size.y;
  let y = px.y / h;
  let firm = hand_at(px, k);
  var c: vec3<f32>;
  if (y < YH) {
    c = moon(px, sky(px, y, k));
  } else {
    form_at(px, k);
    c = ground(px, k).rgb;
  }
  // the Mount
  let gm = pow((VF - MV) / (VF - VN), P);
  let km = h * SX / (1.0 + SXV * MV);
  let b = vec2<f32>(u.size.x * 0.5 + (MU - UC) * km, h * (YH + (1.0 - YH) * gm));
  let s = h * 0.2;
  let q = vec2<f32>((px.x - b.x) / s, (b.y - px.y) / s);
  let wob = (fbm(px / (8.0 * k) + u.p0.x * 0.0) - 0.5) * 0.02;
  let ms = mount_shape(q + vec2<f32>(wob, wob * 0.5));
  var glow = vec3<f32>(0.0);
  if (ms > 0.0) {
    let x = q.x + 0.02;
    let west = x > 0.0;
    // lit from the east, the left: the western side in shadow, in long upright strokes
    let stroke = fbm(vec2<f32>(q.x * 18.0, q.y * 5.0));
    let side = smoothstep(-0.28, 0.3, x + (stroke - 0.5) * 0.12);
    var mc = mix(vec3<f32>(0.66, 0.56, 0.50), vec3<f32>(0.31, 0.29, 0.37), side) * (0.92 + 0.14 * stroke);
    // the buildings' walls stand paler than the granite, a roof of slate along each block's top
    let bl = mount_blocks(x, q.y);
    let wall = bl.x;
    mc = mix(mc, mc * 1.16 + vec3<f32>(0.04, 0.035, 0.02), wall * (1.0 - side * 0.45));
    let roof = wall * smoothstep(0.02, 0.012, bl.y);
    mc = mix(mc, mix(vec3<f32>(0.40, 0.39, 0.46), vec3<f32>(0.25, 0.26, 0.33), side), roof * 0.8);
    // the Merveille's buttresses: upright strokes of shadow down its wall
    let rib = smoothstep(0.7, 0.98, abs(fract(x * 22.0 + 0.3 + 0.15 * noise2(vec2<f32>(q.y * 20.0, x * 5.0))) * 2.0 - 1.0)) * step(-0.06, x) * step(q.y, 0.555) * step(0.24, q.y);
    mc = mix(mc, mc * 0.78, rib * wall * (1.0 - roof) * 0.5);
    // the church's roofs and the spire in slate
    let slate = smoothstep(0.59, 0.6, q.y) * smoothstep(-0.01, 0.01, mount_church(q.y) - abs(x));
    mc = mix(mc, mix(vec3<f32>(0.36, 0.36, 0.44), vec3<f32>(0.24, 0.25, 0.33), side), slate * 0.85);
    // the town: small dabs of stone and slate up the eastern slope
    if (x < 0.0 && q.y > 0.03 && q.y < 0.3) {
      let dab = noise2(vec2<f32>(q.x * 90.0, q.y * 130.0));
      mc = mix(mc, vec3<f32>(0.76, 0.66, 0.56), smoothstep(0.7, 0.85, dab) * 0.35);
      mc = mix(mc, vec3<f32>(0.42, 0.42, 0.50), smoothstep(0.72, 0.86, 1.0 - dab) * 0.25);
    }
    // the woods low on the north-west side
    let wood = smoothstep(0.02, 0.14, x) * smoothstep(0.3, 0.12, q.y);
    mc = mix(mc, vec3<f32>(0.27, 0.32, 0.27), wood * 0.6);
    c = mix(c, mc, ms);
    glow = (lights(px, b, s, vec3<f32>(0.0)) * ms);
  }
  // the Mount's reflection in the water at its foot
  let rq = vec2<f32>(q.x, -q.y * 1.6);
  if (q.y < 0.0 && mount_shape(rq + vec2<f32>(wob * 3.0, 0.0)) > 0.5) {
    let wet = ground(px, k).a;
    c = mix(c, vec3<f32>(0.34, 0.32, 0.38), 0.4 * smoothstep(0.3, 0.9, wet));
  }
  // the pastel's tooth: where the stick skipped, the glass shows through, lighter
  let tooth = smoothstep(0.78, 0.92, noise2(vec2<f32>(px.x / (2.4 * k) + px.y / (9.0 * k), px.y / (1.3 * k))));
  c = mix(c, c * 1.12 + vec3<f32>(0.05, 0.045, 0.035), tooth * 0.45);
  // the marks of the hand that laid this drawing, where it swept
  c = c * mix(vec3<f32>(1.0), marks(px, k), smoothstep(0.05, 0.4, firm));
  // the night, when the tide comes in the dark
  c = mix(c, c * vec3<f32>(0.32, 0.36, 0.55), u.p1.w * 0.85);
  // the windows lit in the Mount, brighter as the dusk falls
  c = c + glow * (1.0 + u.p1.w * 1.2);
  // the wipe: under the hand's strokes the last drawing is taken off and this one laid (the rag's ridges
  // leaving a little of the old in lines along the stroke); elsewhere the old stays, only breathed on
  let ridge = noise2(vec2<f32>(dot(px, hand_dir) / (60.0 * k), dot(px, vec2<f32>(-hand_dir.y, hand_dir.x)) / (1.4 * k)) + hand_seed);
  let rest = select(clamp(u.p1.x * 0.45, 0.14, 1.0), 1.0, u.p1.x >= 1.0);
  // (water that runs is painted again more often: it moves)
  let a = clamp(mix(max(rest, water * 0.55), 0.97, firm * (0.72 + 0.28 * ridge)), 0.0, 1.0);
  return vec4<f32>(c * a, a);
}
