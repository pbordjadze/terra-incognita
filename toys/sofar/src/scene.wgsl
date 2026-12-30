// The test field (look.rs): what stands before the Toepler lens for one spark. Nothing here is light yet;
// this pass lays out what the second spark's light will pass through, and print.wgsl is the bench that
// turns it into a picture. Three things are written for every point of the field (r is left empty: the
// sea itself is still water, and only what bends light or stops it shows in Toepler's light):
//   g: what is opaque (the cut sheet-metal coasts, the ships and whales, the winter's brass ball);
//   b: what gives light of its own (sparks);
//   a: the air's density where a sound wave is: each ring, each call, the warm air rising over a find.
// The lens, the knife edge, the plate and the projector are print.wgsl's.

struct U { v: array<vec4<f32>, 60> };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var lin: sampler;
@group(0) @binding(2) var chart: texture_2d<f32>;
@group(0) @binding(3) var rays: texture_2d<f32>;

struct VO { @builtin(position) pos: vec4<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  return o;
}

const HALF_KM: f32 = 2400.0;
const SPAN_KM: f32 = 4800.0;
const RANGE_KM: f32 = 3000.0;
const DEPTH_KM: f32 = 6.0;
const PI: f32 = 3.14159265;

fn hash(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn noise(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), w.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), w.x), w.y);
}
fn fbm(p: vec2<f32>) -> f32 {
  return 0.5 * noise(p) + 0.3 * noise(p * 2.1 + 7.3) + 0.2 * noise(p * 4.3 + 1.7);
}


fn view_to_world(x: f32, y: f32) -> vec2<f32> {
  let h = u.v[2].z;
  let r = vec2<f32>(cos(h), -sin(h));
  let f = vec2<f32>(sin(h), cos(h));
  return x * r + y * f;
}
fn world_to_view(d: vec2<f32>) -> vec2<f32> {
  let h = u.v[2].z;
  return vec2<f32>(d.x * cos(h) - d.y * sin(h), d.x * sin(h) + d.y * cos(h));
}

// how far inside the chart a world point is: 1 well inside, falling to 0 at its edge, so the model sea
// thins away into still air rather than ending in a cut
fn inside(w: vec2<f32>) -> f32 {
  let e = HALF_KM - max(abs(w.x), abs(w.y));
  return smoothstep(0.0, 700.0, e);
}

// the chart at a world point (km from Bermuda): depth (km), coast distance (km, land positive)
fn sea_at(w: vec2<f32>) -> vec2<f32> {
  let uv = vec2<f32>((w.x + HALF_KM) / SPAN_KM, (HALF_KM - w.y) / SPAN_KM);
  if (uv.x < 0.0 || uv.y < 0.0 || uv.x > 1.0 || uv.y > 1.0) { return vec2<f32>(5.0, -60.0); }
  let s = textureSampleLevel(chart, lin, uv, 0.0).rg;
  return vec2<f32>(s.r * 6.5, (s.g * 255.0 - 128.0) * 0.5);
}

