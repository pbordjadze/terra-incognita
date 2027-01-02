// One drawing on its frame of the Animographe's 70 mm strip, as the light table shows it from behind: colour
// laid on the gelatine in flat washes (the deep sea, the shallow plateau barely paler, the bloom's two
// strengths, the land), and black ink only at the edges ("au trait"). The main island is left to
// `island.wgsl`, which draws it finer over this. Each drawing is drawn anew, so the hand's line
// and the washes' unevenness wander a little from one drawing to the next.
//
// world: km on the map. The field (the simulation's 8 km cells, blended): x chlorophyll (mg/m³), y iron, z depth (km), w signed
// distance to the coast (tens of km, land positive).
// p0: the drawing's number, pixels a point. p1: the main island's box (km: x0, y0, x1, y1), drawn over this.

// the bloom's two washes, in stops above the open sea: green from 0.87 mg/m³, yellow from 1.9
const LOW: f32 = 1.8;
const HIGH: f32 = 2.9;

fn tap(c: vec2<f32>) -> vec4<f32> {
  return fld(clamp(c, vec2<f32>(0.5), u.grid - vec2<f32>(0.5)));
}

// the field at a cell position through a cubic B-spline (four of the sampler's blends), so a level of it
// runs round, as a brush's edge does, not along the cells' facets
fn spline(c: vec2<f32>) -> vec4<f32> {
  let t = c - vec2<f32>(0.5);
  let i = floor(t);
  let f = t - i;
  let f2 = f * f;
  let f3 = f2 * f;
  let w0 = (1.0 - 3.0 * f + 3.0 * f2 - f3) / 6.0;
  let w1 = (4.0 - 6.0 * f2 + 3.0 * f3) / 6.0;
  let w2 = (1.0 + 3.0 * f + 3.0 * f2 - 3.0 * f3) / 6.0;
  let w3 = f3 / 6.0;
  let g0 = w0 + w1;
  let g1 = w2 + w3;
  let a = i + vec2<f32>(0.5) - vec2<f32>(1.0) + w1 / g0;
  let b = i + vec2<f32>(0.5) + vec2<f32>(1.0) + w3 / g1;
  return (tap(a) * g0.x + tap(vec2<f32>(b.x, a.y)) * g1.x) * g0.y
    + (tap(vec2<f32>(a.x, b.y)) * g0.x + tap(b) * g1.x) * g1.y;
}

// the field at a point (km), the spline's blend widened by half a cell more, so a corner the water left in
// the cells is drawn as a curve
fn cell_at(km: vec2<f32>) -> vec4<f32> {
  let c = km / 8.0;
  let o = 0.45;
  return 0.25 * (spline(c + vec2<f32>(o, o)) + spline(c + vec2<f32>(-o, o)) + spline(c + vec2<f32>(o, -o)) + spline(c - vec2<f32>(o, o)));
}

// the drawing's strength of bloom, as stops above the open sea's 0.25 mg/m³
fn stops(chl: f32) -> f32 {
  return log2(max(chl, 0.05) / 0.25);
}

// an ink line along level `lev` of `f`, whose change a pixel is `fw`, half `w` pixels wide
fn ink(f: f32, lev: f32, fw: f32, w: f32) -> f32 {
  let d = abs(f - lev) / max(fw, 1e-5);
  return 1.0 - smoothstep(w * 0.55, w * 1.25, d);
}

