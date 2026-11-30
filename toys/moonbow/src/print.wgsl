// One drawing of the moonbow, as a hand-coloured print of 1902 (print.rs): the photograph first, a grey picture
// of a painted stage (Méliès painted his sets in greys for the film), then the colourists' dyes over it,
// transparent, each colourist one paint, each frame painted anew, so every outline wobbles a little and
// boils from frame to frame.
//
// The stage, seen from the Knife-Edge on the Zambian side, looking west along the First Gorge: the Eastern
// Cataract pours down the right-hand wall, the Zimbabwean rainforest's cliff is the left-hand wall, both
// rims at the eye's level, so both meet the horizon and run to one vanishing point; the gorge between is
// full of spray, which rises above the rims in a plume. The moon is behind the viewer; the bow stands
// round the point opposite it, below the horizon by the moon's height.
//
// Stage units: x 0..1 across the frame, y 0..A down it (A the frame's height over its width).

struct U {
  a: vec4<f32>,      // film px wide, high, drawing, time
  stage: vec4<f32>,  // A, horizon y, vanishing x, the floods' origin (radians)
  bow: vec4<f32>,    // centre x, y, stage units a degree, spray 0..1
  look: vec4<f32>,   // second bow 0..1, first bow's middle, second's (deg), Reduce Motion
  bands: array<vec4<f32>, 12>, // inner, outer (deg), fill, sparkle
};
@group(0) @binding(0) var<uniform> u: U;

@vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

const PI: f32 = 3.14159265;
// the gorge's walls fall this far for each unit of their distance from the middle (its depth over half its width)
const SLOPE: f32 = 0.42;

fn h1(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn h3(q: vec3<f32>) -> f32 { return fract(sin(dot(q, vec3<f32>(127.1, 311.7, 74.7))) * 43758.5453); }
fn noise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(h1(i), h1(i + vec2<f32>(1.0, 0.0)), w.x), mix(h1(i + vec2<f32>(0.0, 1.0)), h1(i + vec2<f32>(1.0, 1.0)), w.x), w.y);
}
fn fbm(p: vec2<f32>) -> f32 {
  var s = 0.0;
  var a = 0.5;
  var q = p;
  for (var i = 0; i < 4; i = i + 1) {
    s = s + a * noise(q);
    q = q * 2.03 + vec2<f32>(17.1, 9.3);
    a = a * 0.5;
  }
  return s;
}
// sRGB to linear light and back (the dyes multiply light, not numbers)
fn lin(c: vec3<f32>) -> vec3<f32> { return pow(max(c, vec3<f32>(0.0)), vec3<f32>(2.2)); }

// Paint by Moonlight's paper, night and pots (tokens.json), as they are on paper
const NIGHT: vec3<f32> = vec3<f32>(0.078, 0.067, 0.090);
const PAPER: vec3<f32> = vec3<f32>(0.957, 0.937, 0.902);
const NIGHTSHADE: vec3<f32> = vec3<f32>(0.482, 0.247, 0.494);
const GOLD: vec3<f32> = vec3<f32>(0.788, 0.635, 0.290);
const MIDNIGHT: vec3<f32> = vec3<f32>(0.184, 0.247, 0.439);
const OXBLOOD: vec3<f32> = vec3<f32>(0.541, 0.180, 0.247);
const MOSS: vec3<f32> = vec3<f32>(0.357, 0.459, 0.263);
const ROSE: vec3<f32> = vec3<f32>(0.753, 0.541, 0.561);
const LAVENDER: vec3<f32> = vec3<f32>(0.608, 0.541, 0.706);

// A dye's transmittance at density d: a full coat turns the paper to the pot's colour (Beer–Lambert, so two
// coats are its square: overlapping strokes darken, as they do on film).
fn dye(pot: vec3<f32>, d: f32) -> vec3<f32> {
  let full = clamp(lin(pot) / lin(PAPER), vec3<f32>(0.002), vec3<f32>(1.0));
  return pow(full, vec3<f32>(max(d, 0.0)));
}