// a fin whale seen from above, cut from sheet metal: its body, its flippers, its flukes on their hinge (q in km:
// x across, y toward the head; L its length)
fn whale_top(q: vec2<f32>, L: f32, beat: f32) -> f32 {
  // the body: a pointed rostrum, broadest a third back, a long tail stock
  let s = q.y / L;
  var w = 0.0;
  if (s > 0.18) {
    w = 0.072 * L * sqrt(max(1.0 - (s - 0.18) / 0.32, 0.0));
  } else {
    let k = (0.18 - s) / 0.62;
    w = 0.072 * L * (1.0 - 0.86 * k * k);
  }
  var d = max(abs(q.x) - w, max(s - 0.5, -0.44 - s) * L);
  // flippers, small and swept back
  let fl = vec2<f32>(abs(q.x) - 0.1 * L, q.y - 0.16 * L);
  let fr = vec2<f32>(fl.x * 0.7 + fl.y * 0.71, -fl.x * 0.71 + fl.y * 0.7);
  d = min(d, length(fr / vec2<f32>(0.07 * L, 0.018 * L)) * 0.018 * L - 0.018 * L);
  // the flukes, a wide crescent hinged at the tail stock, beating as seen from above
  let a = 0.28 * sin(beat);
  let h = q - vec2<f32>(0.0, -0.43 * L);
  let r = vec2<f32>(h.x * cos(a) - h.y * sin(a), h.x * sin(a) + h.y * cos(a));
  let span = 0.15 * L;
  let x = clamp(r.x / span, -1.0, 1.0);
  let lead = -0.01 * L - 0.05 * L * x * x;
  let trail = lead - 0.045 * L * (1.0 - x * x) + 0.02 * L * (1.0 - abs(x)) * step(abs(x), 0.25);
  let fluke = max(max(abs(r.x) - span, r.y - lead), trail - r.y);
  d = min(d, fluke);
  return d;
}

// a ship, a cut sheet-metal hull (x across, y along, km)
fn ship_top(q: vec2<f32>) -> f32 {
  let L = 26.0;
  let s = clamp(q.y / L, -0.5, 0.5);
  let b = max(s + 0.1, 0.0) / 0.6;
  let w = 0.11 * L * (1.0 - b * b * 0.9);
  return max(abs(q.x) - w, abs(q.y) - 0.5 * L);
}



// how much of a call the channel brings back up near the surface `r` km out: the traced rays' top rows,
// bright in the convergence zones every 50 to 60 km, dark where the water lets it dive or bounce away
fn carry(r: f32) -> f32 {
  let x = clamp(r / RANGE_KM, 0.0, 1.0);
  var f = 0.0;
  for (var j = 0; j < 4; j++) {
    f = f + textureSampleLevel(rays, lin, vec2<f32>(x, (0.5 + f32(j)) * 0.012), 0.0).r;
  }
  return f * 0.25;
}

// a cut whale on the chart (q0 km from its middle, `a` its heading against the view's)
fn card(q0: vec2<f32>, a: f32, L: f32, beat: f32) -> f32 {
  let q = vec2<f32>(q0.x * cos(a) - q0.y * sin(a), q0.x * sin(a) + q0.y * cos(a));
  return whale_top(q, L, beat);
}


// The field at one point: what is opaque, what shines, the air's density.
struct F { op: f32, glow: f32, air: f32 };

fn solid(f: F, d: f32, foot: f32, a: f32) -> F {
  var o = f;
  o.op = max(o.op, a * (1.0 - smoothstep(-foot, foot, d)));
  return o;
}

// A spark's sound wave as Wood photographed it: a thin shell of compressed air with the thinner air
// behind it (`w` its thickness), so in the bench's light it is "a circle of light and shade". A whale a
// person swims marks its waves by its seat: 1 broken, 2 beaded, 3 doubled; the sea's own are whole.
fn shell(p: vec2<f32>, c: vec2<f32>, r: f32, w: f32, who: f32) -> f32 {
  let dv = p - c;
  let d = length(dv) - r;
  if (abs(d) > 9.0 * w) { return 0.0; }
  let ang = atan2(dv.y, dv.x) * r;
  var gap = 1.0;
  let k = i32(who + 0.5) % 4;
  if (k == 1) { gap = smoothstep(0.2, 0.35, fract(ang / (w * 22.0))); }
  if (k == 2) { gap = 1.0 - smoothstep(0.25, 0.4, abs(fract(ang / (w * 9.0)) - 0.5) * 2.0 - 0.2); }
  let b = (d + 2.2 * w) / (1.5 * w);
  var n = exp(-(d * d) / (w * w)) - 0.55 * exp(-b * b);
  if (k == 3) {
    let e = d + 4.5 * w;
    n = n + 0.8 * exp(-(e * e) / (w * w));
  }
  return n * gap;
}

