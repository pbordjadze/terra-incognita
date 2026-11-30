// The drawing as it should be at this exposure (sheet.rs): Cabrillo Beach at night, from a crouch at the
// top of the swash looking out to sea, in charcoal (x: 0 paper .. 1 black), blue pastel (y) and gold
// pastel (z). Light is where the charcoal is rubbed out: the moon, its road on the water and on the wet
// sand, the foam, the lighthouse's flash at the end of the breakwater.
struct S {
  head: vec4<f32>,      // sheet size (px), sheet px a point, time (s)
  view: vec4<f32>,      // focal (pt), sin pitch, cos pitch, horizon (pt)
  scr: vec4<f32>,       // screen (pt), moon up 0..1, lighthouse flash 0..1
  moon: vec4<f32>,      // moon centre (pt), radius (pt), the sea's stir 0..1
  bores: array<vec4<f32>, 3>,   // offshore foam lines: metres out, strength
  shore: array<vec4<f32>, 48>,  // across the shore: swash edge (m up), foam, wet mark, water sheet
};
@group(0) @binding(0) var<uniform> u: S;

const EYE: f32 = 1.0;
const SLOPE: f32 = 0.07;
const SEA_D: f32 = 6.2;
const SPAN: f32 = 3.2;

fn shore_at(x: f32) -> vec4<f32> {
  let f = clamp((x + SPAN) / (2.0 * SPAN) * 47.0, 0.0, 46.999);
  // Catmull-Rom through the samples, so the swash's edge is a smooth curve on the sand
  let i = i32(f);
  let t = fract(f);
  let a = u.shore[u32(max(i - 1, 0))];
  let b = u.shore[u32(i)];
  let c = u.shore[u32(min(i + 1, 47))];
  let d = u.shore[u32(min(i + 2, 47))];
  return b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)));
}

// the screen height (pt) of the sea's surface `d` metres out
fn sea_y(d: f32) -> f32 {
  let down = EYE + SLOPE * SEA_D;
  let cz = d * u.view.z + down * u.view.y;
  let cy = down * u.view.z - d * u.view.y;
  return u.scr.y * 0.5 + u.view.x * cy / cz;
}

struct Ground { x: f32, d: f32, kind: i32, mpp: f32 };

// what is under a screen point: sky (0), sea (1) or beach (2), where, and metres a point there
fn ground(p: vec2<f32>) -> Ground {
  var g: Ground;
  let sx = (p.x - u.scr.x * 0.5) / u.view.x;
  let sy = (p.y - u.scr.y * 0.5) / u.view.x;
  let dn = sy * u.view.z + u.view.y;
  let fw = u.view.z - sy * u.view.y;
  g.kind = 0;
  if (dn <= 1e-4) { return g; }
  let k = dn - SLOPE * fw;
  var t = 0.0;
  if (k > 1e-4 && EYE / k * fw < SEA_D) {
    t = EYE / k; g.kind = 2;
  } else {
    t = (EYE + SLOPE * SEA_D) / dn; g.kind = 1;
  }
  g.x = t * sx; g.d = t * fw;
  g.mpp = t / u.view.x;
  return g;
}

fn sky(p: vec2<f32>, hz: f32, moon: f32) -> vec3<f32> {
  let v = clamp(p.y / hz, 0.0, 1.0);
  var tone = mix(mix(0.93, 0.84, v), mix(0.86, 0.62, v), moon);
  // rubbed with the chamois, a few broad strokes left in it
  tone += (fbm(p / 70.0) - 0.5) * 0.13 + (strokes(p, 0.55, 46.0, 2.4) - 0.5) * 0.09;
  var gold = 0.0;
  let r = u.moon.z;
  let dm = length(p - u.moon.xy);
  let halo = exp(-max(dm - r, 0.0) / (r * 3.2));
  tone -= moon * 0.36 * halo;
  let disc = smoothstep(r + 0.8, r - 0.8, dm) * moon;
  // the moon rubbed back to the paper, gold pastel laid over it, a little darker at one side
  tone = mix(tone, 0.03 + 0.06 * noise2(p / 3.0), disc);
  gold = disc * (0.52 + 0.18 * noise2(p / 2.5 + 3.0));
  // stars: a few points scratched out, gold; many more on a moonless night
  let cell = floor(p / 34.0);
  let hs = hash2(cell);
  if (hs > mix(0.86, 0.95, moon)) {
    let sp = (cell + vec2<f32>(hash2(cell + 7.1), hash2(cell + 3.3))) * 34.0;
    let st = smoothstep(1.3, 0.3, length(p - sp)) * (1.0 - v * 0.7);
    tone = mix(tone, 0.08, st);
    gold = max(gold, st * 0.75);
  }
  return vec3<f32>(clamp(tone, 0.0, 1.0), 0.0, gold);
}