fn pot(i: i32) -> vec3<f32> {
  switch i {
    case 0: { return OXBLOOD; }
    case 1: { return ROSE; }
    case 2: { return GOLD; }
    case 3: { return MOSS; }
    case 4: { return MIDNIGHT; }
    default: { return LAVENDER; }
  }
}

// How thick each pot is laid on the bow, so every band stays light (a thin wash of a dark paint)
fn strength(i: i32) -> f32 {
  switch i {
    case 0: { return 0.7; }
    case 1: { return 0.95; }
    case 2: { return 1.1; }
    case 3: { return 0.75; }
    case 4: { return 0.5; }
    default: { return 0.95; }
  }
}

// ---- the stage ----

fn horizon() -> f32 { return u.stage.y; }
fn vx() -> f32 { return u.stage.z; }
fn t() -> f32 { return u.a.w; }

// The rainforest on the far rim, above the Cataract: nearer (further from the vanishing point) taller, its
// crowns in perspective, about a fifth of the falls' height.
fn treeline(x: f32) -> f32 {
  let dx = max(x - vx(), 0.004);
  let z = 1.0 / dx;
  // crowns: rounded heads, each its own height, in perspective (more of them toward the distance)
  let zc = z * 9.0;
  let cell = floor(zc);
  let f = fract(zc) - 0.5;
  let head = sqrt(max(1.0 - 4.0 * f * f, 0.0));
  let size = 0.35 + 0.65 * h1(vec2<f32>(cell, 5.0));
  let zc2 = z * 9.0 + 0.5;
  let f2 = fract(zc2) - 0.5;
  let head2 = sqrt(max(1.0 - 4.0 * f2 * f2, 0.0)) * (0.3 + 0.6 * h1(vec2<f32>(floor(zc2), 8.0)));
  let crowns = max(head * size, head2) + 0.08 * noise(vec2<f32>(z * 80.0, 1.0));
  let tall = SLOPE * dx * (0.05 + 0.22 * crowns);
  return horizon() - tall;
}

// The spray (0..1): thick in the chasm below the falls, a veil up the falling water and above the rim where
// it rises, billowing upward, its billows rounded with darker gaps between.
fn spray(p: vec2<f32>) -> f32 {
  let tt = t();
  let warp = vec2<f32>(fbm(p * 2.0 + vec2<f32>(0.0, tt * 0.05)), fbm(p * 2.0 + vec2<f32>(5.2, tt * 0.04)));
  let bill0 = fbm(p * vec2<f32>(3.0, 2.2) + warp * 1.6 + vec2<f32>(0.0, tt * 0.12));
  let bill = smoothstep(0.28, 0.72, bill0);
  let flow = u.bow.w;
  let foot = horizon() + SLOPE * (p.x - vx());
  let chasm = smoothstep(foot - 0.3, foot + 0.05, p.y) * (0.45 + 0.75 * bill);
  // the veil: up the falls and over the rim, highest where the falls are nearest
  let up = horizon() - p.y;
  let top = (0.35 + 0.3 * p.x) * flow + 0.03;
  let veil = (0.3 + 0.8 * bill) * (1.0 - smoothstep(top * 0.4, top, up + 0.18 * (bill0 - 0.5)));
  return clamp(max(chasm, veil * 0.85) * (0.3 + 0.7 * flow), 0.0, 1.0);
}