// a call's waves: its front, and behind it the zones where the channel brought it back up near the
// surface (the traced rays' top rows), each a swell of the air's density (`fr`: its source, how far out,
// how strong; `who` its mark)
fn call_air(rel: vec2<f32>, fr: vec4<f32>, foot: f32, who: f32, heard: bool) -> f32 {
  let r = length(rel - fr.xy);
  let d = r - fr.z;
  let up = 0.25 + 0.75 * carry(fr.z);
  var front = 0.0;
  if (heard || who > 0.5) {
    front = shell(rel, fr.xy, fr.z, foot * 1.5, who);
  } else {
    front = shell(rel, fr.xy, fr.z, foot * 1.5, 0.0);
  }
  var zones = 0.0;
  if (d < 0.0 && r < RANGE_KM) {
    zones = 0.5 * carry(r) * exp(d / 220.0);
  }
  return fr.w * (front * up + zones);
}

// the model sea at a view point (km: x across, y ahead), `foot` km a pixel there, `dist` km from the eye
fn chart_at(x: f32, y: f32, foot: f32, dist: f32, px: vec2<f32>) -> F {
  var f = F(0.0, 0.0, 0.0);
  let rel = view_to_world(x, y);
  let me = u.v[3].xy;
  let w = me + rel;
  let s = sea_at(w);
  let haze = 1.0 - exp(-dist / u.v[2].w);
  let keep = inside(w) * (1.0 - haze);
  // the coast: sheet metal cut to the chart's shore, opaque, one sharp edge however far off; toward the
  // chart's edge the sheet is cut back raggedly, so the land ends in a coast of its own, never a ruled line
  let edge = clamp(foot * 0.8, 0.5, 30.0);
  let rim_off = 1.0 - inside(w);
  let shore = s.y - rim_off * (260.0 + 140.0 * fbm(w / 180.0));
  f.op = smoothstep(-edge, edge, shore) * step(0.001, inside(w));
  // the rings
  var air = 0.0;
  for (var i = 0; i < 12; i++) {
    let rg = u.v[12 + i];
    if (rg.w > 0.001) {
      let who = u.v[24 + i / 4][i % 4];
      air = air + rg.w * 1.3 * shell(rel, rg.xy, rg.z, foot * 1.7, who);
    }
  }
  // this whale's own calls going out, and calls heard sweeping on over the sea, each in its whale's mark
  for (var i = 0; i < 4; i++) {
    let fr = u.v[27 + i];
    if (fr.w > 0.02 && fr.z > 1.0) {
      var who = u.v[11].z;
      if (i >= 2) { who = u.v[43][i]; }
      air = air + call_air(rel, fr, foot, who, i >= 2);
    }
  }
  // where rings cross: a spark jumps (its own light), and its crack goes out as a small wave
  for (var i = 0; i < 4; i++) {
    let m = u.v[44 + i];
    if (m.w > 0.01) {
      let d = length(rel - m.xy);
      f.glow = f.glow + m.w * (1.0 - smoothstep(1.0 * foot, 2.6 * foot, d));
      air = air + m.w * 0.5 * exp(-d / (5.0 * foot + 30.0));
    }
  }
  // ships: cut sheet-metal hulls; their engines' heat a faint shimmer in the air round them
  if (u.v[5].z > 0.5) {
    for (var i = 0; i < 12; i++) {
      let sh = u.v[31 + i];
      let q0 = rel - sh.xy;
      let ds = ship_top(vec2<f32>(q0.x * cos(sh.z) - q0.y * sin(sh.z), q0.x * sin(sh.z) + q0.y * cos(sh.z)));
      if (ds < 120.0) {
        air = air + 0.25 * sin(length(q0) * 0.25 - u.v[0].z * 3.0) * exp(-max(ds, 0.0) / 30.0);
      }
      f = solid(f, ds, foot, keep);
    }
  }
  // the other whales, when near enough to see (or shown at the winter's end)
  for (var i = 0; i < 4; i++) {
    let wh = u.v[6 + i];
    if (wh.w > 0.001) {
      let q0 = rel - wh.xy;
      let d = card(q0, wh.z, 170.0, u.v[10][i]);
      // a friend's ringed by a standing wave in their mark
      let st = u.v[56][i];
      if (st > -0.5) {
        air = air + wh.w * shell(q0, vec2<f32>(0.0), 120.0, foot * 1.4, st);
      }
      f = solid(f, d, foot, wh.w);
    }
  }
  // this whale, ringed in its own mark while friends are here
  let mine = u.v[11].z;
  if (mine > -0.5) {
    air = air + 0.6 * shell(vec2<f32>(x, y), vec2<f32>(0.0), 115.0, foot * 1.3, mine);
  }
  let d = card(vec2<f32>(x, y), u.v[3].w, 210.0, u.v[3].z);
  // its own spark gap at its head: each call starts as a spark there
  let wa0 = u.v[3].w;
  let hq = vec2<f32>(x * cos(wa0) - y * sin(wa0), x * sin(wa0) + y * cos(wa0));
  f.glow = f.glow + spark(length(hq - vec2<f32>(0.0, 0.53 * 210.0)) / (foot * u.v[0].w), u.v[58][i32(u.v[59].z + 0.5) % 4]);
  // a call just made: the air round the whale still swelling
  air = air + 0.7 * u.v[11].x * exp(-max(d, 0.0) / 25.0) * step(0.0, d);
  // a finger come down: a wave pressed out from the whale, spreading as it fades
  let pr = u.v[11].y;
  if (pr > 0.01) {
    air = air + 1.2 * pr * shell(vec2<f32>(x, y), vec2<f32>(0.0), 70.0 + 110.0 * (1.0 - pr), foot * 1.8, 0.0);
  }
  // its wake as it swims: churned water behind the flukes, a wavering streak
  let wa = u.v[3].w;
  let wq = vec2<f32>(x * cos(wa) - y * sin(wa), x * sin(wa) + y * cos(wa));
  let back = -wq.y - 0.47 * 210.0;
  if (back > 0.0) {
    let wide = 10.0 + 0.12 * back;
    let churn = sin(back / 18.0 - u.v[0].z * 5.0) * 0.6 + 0.4 * noise(wq / 25.0 + u.v[0].z);
    air = air + 0.8 * u.v[11].w * churn * exp(-abs(wq.x) / wide) * exp(-back / 260.0);
  }
  f = solid(f, d, foot, 1.0);
  f.air = air * keep;
  return f;
}