// Point Fermin's bluff on the right, Catalina low on the horizon, the breakwater out to Angels Gate's
// light on the left: dark shapes laid over the sky and the far sea
fn land(p: vec2<f32>, hz: f32, base: vec3<f32>) -> vec3<f32> {
  var o = base;
  let w = u.scr.x;
  let xn = p.x / w;
  // the bluff
  let ridge = hz - u.scr.y * (0.012 + 0.085 * smoothstep(0.74, 1.05, xn)) + (fbm(vec2<f32>(p.x / 18.0, 1.0)) - 0.5) * 7.0;
  if (xn > 0.7 && p.y > ridge && p.y < hz + 2.0) {
    let edge = smoothstep(2.5, 0.0, p.y - ridge);
    o.x = clamp(0.9 + (strokes(p, 1.4, 14.0, 1.6) - 0.5) * 0.12 - edge * 0.3 * u.scr.z, 0.0, 1.0);
    o.z = 0.0;
  }
  // Catalina, forty kilometres off
  let c = (xn - 0.40) / 0.30;
  if (c > 0.0 && c < 1.0) {
    let hump = 6.5 * pow(sin(3.14159 * c), 0.7) * (0.85 + 0.15 * noise2(vec2<f32>(p.x / 9.0, 2.0)));
    if (p.y > hz - hump && p.y < hz + 0.5) { o.x = max(o.x, 0.74); o.z = 0.0; }
  }
  // the breakwater, a long low line of rock out to the lighthouse
  let bx = 0.34 * w;
  if (p.x < bx) {
    let s = p.x / bx;
    let y = hz + mix(u.scr.y * 0.03, 1.2, pow(s, 0.55));
    let th = mix(9.0, 1.4, pow(s, 0.5)) * (0.8 + 0.4 * noise2(vec2<f32>(p.x / 3.0, 5.0)));
    if (p.y > y - th && p.y < y + 0.8) { o = vec3<f32>(0.95, 0.0, 0.0); }
  }
  // Angels Gate: a small tower, and every fifteen seconds its flash (rubbed out to the paper)
  let lh = vec2<f32>(bx + 1.0, hz - 1.0);
  if (abs(p.x - lh.x) < 1.3 && p.y > lh.y - 8.0 && p.y < lh.y + 1.0) { o = vec3<f32>(0.93, 0.0, 0.0); }
  let fl = u.scr.w;
  if (fl > 0.01) {
    let q = p - (lh - vec2<f32>(0.0, 8.0));
    let rr = length(q);
    let rays = pow(abs(cos(atan2(q.y, q.x) * 2.0)), 18.0) * smoothstep(14.0 * fl, 0.0, rr);
    let glow = smoothstep(4.5 * fl + 0.5, 0.0, rr);
    o.x = mix(o.x, 0.02, clamp(glow + rays, 0.0, 1.0) * fl);
  }
  return o;
}