// Regions, as signed distances (positive inside), so a colourist's brush can land a little in or out.
fn sky_sd(p: vec2<f32>) -> f32 { return treeline(p.x) - p.y; }
// The rim: at the eye's level, so on the horizon, but broken by its rocks (nearer, bigger)
fn rim(x: f32) -> f32 {
  let dx = abs(x - vx());
  let z = min(1.0 / max(dx, 0.004), 30.0);
  return horizon() + dx * 0.025 * (fbm(vec2<f32>(z * 18.0, 9.0)) - 0.3);
}
fn trees_sd(p: vec2<f32>) -> f32 { return min(p.y - treeline(p.x), rim(p.x) + 0.004 - p.y); }
// The gorge's foot on each wall, ragged with fallen rock and the spray's reach.
fn foot(p: vec2<f32>, dx: f32) -> f32 {
  return horizon() + SLOPE * dx * (0.92 + 0.16 * fbm(vec2<f32>(12.0 / max(dx, 0.01), 2.0)));
}
fn wall_sd(p: vec2<f32>, right: bool) -> f32 {
  let dx = select(vx() - p.x, p.x - vx(), right);
  return min(min(p.y - rim(p.x), foot(p, dx) - p.y) * 0.5, dx);
}
fn gorge_sd(p: vec2<f32>) -> f32 { return p.y - foot(p, abs(p.x - vx())); }

// The near rim, the Knife-Edge's own rock and path, a dark flat across the foot of the frame.
fn ledge(x: f32) -> f32 {
  let A = u.stage.x;
  return A - 0.24 + 0.05 * x + 0.035 * (fbm(vec2<f32>(x * 7.0, 4.0)) - 0.5);
}
fn ledge_sd(p: vec2<f32>) -> f32 { return p.y - ledge(p.x); }

// The leaves of the Knife-Edge's rainforest at the foot of the frame, cut-out flats that sway in the
// spray's wind: their signed distance and the distance along the nearest leaf's midrib.
fn leaves(p: vec2<f32>) -> vec2<f32> {
  let A = u.stage.x;
  var best = vec2<f32>(-1.0, 0.0);
  // nothing reaches above this, so the sky and the falls skip the loop
  if p.y < A - 0.42 { return best; }
  for (var i = 0; i < 15; i = i + 1) {
    let fi = f32(i);
    // bases along the foot of the frame, leaning out from the middle, the outer ones longest
    let x0 = (fi + 0.5) / 15.0 * 1.2 - 0.1 + (h1(vec2<f32>(fi, 2.0)) - 0.5) * 0.05;
    let out = clamp((x0 - 0.5) * 2.0, -1.0, 1.0);
    let base = vec2<f32>(x0, A + 0.04);
    var ang = -1.5708 + out * 0.9 + (h1(vec2<f32>(fi, 4.0)) - 0.5) * 0.5;
    ang = ang + 0.035 * sin(t() * 1.1 + fi * 1.7) * (1.0 - u.look.w);
    let len = (0.12 + 0.14 * abs(out) + 0.08 * h1(vec2<f32>(fi, 3.0))) * 1.5;
    let wid = 0.035 + 0.025 * h1(vec2<f32>(fi, 7.0));
    let d = vec2<f32>(cos(ang), sin(ang));
    let q = p - base;
    let along = dot(q, d);
    let across = dot(q, vec2<f32>(-d.y, d.x));
    let s = clamp(along / len, 0.0, 1.0);
    // a leaf: broad near its base, a drip tip, its blade curling a little to one side
    let width = wid * sin(PI * pow(s, 0.6)) * (1.0 - 0.3 * s);
    let sd = min(width - abs(across + 0.04 * s * s * out), min(along, len - along) * 0.5);
    if sd > best.x { best = vec2<f32>(sd, abs(across + 0.04 * s * s * out) / max(wid, 1e-3)); }
  }
  return best;
}

// ---- the bow ----

// polar about the bow's centre: radius (degrees), angle (radians)
fn polar(p: vec2<f32>) -> vec2<f32> {
  let d = p - u.bow.xy;
  return vec2<f32>(length(d) / u.bow.z, atan2(d.y, d.x));
}

// the angle along the arc from its top, for the brush's marks: it wraps only straight down, below the rim
fn along_arc(p: vec2<f32>) -> f32 {
  let d = p - u.bow.xy;
  return atan2(d.x, -d.y);
}