// over the model sea: the room's air, and a brass ball crossing it as the winter goes; a spark point
// for each winter met, fixed in the sky's directions so they turn as the whale turns
fn sky_at(px: vec2<f32>, horizon: f32) -> F {
  var f = F(0.0, 0.0, 0.0);
  let k = u.v[0].w;
  let size = u.v[0].xy;
  let g = u.v[4].x;
  let mc = vec2<f32>(size.x * (0.12 + 0.76 * g), horizon - (0.045 + 0.05 * sin(PI * g)) * size.y);
  let md = length(px - mc) - 7.0 * k;
  f = solid(f, md, k * 0.6, 1.0);
  let met = u.v[4].y;
  let h = u.v[2].z;
  let span = 1.1;
  for (var i = 0; i < 12; i++) {
    if (f32(i) < met) {
      let az = f32(i) * 2.39996 + 0.4;
      let off = (az - h) - 2.0 * PI * round((az - h) / (2.0 * PI));
      let sx = size.x * 0.5 + off / span * size.x;
      let sy = horizon * (0.3 + 0.5 * fract(f32(i) * 0.618 + 0.13));
      let d = length(px - vec2<f32>(sx, sy)) / k;
      f.glow = f.glow + 0.9 * (1.0 - smoothstep(0.5, 1.4, d));
    }
  }
  return f;
}