fn sea(p: vec2<f32>, g: Ground, hz: f32, moon: f32) -> vec3<f32> {
  let depth = clamp((p.y - hz) / (u.scr.y * 0.3), 0.0, 1.0);
  var tone = 0.78 - 0.08 * depth + (strokes(p, 0.0, 24.0, 1.0 + 2.5 * depth) - 0.5) * 0.26
    + (strokes(p, -0.45, 34.0, 2.6) - 0.5) * 0.14 * depth;
  var blue = 0.5;
  var gold = 0.0;
  // the moon's road on the water: dashes rubbed out under it, a little different every few exposures
  let hw = 3.0 + (p.y - hz) * 0.42;
  let band = smoothstep(hw, hw * 0.25, abs(p.x - u.moon.x)) * moon;
  let flick = floor(u.head.w * 2.5);
  let dash = smoothstep(0.58, 0.74, noise2(vec2<f32>(p.x / (5.0 + 6.0 * depth), p.y / 1.4) + vec2<f32>(flick * 3.7, flick * 1.3)));
  tone = mix(tone, 0.06, band * dash);
  gold = band * dash * 0.62;
  blue = blue * (1.0 - band * dash * 0.8);
  // the waves still out at sea: each a white line of broken water with its dark trough behind
  for (var k = 0; k < 3; k = k + 1) {
    let b = u.bores[k];
    if (b.y <= 0.0) { continue; }
    let yb = sea_y(SEA_D + b.x) + (noise2(vec2<f32>(p.x / 20.0, f32(k) * 5.0)) - 0.5) * 3.0;
    let th = max(1.0, 0.3 / g.mpp) * min(b.y, 1.2);
    let dy = p.y - yb;
    let lace = fbm(vec2<f32>(g.x * 0.9 + f32(k) * 9.0, dy / th * 0.9));
    let top = -th * (0.6 + 0.6 * noise2(vec2<f32>(g.x * 1.7, f32(k))));
    let aa = 1.0 / max(th, 1.0);
    let wb = smoothstep(top - 1.0, top + 1.0, dy) * smoothstep(th * 0.4 + 1.0, th * 0.4 - 1.0, dy) * smoothstep(0.08, 0.2, lace);
    tone = mix(tone, 0.05 + 0.15 * lace, wb); blue *= 1.0 - 0.7 * wb; gold *= 1.0 - 0.7 * wb;
    let trough = smoothstep(th * 0.4 - 1.0, th * 0.4 + 1.0, dy) * smoothstep(th * 1.6 + aa, th * 0.9, dy);
    tone = min(tone + 0.14 * trough, 1.0);
  }
  // the last of the broken water before the sand
  let near = clamp((SEA_D + 2.2 - g.d) / 2.2, 0.0, 1.0);
  let froth = fbm(vec2<f32>(g.x * 1.1, g.d * 4.0) + vec2<f32>(0.0, floor(u.head.w * 1.5) * 0.7)) + (strokes(p, 0.04, 18.0, 1.4) - 0.5) * 0.18;
  let fr = smoothstep(near * 0.55 + 0.05, near * 0.55 - 0.05, froth);
  tone = mix(tone, 0.1, 0.85 * fr); blue *= 1.0 - 0.6 * fr;
  return vec3<f32>(clamp(tone, 0.0, 1.0), blue, gold);
}