// The white the eye sees: each bow a band of light (sharp outside, softer within), the sky inside the first
// brighter, Alexander's band between the two darker. Returns (light added, brightness factor on the spray).
fn bow_light(r: f32) -> vec2<f32> {
  let o1 = u.bands[0].y;
  let i1 = u.bands[5].x;
  let i2 = u.bands[6].x;
  let o2 = u.bands[11].y;
  // brightest at the red edge, fading inward through the band and into the bright sky within
  let across = clamp((r - i1) / max(o1 - i1, 0.1), 0.0, 1.0);
  // light, not a thing: brightest just within its outer (red) edge, which is soft, fading inward across the
  // band into the faint brightening of the sky within (the rays that miss the angle of least deviation)
  let outer = 1.0 - smoothstep(o1 - 1.6, o1 + 0.7, r);
  let ramp = smoothstep(i1 - 0.6, o1 - 1.2, r) * (0.75 + 0.25 * across);
  let glow = 0.05 * smoothstep(i1 * 0.75, i1 - 0.6, r);
  let first = outer * (glow + (1.0 - glow) * ramp);
  let second = smoothstep(i2 - 0.6, i2 + 1.2, r) * (1.0 - smoothstep(o2 - 2.0, o2 + 1.0, r)) * u.look.x;
  let inside = 1.0 + 0.04 * smoothstep(i1 - 6.0, i1, r) * (1.0 - smoothstep(i1, i1 + 0.5, r));
  let between = 1.0 - 0.1 * smoothstep(o1, o1 + 1.0, r) * (1.0 - smoothstep(i2 - 1.0, i2, r)) * u.look.x;
  return vec2<f32>(first + 0.12 * second, inside * between);
}

// ---- the photograph ----

struct Shot { g: f32, drops: f32, spray: f32, lit: f32 };

