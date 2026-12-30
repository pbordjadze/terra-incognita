// The animation table (look.rs): one exposure of the glass plate over the lamp, in grey (the stock is
// black and white). Light is what the lamp sends through: the sea's plate lets a little more through where
// it is shallow, the cut-outs (land, ships, whales) stop it, and the rings and the calls are light let
// through a clear line, bloomed by the soap on the glass. A bulb under the table for each whale a person
// swims, while friends are here, pools its light under the glass.

struct U { v: array<vec4<f32>, 58> };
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

// the soap on the glass: smeared in long strokes, so a glow blooms more along them
fn soap(px: vec2<f32>) -> f32 {
  let k = u.v[0].w;
  let q = vec2<f32>(px.x * 0.7 + px.y * 0.25, px.y * 0.12 - px.x * 0.05) / (40.0 * k);
  return 0.65 + 0.7 * fbm(q);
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

// how far inside the chart a world point is: 1 well inside, falling to 0 at its edge, so the plate fades
// into the dark of the table rather than ending in a cut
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

// a fin whale seen from above as a cut-out: its body, its flippers, its flukes on their hinge (q in km:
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

// a ship as a cut-out hull (x across, y along, km)
fn ship_top(q: vec2<f32>) -> f32 {
  let L = 26.0;
  let s = clamp(q.y / L, -0.5, 0.5);
  let b = max(s + 0.1, 0.0) / 0.6;
  let w = 0.11 * L * (1.0 - b * b * 0.9);
  return max(abs(q.x) - w, abs(q.y) - 0.5 * L);
}

// a pinhole in the sky's card: a star (px from it)
fn star(q: vec2<f32>, k: f32) -> f32 {
  let d = length(q) / k;
  return (1.0 - smoothstep(0.6, 1.3, d)) + 0.25 * exp(-d / 3.0) + 0.12 * exp(-abs(q.y) / (0.6 * k)) * exp(-abs(q.x) / (9.0 * k));
}

// a ring of light let through the plate: a fine line, its soap bloom, and a style for whose it is
fn ring(p: vec2<f32>, c: vec2<f32>, r: f32, foot: f32, who: f32) -> f32 {
  let dv = p - c;
  let d = abs(length(dv) - r);
  let ang = atan2(dv.y, dv.x) * r;
  var gap = 1.0;
  let k = i32(who + 0.5) % 4;
  if (k == 1) { gap = step(0.35, fract(ang / (foot * 26.0))); }
  if (k == 2) { gap = step(0.6, fract(ang / (foot * 12.0))); }
  var line = 1.0 - smoothstep(0.6 * foot, 1.6 * foot, d);
  if (k == 3) { line = max(line, 1.0 - smoothstep(0.5 * foot, 1.3 * foot, abs(d - 4.0 * foot))); }
  let bloom = exp(-d / (9.0 * foot));
  return line * gap + 0.32 * bloom;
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

// a cut-out whale on the chart (q0 km from its middle, `a` its heading against the view's)
fn card(q0: vec2<f32>, a: f32, L: f32, beat: f32) -> f32 {
  let q = vec2<f32>(q0.x * cos(a) - q0.y * sin(a), q0.x * sin(a) + q0.y * cos(a));
  return whale_top(q, L, beat);
}

// the light a call lets through the plate: its front, and behind it the zones where the channel brought
// it back up, fading as the soap lets go (`fr`: its source, how far out, how bright; `who` its mark)
fn call_light(rel: vec2<f32>, fr: vec4<f32>, foot: f32, who: f32, heard: bool) -> f32 {
  let r = length(rel - fr.xy);
  let d = r - fr.z;
  let up = 0.25 + 0.75 * carry(fr.z);
  var front = 0.0;
  if (heard) {
    front = 0.8 * ring(rel, fr.xy, fr.z, foot * 1.4, who);
  } else if (who > 0.5) {
    front = 0.9 * ring(rel, fr.xy, fr.z, foot * 1.2, who);
  } else {
    front = 0.9 * (1.0 - smoothstep(0.0, 2.0 * foot, d)) * exp(min(d, 0.0) / (8.0 + 4.0 * foot)) * step(-fr.z, d);
  }
  var zones = 0.0;
  if (d < 0.0 && r < RANGE_KM) {
    zones = 0.3 * carry(r) * exp(d / 220.0);
  }
  return fr.w * (front * up + zones);
}

// the chart plate at a view point (km: x across, y ahead), `foot` km a pixel there, `dist` km from the eye
fn chart_at(x: f32, y: f32, foot: f32, dist: f32, px: vec2<f32>) -> f32 {
  let rel = view_to_world(x, y);
  let me = u.v[3].xy;
  let w = me + rel;
  let s = sea_at(w);
  // the sea's glass: a relief of the floor shaded from the north-west
  let e = 9.0;
  let dx = sea_at(w + vec2<f32>(e, 0.0)).x - sea_at(w - vec2<f32>(e, 0.0)).x;
  let dy = sea_at(w + vec2<f32>(0.0, e)).x - sea_at(w - vec2<f32>(0.0, e)).x;
  let relief = clamp((dx - dy) * 0.35, -0.12, 0.12);
  // the plate is cut in sheets a kilometre of depth each, laid one over another: the deeper, the more
  // sheets the lamp shines through; a faint leak of light round each sheet's cut edge
  let layer = floor(s.x);
  var v = 0.2 - 0.016 * layer - relief * 0.2;
  let grad = length(vec2<f32>(dx, dy)) / (2.0 * e) + 1e-4;
  let off = abs(fract(s.x + 0.5) - 0.5) / grad;
  v = v + 0.05 * (1.0 - smoothstep(0.4 * foot, 1.8 * foot, off)) * step(0.05, s.x);
  // the soap smeared on the glass, in long strokes
  let st = vec2<f32>(w.x * 0.8 + w.y * 0.4, w.y * 0.25 - w.x * 0.1) / 140.0;
  v = v * (0.82 + 0.3 * fbm(st));
  // the coast: an opaque card, the lamp's light leaking round its edge
  let edge = max(foot * 1.2, 1.0);
  let land = smoothstep(-edge, edge, s.y);
  v = v + 0.16 * exp(-max(-s.y, 0.0) / (10.0 + 3.0 * foot)) * (1.0 - land);
  // the rings
  var glow = 0.0;
  for (var i = 0; i < 12; i++) {
    let rg = u.v[12 + i];
    if (rg.w > 0.001) {
      let who = u.v[24 + i / 4][i % 4];
      glow = glow + rg.w * ring(rel, rg.xy, rg.z, foot, who);
    }
  }
  // this whale's own calls going out, and calls heard sweeping on over the sea, each in its whale's mark
  for (var i = 0; i < 4; i++) {
    let fr = u.v[27 + i];
    if (fr.w > 0.02 && fr.z > 1.0) {
      var who = u.v[11].z;
      if (i >= 2) { who = u.v[43][i]; }
      glow = glow + call_light(rel, fr, foot, who, i >= 2);
    }
  }
  // where rings cross: a pinhole in the card, the lamp's light pooling round it
  for (var i = 0; i < 4; i++) {
    let m = u.v[44 + i];
    if (m.w > 0.01) {
      let d = length(rel - m.xy);
      glow = glow + m.w * (2.2 * (1.0 - smoothstep(1.5 * foot, 3.5 * foot, d)) + 0.9 * exp(-d / (6.0 * foot + 40.0)));
    }
  }
  v = v + glow * soap(px) * 0.85;
  v = mix(v, 0.012, land);
  // ships: cut-out hulls, their drone a faint shimmer round them
  if (u.v[5].z > 0.5) {
    for (var i = 0; i < 12; i++) {
      let sh = u.v[31 + i];
      let q0 = rel - sh.xy;
      let ds = ship_top(vec2<f32>(q0.x * cos(sh.z) - q0.y * sin(sh.z), q0.x * sin(sh.z) + q0.y * cos(sh.z)));
      let hum = 0.5 + 0.5 * sin(length(q0) * 0.25 - u.v[0].z * 3.0);
      v = v + 0.04 * hum * exp(-max(ds, 0.0) / 50.0) * (1.0 - land);
      v = mix(v, 0.04, 1.0 - smoothstep(-foot, foot, ds));
    }
  }
  // the whale that answered, where the light lands: its card stood over the pinhole, lit round its edge
  for (var i = 0; i < 4; i++) {
    let m = u.v[44 + i];
    let a = clamp((m.w - 0.3) / 0.4, 0.0, 1.0);
    if (a > 0.001) {
      let d = card(rel - m.xy, u.v[57][i], 200.0, u.v[0].z * 2.0);
      v = v + a * 0.6 * exp(-max(d, 0.0) / (8.0 + 2.0 * foot)) * soap(px);
      v = mix(v, 0.03, a * (1.0 - smoothstep(-foot, foot, d)));
    }
  }
  // the other whales, when near enough to see (or shown at the winter's end)
  for (var i = 0; i < 4; i++) {
    let wh = u.v[6 + i];
    if (wh.w > 0.001) {
      let q0 = rel - wh.xy;
      let d = card(q0, wh.z, 170.0, u.v[10][i]);
      v = v + wh.w * 0.45 * exp(-max(d, 0.0) / (14.0 + 2.0 * foot)) * soap(px);
      // a friend's lit round by a ring in their mark
      let st = u.v[56][i];
      if (st > -0.5) {
        v = v + wh.w * 0.9 * ring(q0, vec2<f32>(0.0), 120.0, foot, st);
      }
      v = mix(v, 0.03, wh.w * (1.0 - smoothstep(-foot, foot, d)));
    }
  }
  // this whale, lit round in its own mark while friends are here
  let mine = u.v[11].z;
  if (mine > -0.5) {
    v = v + 0.22 * ring(vec2<f32>(x, y), vec2<f32>(0.0), 115.0, foot, mine);
  }
  let d = card(vec2<f32>(x, y), u.v[3].w, 210.0, u.v[3].z);
  v = v + (0.08 + 0.55 * u.v[11].x + 0.4 * u.v[11].y) * exp(-max(d, 0.0) / 22.0) * soap(px);
  // a finger come down: a ring of light pressed out from the whale, spreading as it fades
  let pr = u.v[11].y;
  if (pr > 0.01) {
    v = v + 0.6 * pr * ring(vec2<f32>(x, y), vec2<f32>(0.0), 70.0 + 110.0 * (1.0 - pr), foot * 1.6, 0.0);
  }
  // its wake as it swims: a fading streak of light let through behind the flukes
  let wa = u.v[3].w;
  let wq = vec2<f32>(x * cos(wa) - y * sin(wa), x * sin(wa) + y * cos(wa));
  let back = -wq.y - 0.47 * 210.0;
  if (back > 0.0) {
    let wide = 10.0 + 0.12 * back;
    v = v + 0.32 * u.v[11].w * exp(-abs(wq.x) / wide) * exp(-back / 260.0) * soap(px);
  }
  v = mix(v, 0.025, 1.0 - smoothstep(-foot * 0.8, foot * 0.8, d));
  // the table's dark toward the horizon and past the chart's edge
  let haze = 1.0 - exp(-dist / u.v[2].w);
  v = mix(v, 0.035, haze);
  return mix(0.03, v, inside(w));
}

// the sky: a dark card over the table, the moon crossing it as the winter goes, and a pinhole star for
// each winter met, fixed in the sky's directions so they turn as the whale turns
fn sky_at(px: vec2<f32>, horizon: f32) -> f32 {
  let k = u.v[0].w;
  let size = u.v[0].xy;
  let up = smoothstep(0.0, horizon, px.y);
  var v = mix(0.008, 0.03, up * up);
  v = v * (0.85 + 0.3 * fbm(vec2<f32>(px.x / (120.0 * k), px.y / (30.0 * k))));
  let g = u.v[4].x;
  let mc = vec2<f32>(size.x * (0.12 + 0.76 * g), horizon - (0.045 + 0.05 * sin(PI * g)) * size.y);
  let md = length(px - mc) / k;
  v = v + 0.8 * (1.0 - smoothstep(6.0, 7.2, md)) + 0.16 * exp(-md / 14.0) * soap(px);
  let met = u.v[4].y;
  let h = u.v[2].z;
  let span = 1.1;
  for (var i = 0; i < 12; i++) {
    if (f32(i) < met) {
      let az = f32(i) * 2.39996 + 0.4;
      let off = (az - h) - 2.0 * PI * round((az - h) / (2.0 * PI));
      let sx = size.x * 0.5 + off / span * size.x;
      let sy = horizon * (0.25 + 0.55 * fract(f32(i) * 0.618 + 0.13));
      v = v + 0.55 * star(px - vec2<f32>(sx, sy), 1.3 * k);
    }
  }
  return v;
}

// a bulb under the table for each whale a person swims, while friends are here: a pool of light under
// the glass in the seat's own place, the same on every phone, swelling as it comes on or fails
fn bulbs(px: vec2<f32>) -> f32 {
  let size = u.v[0].xy;
  var light = 0.0;
  for (var i = 0; i < 4; i++) {
    let b = u.v[52 + i];
    if (b.x + b.y > 0.002) {
      let c = vec2<f32>(array<f32, 4>(0.2, 0.8, 0.35, 0.65)[i], array<f32, 4>(0.5, 0.5, 0.36, 0.64)[i]) * size;
      let q = (px - c) / (size.x * vec2<f32>(0.42, 0.6));
      light = light + (0.16 * b.x + 0.2 * b.y) * exp(-dot(q, q) * 2.0);
    }
  }
  return light;
}

// a shaft of light rising from where rings cross, as a lamp's beam stands in the dust of the room
fn shafts(px: vec2<f32>) -> f32 {
  let k = u.v[0].w;
  var light = 0.0;
  for (var i = 0; i < 4; i++) {
    let m = u.v[44 + i];
    let s = u.v[48 + i];
    if (m.w > 0.01 && s.w > 0.5) {
      let up = s.y - px.y;
      let w = max(9.0 * s.z, 1.4 * k);
      let across = abs(px.x - s.x);
      let beam = exp(-across / (w * (1.0 + max(up, 0.0) / (260.0 * k)))) * exp(-max(up, 0.0) / (520.0 * k)) * step(0.0, up);
      // the pinhole's glint, smeared sideways along the soap
      let glint = exp(-abs(px.y - s.y) / (0.9 * k)) * exp(-across / (40.0 * k));
      light = light + m.w * (0.45 * beam + 0.55 * glint);
    }
  }
  return light * soap(px);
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
  var v = 0.0;
  if (dir.z < -1e-4) {
    let t = -H / dir.z;
    let p = cam + t * dir;
    let dist = t * length(dir);
    let graze = max(-dir.z / length(dir), 0.15);
    let foot = t / focal * (0.5 + 0.5 / graze);
    // (a bulb's light comes up through the plate: what is on the glass shows brighter there)
    let b = bulbs(px) * soap(px);
    v = chart_at(p.x, p.y, foot, dist, px) * (1.0 + 2.2 * b) + 0.35 * b;
  } else {
    v = sky_at(px, horizon);
  }
  // the lamp's glow where the table meets the sky's card, one soft band over both
  v = v + 0.025 * exp(-abs(px.y - horizon) / (26.0 * k));
  v = v + (1.0 - exp(-shafts(px))) * (0.95 - v);
  // the lamp: a few bulbs under the table, brighter at the middle
  let r = (px / size - vec2<f32>(0.5, 0.48)) * vec2<f32>(1.0, 0.7);
  v = v * (1.04 - 0.35 * dot(r, r) * 2.0);
  return vec4<f32>(clamp(v, 0.0, 1.0), 0.0, 0.0, 1.0);
}