// a spark gap's spark (`r` its distance in points, `age` seconds since the call it starts)
fn spark(r: f32, age: f32) -> f32 {
  if (age < 0.0 || age > 0.3) { return 0.0; }
  let flick = 0.75 + 0.25 * sin(age * 260.0);
  return 1.4 * (1.0 - age / 0.3) * flick * (1.0 - smoothstep(1.0, 3.2, r));
}

// a whale cut out at the screen's point `c` (scene pixels), heading `a` against the view, cut to this
// whale's scale (u[59]: pixels a km across and ahead) so it is as big as this one and seen as this one
// is: the shape's distance (km), and the point in its own km
fn figure(px: vec2<f32>, c: vec2<f32>, a: f32, L: f32, beat: f32) -> vec3<f32> {
  let sc = max(u.v[59].xy, vec2<f32>(1e-3));
  let q0 = vec2<f32>((px.x - c.x) / sc.x, (c.y - px.y) / sc.y);
  let q = vec2<f32>(q0.x * cos(a) - q0.y * sin(a), q0.x * sin(a) + q0.y * cos(a));
  return vec3<f32>(whale_top(q, L, beat), q0);
}

// another whale's cut-out laid in the field: opaque, its edge bright with the light it diffracts, that
// edge flaring as it calls, a spark at its head and its crack going out in its mark (`st`), and while a
// person swims it, a standing wave round it in that mark
fn lay_whale(fin: F, px: vec2<f32>, c: vec2<f32>, a: f32, L: f32, alpha: f32, age: f32, st: f32) -> F {
  var f = fin;
  let fg = figure(px, c, a, L, u.v[0].z * 2.0);
  let km = 1.0 / max(u.v[59].x, 1e-3);
  f = solid(f, fg.x, km * 0.9, alpha);
  let out = fg.x / (km * u.v[0].w);
  let pulse = select(0.0, exp(-age / 0.7), age >= 0.0);
  let e = out - 1.3;
  let rim = exp(-e * e) * step(0.0, out);
  f.glow = f.glow + alpha * rim * (0.5 + 0.9 * pulse);
  let hq = vec2<f32>(fg.y * cos(a) - fg.z * sin(a), fg.y * sin(a) + fg.z * cos(a));
  f.glow = f.glow + alpha * spark(length(hq - vec2<f32>(0.0, 0.53 * L)) / (km * u.v[0].w), age);
  if (st > 0.5) {
    f.air = f.air + alpha * 0.8 * shell(fg.yz, vec2<f32>(0.0), 0.58 * L, km * 1.4, st);
  }
  if (age >= 0.0 && age < 2.5) {
    let r = 0.6 * L + age * 260.0;
    f.air = f.air + alpha * 1.1 * exp(-age / 0.9) * shell(fg.yz, vec2<f32>(0.0), r, km * 1.7, max(st, 0.0));
  }
  return f;
}

// the whale that answered, where the spark jumped, at the foot of the column rising there: its cut-out
// as big as this one's, seen from above as this one is
fn finds(px: vec2<f32>, fin: F) -> F {
  var f = fin;
  for (var i = 0; i < 4; i++) {
    let m = u.v[44 + i];
    let s = u.v[48 + i];
    let a = clamp((m.w - 0.3) / 0.4, 0.0, 1.0);
    if (a > 0.001 && s.w > 0.5) {
      let who = i32(s.w - 0.5) % 4;
      f = lay_whale(f, px, s.xy, u.v[57][i], 210.0, a, u.v[58][who], m.z);
    }
  }
  return f;
}