fn photograph(p: vec2<f32>, b: vec2<f32>) -> Shot {
  let y = p.y;
  let up = horizon() - y;
  // the night sky: a painted backdrop, a little lighter toward the plume and the horizon
  var g = 0.05 + 0.10 * (1.0 - smoothstep(0.0, 0.9, up));
  // stars: pin-pricks in the backdrop
  let cell = floor(p * 90.0);
  let sh = h1(cell);
  if sh < 0.09 && sky_sd(p) > 0.0 && spray(p) < 0.25 {
    let c = (cell + vec2<f32>(h1(cell + 3.1), h1(cell + 7.7))) / 90.0;
    let d = length(p - c) * 90.0;
    g = g + (0.7 + 0.3 * h1(cell + 1.3)) * (1.0 - smoothstep(0.05, 0.16 + 0.08 * sh * 10.0, d));
  }
  // the rim's trees, lit from behind the viewer by the moon
  let tr = trees_sd(p);
  if tr > 0.0 { g = 0.13 + 0.10 * noise(p * 140.0) + 0.06 * noise(p * 30.0); }
  // the walls
  let dl = vx() - p.x;
  let dr = p.x - vx();
  if wall_sd(p, false) > 0.0 {
    let z = 1.0 / max(dl, 0.002);
    let h = (y - horizon()) / max(dl, 0.002);
    let joints = smoothstep(0.75, 0.95, noise(vec2<f32>(z * 9.0, h * 0.7)));
    let strata = noise(vec2<f32>(z * 1.2, h * 6.0));
    let moss = smoothstep(0.55, 0.8, fbm(vec2<f32>(z * 2.0, h * 2.0)));
    g = 0.16 + 0.12 * strata - 0.08 * joints + 0.09 * moss;
  }
  if wall_sd(p, true) > 0.0 {
    let z = 1.0 / max(dr, 0.002);
    let h = (y - horizon()) / max(dr, 0.002);
    let rock = 0.14 + 0.10 * noise(vec2<f32>(z * 3.0, h * 4.0));
    // the Cataract: water in columns, falling, whiter where it is thick; thinner at low water
    let flow = u.bow.w;
    let column = fbm(vec2<f32>(z * 11.0, 0.0)) * 1.3;
    let fall = noise(vec2<f32>(z * 70.0, h * 14.0 - t() * 3.0)) * 0.6 + noise(vec2<f32>(z * 190.0, h * 30.0 - t() * 4.4)) * 0.4;
    let thick = smoothstep(0.85 - flow * 0.75, 1.05 - flow * 0.6, column + 0.35 * fall);
    let water = 0.34 + 0.4 * fall * fall + 0.08 * smoothstep(0.0, 0.3, h);
    g = mix(rock, water, thick);
    // the lip: a dark line where the river leaves the rim
    g = g * (0.6 + 0.4 * smoothstep(0.0, 0.03, h));
  }
  g = mix(g, 0.26, smoothstep(-0.01, 0.03, gorge_sd(p)));
  // the moon is low behind the viewer: the near rim's shadow falls across the gorge, and spray below it is
  // unlit (no light, no bow)
  let shade = 1.0 - smoothstep(0.06, 0.42, y - horizon() + 0.06 * (fbm(p * 3.0) - 0.5));
  g = g * (0.3 + 0.7 * shade);
  // the spray over all of it, moonlit, the bow standing in it
  let s = spray(p);
  let lit = bow_light(b.x);
  let mist = (0.2 + 0.4 * s) * (0.35 + 0.65 * shade);
  let open = smoothstep(-0.05, 0.2, gorge_sd(p)) * 0.5 + 0.5;
  // the drops the bow stands in; over the far rim's trees the plume stands in front of them
  let drops = max(smoothstep(0.08, 0.55, s), 0.6 * smoothstep(-0.01, 0.01, tr)) * shade;
  g = mix(g, mist * mix(1.0, lit.y, drops), smoothstep(0.05, 0.85, s) * 0.85 * open);
  // the eye's faint white; the exposure gathers more light as it goes
  let expo = (u.bands[0].z + u.bands[1].z + u.bands[2].z + u.bands[3].z + u.bands[4].z + u.bands[5].z) / 6.0;
  g = g + (0.55 + 0.2 * expo) * lit.x * drops;
  // the near rim: wet rock and the path, in the moon's light from behind the viewer
  if ledge_sd(p) > 0.0 {
    g = 0.12 + 0.1 * fbm(p * vec2<f32>(30.0, 60.0)) + 0.12 * (1.0 - smoothstep(0.0, 0.02, ledge_sd(p)));
  }
  // the foreground leaves, front-lit and wet, over everything
  let lf = leaves(p);
  if lf.x > 0.0 { g = 0.20 + 0.16 * (1.0 - smoothstep(0.0, 0.12, lf.y)) + 0.08 * noise(p * 60.0); }
  return Shot(g, drops, s, lit.x * drops);
}

// ---- the colourists ----

// One colourist's brush over a region of signed distance `sd`: strokes `brush` wide laid along `along`,
// side by side across `across`; drawing `f`, colourist `k`. Each stroke lands a little long or short and
// wobbles; the load of dye varies stroke to stroke, streaks along it, and pools at its edge. Returns the
// dye's density.
fn brush(sd: f32, along: f32, across: f32, width: f32, k: f32) -> f32 {
  let f = u.a.z;
  let row = floor(across / width);
  let ragged = (h3(vec3<f32>(row, f, k)) - 0.5) * width * 0.9;
  let wob = (noise(vec2<f32>(along * 9.0 + f * 13.1, across * 9.0 + k * 7.3)) - 0.5) * width * 0.7;
  let soft = width * 0.18 + 0.0015;
  let x = fract(across / width) - 0.5;
  let e = sd + ragged * 0.18 + wob * 1.3 - 0.5 * width * x * x;
  let c = smoothstep(-soft, soft, e);
  let load = 0.78 + 0.3 * h3(vec3<f32>(row, f, k + 0.5));
  let streak = 0.82 + 0.36 * noise(vec2<f32>(along * 70.0 + f * 3.0, across / width * 7.0 + k));
  let seam = 0.18 * (1.0 - smoothstep(0.0, 0.16, fract(across / width)));
  let pool = 0.35 * (1.0 - smoothstep(0.0, soft * 4.0, e)) * c;
  return c * (load * streak + seam + pool);
}