// how far inside (pixels, up to `w`) the stronger side of level `lev` a pixel is: 1 at the edge, 0 beyond
fn rim(f: f32, lev: f32, fw: f32, w: f32) -> f32 {
  let inside = (f - lev) / max(fw, 1e-5);
  return step(0.0, inside) * (1.0 - smoothstep(0.0, w, inside));
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let d = u.p0.x;
  let k = u.p0.y;
  let s1 = vec2<f32>(fract(d * 0.6180339) * 97.0, fract(d * 0.4142135) * 89.0);
  // the hand's wander, new each drawing; the pen follows the brush's edge, as one hand laid both
  let hand = vec2<f32>(noise2(world / 60.0 + s1) - 0.5, noise2(world / 60.0 + s1 + vec2<f32>(31.0, 7.0)) - 0.5) * 6.0;
  let fc = cell_at(world + hand);
  let fl = fc;
  let l_line = stops(fl.x);
  let coast_line = fl.w;
  // (derivatives before any branch, as the browser's compiler asks)
  let w_l = fwidth(l_line);
  let w_c = fwidth(coast_line);
  let l = stops(fc.x);
  let w_b = fwidth(l);
  let w_d = fwidth(fc.z);

  let light = vec3<f32>(1.0, 0.975, 0.92);
  // few colours, flat and strong, on much paper: the sea a pale blue wash (the plateau a shade paler), the
  // bloom green, and yellow where it is thickest
  let deep = step(1.0, fc.z);
  var dye = mix(vec3<f32>(0.78, 0.89, 0.95), vec3<f32>(0.72, 0.85, 0.94), deep);
  dye = mix(dye, vec3<f32>(0.20, 0.64, 0.32), step(LOW, l));
  dye = mix(dye, vec3<f32>(0.99, 0.80, 0.10), step(HIGH, l));
  // the land (but the main island, drawn finer over this): moor and rock in ochre
  let boxed = step(u.p1.x, world.x) * step(world.x, u.p1.z) * step(u.p1.y, world.y) * step(world.y, u.p1.w);
  let land = step(0.0, fc.w) * (1.0 - boxed);
  dye = mix(dye, vec3<f32>(0.92, 0.42, 0.16), land);
  // a wash is nearly flat, only a little thicker where the brush paused
  let wash = 1.0 + (noise2(world / 110.0 + s1 * 0.5) - 0.5) * 0.05 + (noise2(vec2<f32>(dot(world, vec2<f32>(0.6, 0.8)) / 9.0, dot(world, vec2<f32>(-0.8, 0.6)) / 160.0) + s1) - 0.5) * 0.025;
  // where a wash dried, its dye ran to the edge and pooled there in a darker rim, inside the stronger one
  let rim_w = 5.0 * k;
  var pool = 0.0;
  pool = max(pool, rim(l, LOW, w_b, rim_w));
  pool = max(pool, rim(l, HIGH, w_b, rim_w));
  pool = max(pool, 0.5 * rim(fc.z, 1.0, w_d, rim_w) * (1.0 - step(LOW, l)));
  let dyed = dye * wash * (1.0 - 0.08 * pool * (1.0 - land));
  var c = light * clamp(dyed, vec3<f32>(0.0), vec3<f32>(1.0));

  // iron in the water, stippled in rust: a dot drawn where the pen happened to fall, more where more iron
  let cell = floor(px / (6.0 * k));
  let h = hash2(cell + s1);
  let at = (cell + vec2<f32>(hash2(cell - s1), hash2(cell + s1.yx))) * 6.0 * k;
  let dot_ = 1.0 - smoothstep(0.7 * k, 1.2 * k, length(px - at));
  let iron = step(h, clamp((fc.y - 0.06) * 0.5, 0.0, 0.42)) * dot_ * (1.0 - land);
  c = mix(c, vec3<f32>(0.55, 0.24, 0.10), iron * 0.9);

  // the ink, all of it black: the coast and the bloom's edges, each line's weight changing with the hand
  let weight = (0.85 + 0.5 * noise2(world / 30.0 + s1.yx)) * k;
  let coast = ink(coast_line, 0.0, w_c, 1.05 * weight) * (1.0 - boxed);
  let edge = max(ink(l_line, LOW, w_l, 1.05 * weight), ink(l_line, HIGH, w_l, 0.95 * weight)) * (1.0 - step(0.0, fl.w) * (1.0 - boxed));
  c = mix(c, vec3<f32>(0.07, 0.06, 0.07), max(edge, coast));
  return vec4<f32>(c, 1.0);
}