// each friend's whale at the lens's rim, in the seat's own place (the same on every phone), before any
// find shows where it is: slid in as they come, out as they go; it sparks and its edge flares when they
// call, and its crack goes out in their mark, so the rings in that mark are seen to be theirs
fn rim_whales(px: vec2<f32>, fin: F) -> F {
  var f = fin;
  let size = u.v[0].xy;
  let k = u.v[0].w;
  for (var i = 0; i < 4; i++) {
    let b = u.v[52 + i];
    if (b.x + b.y > 0.002) {
      let at = vec2<f32>(array<f32, 4>(0.2, 0.8, 0.34, 0.66)[i], array<f32, 4>(0.85, 0.85, 0.9, 0.9)[i]) * size;
      let c = at + vec2<f32>(0.0, (1.0 - b.x) * 170.0 * k);
      let who = array<f32, 4>(1.0, 3.0, 2.0, 1.0)[i];
      f = lay_whale(f, px, c, 0.0, 120.0, clamp(b.x * 1.5, 0.0, 1.0), u.v[58][i], who);
      // coming or going: its crack
      if (b.y > 0.02) {
        f.air = f.air + b.y * 1.2 * shell(px, c, (1.0 - b.y) * 320.0 * k + 8.0 * k, 1.6 * k, who);
      }
    }
  }
  return f;
}

// over each find: the air the spark heated, rising in a wavering column, as warm air "appears like dense
// black smoke" in Toepler's light
fn plumes(px: vec2<f32>) -> f32 {
  let k = u.v[0].w;
  let t = u.v[0].z;
  var air = 0.0;
  for (var i = 0; i < 4; i++) {
    let m = u.v[44 + i];
    let s = u.v[48 + i];
    if (m.w > 0.01 && s.w > 0.5) {
      let up = s.y - px.y;
      if (up > -4.0 * k) {
        let u0 = max(up, 0.0);
        let w = max(13.0 * s.z, 3.6 * k) * (1.0 + u0 / (260.0 * k));
        let sway = w * (0.5 * sin(u0 / (34.0 * k) - t * 2.6 + f32(i)) + 0.35 * sin(u0 / (13.0 * k) - t * 4.1)) * min(u0 / (90.0 * k), 1.0);
        let a = (px.x - s.x - sway) / w;
        let rise = exp(-u0 / (560.0 * k)) * smoothstep(-4.0 * k, 2.0 * k, up);
        let curl = 1.0 + 0.35 * sin(u0 / (9.0 * k) - t * 6.0 + a * 2.0);
        air = air - m.w * 2.4 * exp(-a * a) * rise * curl;
      }
    }
  }
  return air;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.pos.xy;
  let size = u.v[0].xy;
  let k = u.v[0].w;
  let D = u.v[1].x;
  let H = u.v[1].y;
  let phi = u.v[1].z;
  let focal = u.v[1].w;
  let cy = u.v[2].x;
  let fw = vec3<f32>(0.0, cos(phi), -sin(phi));
  let up = vec3<f32>(0.0, sin(phi), cos(phi));
  let du = (px.x - size.x * 0.5) / focal;
  let dv = (px.y - cy) / focal;
  let dir = fw + vec3<f32>(du, 0.0, 0.0) - dv * up;
  let cam = vec3<f32>(0.0, -D, H);
  let horizon = cy - focal * tan(phi);
  var f = F(0.0, 0.0, 0.0);
  if (dir.z < -1e-4) {
    let t = -H / dir.z;
    let p = cam + t * dir;
    let dist = t * length(dir);
    let graze = max(-dir.z / length(dir), 0.15);
    let foot = t / focal * (0.5 + 0.5 / graze);
    f = chart_at(p.x, p.y, foot, dist, px);
  } else {
    f = sky_at(px, horizon);
  }
  // the room's own air drifting through the beam: faint striae
  let tt = u.v[0].z;
  f.air = f.air + 0.05 * (fbm(vec2<f32>(px.x / (70.0 * k) + tt * 0.05, px.y / (110.0 * k) - tt * 0.11)) - 0.5);
  f.air = f.air + plumes(px);
  f = finds(px, f);
  f = rim_whales(px, f);
  return vec4<f32>(0.0, f.op, f.glow, f.air);
}