// where colourist k's hand sat on this frame's film: its offset (stage units)
fn reg(k: f32) -> vec2<f32> {
  let f = u.a.z;
  return (vec2<f32>(h3(vec3<f32>(f, k, 1.0)), h3(vec3<f32>(f, k, 2.0))) - 0.5) * 0.005;
}

// a gold sparkle: four points, at `c`, `s` stage units
fn sparkle(p: vec2<f32>, c: vec2<f32>, s: f32) -> f32 {
  let q = abs(p - c) / max(s, 1e-4);
  let star = min(q.x * 6.0 + q.y, q.x + q.y * 6.0);
  return (1.0 - smoothstep(0.7, 1.0, star)) + 0.6 * (1.0 - smoothstep(0.0, 0.5, length(q)));
}

// The bow's colourists: one band each, one stroke along the arc as wide as the band, flooded outward from
// the origin as far as the band's fill, the two fronts tipped with gold sparkles.
fn bow_dyes(p: vec2<f32>, drops: f32) -> vec4<f32> {
  var tr = vec3<f32>(1.0);
  var glint = 0.0;
  let f = u.a.z;
  for (var i = 0; i < 12; i = i + 1) {
    let b = u.bands[i];
    if b.z <= 0.001 && b.w <= 0.001 { continue; }
    if i >= 6 && u.look.x < 0.01 { continue; }
    let k = f32(i) + 20.0;
    let q = p + reg(k) * 0.6;
    let pr = polar(q);
    let rs = pr.x * u.bow.z;
    let fill = b.z * b.z * (3.0 - 2.0 * b.z);
    var da = pr.y - u.stage.w;
    da = da - 2.0 * PI * floor((da + PI) / (2.0 * PI));
    let bw = b.y - b.x;
    // one stroke along the arc, the band's width, laid a little in or out on each frame and wavering
    let aa = along_arc(q);
    let wob = (noise(vec2<f32>(aa * 4.0 + f * 11.3, k)) - 0.5) * bw * 0.5 + (h3(vec3<f32>(f, k, 3.0)) - 0.5) * bw * 0.25;
    let soft = bw * 0.2;
    let lo = b.x + wob;
    let hi = b.y + wob + (h3(vec3<f32>(f, k, 4.0)) - 0.5) * bw * 0.2;
    let band = smoothstep(lo - soft, lo + soft, pr.x) * (1.0 - smoothstep(hi - soft, hi + soft, pr.x));
    if band <= 0.0 { continue; }
    // the flood's front, ragged where the brush stopped
    let ragged = (noise(vec2<f32>(pr.x * 2.0, f * 7.0 + k)) - 0.5) * 0.03;
    let reach = smoothstep(-0.008, 0.008, (fill * PI * 1.02 - abs(da)) * rs + ragged);
    let streak = 0.8 + 0.4 * noise(vec2<f32>(aa * rs * 90.0 + f * 2.0, (pr.x - lo) / bw * 5.0 + k));
    let edge = 1.0 + 0.15 * (1.0 - smoothstep(0.0, 0.3, min(pr.x - lo, hi - pr.x) / bw));
    var d = band * reach * streak * edge;
    // the second bow is fainter; where the white bow thins the colourist painted it thinner
    d = d * select(1.0, 0.65, i >= 6) * smoothstep(0.02, 0.45, drops) * strength(i % 6);
    tr = tr * dye(pot(i % 6), d);
    if b.w > 0.001 {
      let mid = (b.x + b.y) * 0.5 * u.bow.z;
      let front = PI * fill * 1.02;
      let s = 0.03 * (0.4 + 0.6 * b.w) * smoothstep(0.1, 0.4, drops);
      for (var side = -1.0; side < 2.0; side = side + 2.0) {
        let a = u.stage.w + side * front;
        let c = u.bow.xy + vec2<f32>(cos(a), sin(a)) * mid;
        glint = max(glint, b.w * sparkle(q, c, s));
      }
    }
  }
  return vec4<f32>(tr, glint);
}