fn beach(p: vec2<f32>, g: Ground, hz: f32, moon: f32) -> vec3<f32> {
  let up = SEA_D - g.d;
  let s = shore_at(g.x);
  // the swash's front and the wet mark are ragged at a hand's scale: fingers of water, a scalloped mark
  let edge = s.x + (fbm(vec2<f32>(g.x * 3.2, 1.0 + s.x * 0.7)) - 0.5) * 0.22;
  let wet = s.z + (fbm(vec2<f32>(g.x * 2.4, 9.0)) - 0.5) * 0.2;
  // metres on the sand, so the hand's marks lie on the beach in perspective
  let m = vec2<f32>(g.x, up);
  // dry sand: a light grey rubbed in, darker toward the foot of the sheet, a few loose strokes
  var tone = 0.3 + (fbm(m * vec2<f32>(1.3, 2.6)) - 0.5) * 0.16 + (strokes(p, 0.3, 30.0, 2.0) - 0.5) * 0.08;
  tone += smoothstep(0.75, 1.0, p.y / u.scr.y) * 0.1;
  var blue = 0.0;
  var gold = 0.0;
  // footprints in the dry sand: the night's watchers walked along the beach (two walks, one older)
  let foot = SEA_D - ground(vec2<f32>(u.scr.x * 0.5, u.scr.y)).d;
  for (var k = 0; k < 2; k = k + 1) {
    let kf = f32(k);
    let path = foot - 0.14 - 0.3 * kf + 0.07 * sin(g.x * (0.55 + 0.2 * kf) + kf * 2.0);
    // a step every 0.3 m, left and right: a heel and the ball of the foot
    let i = floor(g.x / 0.3 + kf * 0.5);
    let side = select(-1.0, 1.0, fract(i * 0.5) > 0.25);
    let along = (g.x / 0.3 + kf * 0.5 - i - 0.5) * 0.3;
    let across = up - path - side * 0.05;
    // one sole, heel to toe along the walk, wider at the ball, its edge kicked up a little
    let a = clamp(along, -0.05, 0.05);
    let wdt = 0.017 + 0.007 * smoothstep(-0.02, 0.03, along);
    let sole = length(vec2<f32>((along - a) / 0.03, across / wdt));
    let print = smoothstep(1.0, 0.7, sole) * (0.6 + 0.4 * noise2(m * 40.0));
    let rim = smoothstep(1.0, 1.15, sole) * smoothstep(1.5, 1.15, sole);
    tone += print * (0.14 - 0.06 * kf) - rim * 0.05;
  }
  // the wrack line: kelp and eelgrass left at the night's high water, scribbled in charcoal
  let wrack = 5.38 + (noise2(vec2<f32>(g.x * 0.9, 3.0)) - 0.5) * 0.25;
  let lump = noise2(vec2<f32>(g.x * 3.0, 7.0));
  let kelp = smoothstep(0.035 + 0.04 * lump, 0.0, abs(up - wrack)) * smoothstep(0.55, 0.75, lump);
  tone = mix(tone, 0.5 + 0.12 * fbm(m * vec2<f32>(9.0, 30.0)), kelp * 0.8);
  // the moon's road on wet sand and water: a streak under the moon, broken by ripples
  let hw = 5.0 + (p.y - hz) * 0.14;
  let road = smoothstep(hw, hw * 0.2, abs(p.x - u.moon.x)) * moon;
  let rip = smoothstep(0.35, 0.65, fbm(vec2<f32>(p.x / 22.0, m.y * 4.0)));
  // the moon on thin water and glassy sand: glints in the ripples, a little different every few exposures
  let flick = floor(u.head.w * 2.5);
  // short level dashes only, a point or two high, never a blob
  let glint = smoothstep(0.62, 0.76, noise2(vec2<f32>(p.x / 6.0 + flick * 2.3, p.y / 0.9 + flick * 1.7)));
  if (up < wet) {
    // wet sand: darker, smoothed with the chamois, glossy
    tone = 0.62 + (fbm(m * vec2<f32>(0.8, 1.6)) - 0.5) * 0.08;
    let glassy = smoothstep(0.9, 0.0, up - edge);
    let gloss = 0.7 * road * glint * rip * glassy;
    tone = mix(tone, 0.22, gloss);
    gold = gloss * 0.85;
    // the wet mark's line, where the last waves stopped
    tone += 0.14 * smoothstep(0.07, 0.0, abs(up - wet));
  }
  if (up < edge) {
    // the thin sheet of the swash: blue, smoothed, a few long drawn lines of moving water, the moon in it
    let behind = edge - up;
    tone = 0.5 + (fbm(m * vec2<f32>(0.7, 1.2)) - 0.5) * 0.08 + (strokes(p, 0.0, 60.0, 2.2) - 0.5) * 0.1
      + (strokes(p, -0.45, 30.0, 2.4) - 0.5) * 0.14;
    blue = 0.6;
    let gl = road * glint;
    tone = mix(tone, 0.1, gl * 0.8);
    gold = gl * 0.7;
    blue *= 1.0 - gl * 0.6;
    // the foam at its front, rubbed out to the paper: it rides with the edge
    let fw = 0.1 + 0.28 * s.y;
    let lace = fbm(vec2<f32>(g.x * 5.0, behind * 9.0));
    let front = smoothstep(fw, fw * 0.2, behind);
    let fo = smoothstep(front * (0.55 + 0.4 * s.y) + 0.04, front * (0.55 + 0.4 * s.y) - 0.04, lace) * step(0.001, front);
    tone = mix(tone, 0.04 + 0.08 * lace, fo); blue *= 1.0 - 0.85 * fo; gold *= 1.0 - 0.7 * fo;
    // trails of foam left behind it
    let trail = noise2(vec2<f32>(g.x * 2.2, behind * 22.0));
    if (trail > 0.8 && behind < 1.4 * s.w && behind > fw) { tone = min(tone, 0.16); blue *= 0.5; }
  } else if (up < edge + 0.05 && edge > 0.05) {
    // the water's dark lip on the sand just ahead of it
    tone += 0.2;
  }
  return vec3<f32>(clamp(tone, 0.0, 1.0), blue, clamp(gold, 0.0, 1.0));
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let p = i.pos.xy / u.head.z;
  let hz = u.view.w;
  let moon = u.scr.z;
  let g = ground(p);
  var o: vec3<f32>;
  if (g.kind == 0) {
    o = sky(p, hz, moon);
  } else if (g.kind == 1) {
    o = sea(p, g, hz, moon);
    // no ruled line where the sea meets the swash: the swash's sheet runs out over it, ragged
    let out = g.d - SEA_D;
    let rag = 0.3 + 2.4 * fbm(vec2<f32>(g.x * 0.45, 4.0 + floor(u.head.w / 4.0) * 0.37));
    let mixw = smoothstep(rag + 0.5, rag - 0.5, out);
    if (mixw > 0.0) {
      o = mix(o, beach(p, g, hz, moon), mixw);
    }
  } else {
    o = beach(p, g, hz, moon);
  }
  o = land(p, hz, o);
  return vec4<f32>(o, 1.0);
}