// The scene's colourists: the sky's plum, the walls' midnight, the trees' and leaves' moss, the spray's
// lavender, a dab of gold on each star.
fn scene_dyes(p: vec2<f32>, s: f32, lit: f32) -> vec3<f32> {
  var tr = vec3<f32>(1.0);
  // where the bow's light stands in front, the scene's paint is thinned under it
  let thin = 1.0 - 0.75 * clamp(lit, 0.0, 1.0);
  // the sky, in long strokes side to side
  var q = p + reg(1.0);
  let open_sky = min(sky_sd(q) - 0.006, (0.22 - s) * 0.6);
  let sa = q.x * 0.94 + q.y * 0.34;
  let sc = q.y * 0.94 - q.x * 0.34 + 0.012 * sin(q.x * 11.0);
  tr = tr * dye(NIGHTSHADE, 0.85 * thin * brush(open_sky, sa, sc, 0.06, 1.0));
  // the walls, in strokes down them
  q = p + reg(2.0);
  let rock = max(wall_sd(q, false), wall_sd(q, true) - 0.6 * u.bow.w);
  tr = tr * dye(MIDNIGHT, 0.65 * brush(rock, q.y, q.x, 0.03, 2.0) * (1.0 - 0.7 * smoothstep(0.2, 0.8, s)));
  // the trees and the leaves
  q = p + reg(3.0);
  let green = max(trees_sd(q) + 0.003, leaves(q).x);
  tr = tr * dye(MOSS, 0.9 * thin * brush(green, q.x + q.y, q.x - q.y, 0.012, 3.0));
  // the spray and the falling water, a thin wash
  q = p + reg(4.0);
  let wet = max((s - 0.3) * 0.2, wall_sd(q, true) + 0.01);
  tr = tr * dye(LAVENDER, 0.5 * brush(wet, q.x + 0.3 * q.y, q.y - 0.3 * q.x, 0.03, 4.0));
  // the near rock and the red earth of the path
  q = p + reg(6.0);
  tr = tr * dye(OXBLOOD, 0.6 * brush(min(ledge_sd(q) - 0.004, -leaves(q).x - 0.004), q.x, q.y, 0.025, 6.0));
  return tr;
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let p = fc.xy / u.a.x;
  let b = polar(p);
  let shot = photograph(p, b);
  // the print: silver grain, then the grey taken to the paper's and the night's ends
  let grain = (h1(fc.xy + vec2<f32>(u.a.z * 7.31, u.a.z * 3.17)) - 0.5) * 0.09;
  let g = clamp(shot.g * (1.0 + grain) + grain * 0.25, 0.0, 1.0);
  var col = mix(lin(NIGHT), lin(PAPER), pow(g, 1.45));
  let bow = bow_dyes(p, shot.drops);
  col = col * scene_dyes(p, shot.spray, shot.lit) * bow.xyz;
  // the stars: a dab of gold each, never quite where the star is, laid on as light
  let q = p + reg(5.0) * 1.5;
  let cell = floor(q * 90.0);
  if h1(cell) < 0.06 && sky_sd(q) > 0.01 && shot.spray < 0.25 {
    let c = (cell + vec2<f32>(h1(cell + 3.1), h1(cell + 7.7))) / 90.0;
    let d = length(q - c) * 90.0;
    let bright = h1(cell + 1.3);
    let star = (0.15 + 0.6 * bright * bright * bright) * (1.0 - smoothstep(0.06, 0.26, d));
    col = mix(col, lin(GOLD), star);
  }
  // the sparkles are light: gold laid on, brighter than the paper under it
  col = mix(col, lin(GOLD) * 1.25, clamp(bow.w, 0.0, 1.0));
  return vec4<f32>(pow(col, vec3<f32>(1.0 / 2.2)), 1.0);
}
