// The background, painted once for each light (dusk, night, dawn) the way the studio's background painters
// painted a Silly Symphony's: transparent watercolour washes on paper, each laid over the last. A wash is a
// pigment's colour at full strength and a density across the paper; the paper's light comes through every
// wash laid on it, so a colour is the paper times each wash's transmittance raised to its density
// (Beer-Lambert). Density pools at a wash's wet edge (the dark rim a drying wash leaves), settles in the
// paper's tooth (granulation, in the composite), blotches where the brush was wetter, and skips where a dry
// brush dragged across (the water's streaks). Shapes the painter left white are reserved paper (the moon).

struct U {
  size: vec2<f32>,
  model: f32,
  npads: f32,
  // f, cx, horizon (pixels of this painting), the eye's height (metres)
  cam: vec4<f32>,
  // the strip being painted: its first row in the painting
  strip: vec4<f32>,
  pads: array<vec4<f32>, 48>,
};
@group(0) @binding(0) var<uniform> u: U;

struct VO { @builtin(position) pos: vec4<f32> };
@vertex fn vs_main(@builtin(vertex_index) i: u32) -> VO {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  var o: VO;
  o.pos = vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
  return o;
}

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn noise(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), w.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), w.x), w.y);
}
fn fbm(p: vec2<f32>) -> f32 {
  var s = 0.0; var a = 0.5; var q = p;
  for (var k = 0; k < 4; k = k + 1) { s = s + a * noise(q); q = q * 2.03 + vec2<f32>(17.0, 9.0); a = a * 0.5; }
  return s;
}

const PAPER = vec3<f32>(0.957, 0.937, 0.902);

// one wash: pigment `c` (its colour at full strength on this paper), at density `d`
fn wash(col: vec3<f32>, c: vec3<f32>, d: f32) -> vec3<f32> {
  let t = clamp(c / PAPER, vec3<f32>(0.004), vec3<f32>(1.0));
  return col * pow(t, vec3<f32>(max(d, 0.0)));
}

// a wash's density over the paper: blotched by a wetter brush here and there, dark where it dried at an edge
// (`inside`: how far inside the shape, pixels)
fn density(px: vec2<f32>, base: f32, inside: f32, seed: f32) -> f32 {
  let s = u.size.x / 600.0;
  let blot = fbm(px / (38.0 * s) + vec2<f32>(seed * 13.0, seed * 7.0));
  let edge = exp(-max(inside, 0.0) / (2.2 * s)) * 0.55;
  return base * (0.86 + 0.28 * blot + edge);
}

struct Model {
  sky_top: vec3<f32>, sky_mid: vec3<f32>, glow: vec3<f32>,
  trees: vec3<f32>, water: vec3<f32>,
  leaf: vec3<f32>, vein: vec3<f32>, rim: vec3<f32>, rim_in: vec3<f32>,
  moon: vec3<f32>,
};

fn hexc(v: u32) -> vec3<f32> {
  return vec3<f32>(f32((v >> 16u) & 255u), f32((v >> 8u) & 255u), f32(v & 255u)) / 255.0;
}

// The background's colour models: Paint by Moonlight's pots under each light (its night is the plum and
// midnight of the app's dark paper; the moon its gold).
fn model(m: i32) -> Model {
  var o: Model;
  o.moon = hexc(0xC9A24Au);
  if (m == 0) {        // dusk
    o.sky_top = hexc(0x382E60u); o.sky_mid = hexc(0x7B4F84u); o.glow = hexc(0xDDB0A8u);
    o.trees = hexc(0x2B2735u); o.water = hexc(0x4A3B62u);
    o.leaf = hexc(0x5E7248u); o.vein = hexc(0x3E5034u); o.rim = hexc(0x7E3346u); o.rim_in = hexc(0x8C9A6Au);
  } else if (m == 1) { // night
    o.sky_top = hexc(0x141117u); o.sky_mid = hexc(0x2A2140u); o.glow = hexc(0x55396Bu);
    o.trees = hexc(0x0E0C13u); o.water = hexc(0x1F1B2Bu);
    o.leaf = hexc(0x33402Fu); o.vein = hexc(0x1F2A21u); o.rim = hexc(0x4E2338u); o.rim_in = hexc(0x4B5640u);
  } else {             // dawn
    o.sky_top = hexc(0x494676u); o.sky_mid = hexc(0x9B8AB4u); o.glow = hexc(0xEAC8BCu);
    o.trees = hexc(0x3B3946u); o.water = hexc(0x6E6390u);
    o.leaf = hexc(0x66804Eu); o.vein = hexc(0x46603Au); o.rim = hexc(0x8A3A4Cu); o.rim_in = hexc(0x9AAA78u);
  }
  return o;
}

// the far shore's crowns: how high the forest stands over the horizon at x (pixels), with a few palms
fn crowns(x: f32) -> f32 {
  let s = u.size.x / 600.0;
  let q = x / s;
  var h = 15.0 + 7.0 * fbm(vec2<f32>(q * 0.012, 3.0)) * 2.0;
  // rounded crowns, each a bump
  let c = q / 13.0;
  let k = fract(c) - 0.5;
  let crown = sqrt(max(0.0, 0.25 - k * k)) * (6.0 + 9.0 * hash(vec2<f32>(floor(c), 1.0)));
  h = h + crown;
  return h * s;
}

// a palm standing out of the forest at `bx` (pixels), `tall` its height over the horizon: how much of px it
// covers. A bowed trunk and seven fronds, each an arc drooping from the crown.
fn palm(px: vec2<f32>, hz: f32, bx: f32, tall: f32) -> f32 {
  let s = u.size.x / 600.0;
  let top = vec2<f32>(bx + 3.0 * s, hz - tall);
  if (abs(px.x - top.x) > 22.0 * s || px.y < top.y - 12.0 * s || px.y > hz) { return 0.0; }
  let ty = clamp((hz - px.y) / tall, 0.0, 1.0);
  let tx = bx + 3.0 * s * ty * ty;
  var a = (1.0 - smoothstep(0.5 * s, 1.1 * s, abs(px.x - tx))) * step(top.y, px.y);
  for (var i = 0; i < 7; i = i + 1) {
    let ang = 0.25 + f32(i) * 0.44;
    let dir = vec2<f32>(cos(ang), -sin(ang));
    let len = (13.0 + 3.0 * sin(f32(i) * 2.7)) * s;
    var prev = top;
    for (var k = 1; k <= 5; k = k + 1) {
      let t = f32(k) / 5.0;
      let p = top + dir * len * t + vec2<f32>(0.0, 10.0 * s * t * t);
      let ab = p - prev;
      let h = clamp(dot(px - prev, ab) / max(dot(ab, ab), 1e-4), 0.0, 1.0);
      let d = length(px - prev - ab * h);
      let w = (1.4 - 1.0 * t) * s;
      a = max(a, 1.0 - smoothstep(w - 0.4 * s, w + 0.4 * s, d));
      prev = p;
    }
  }
  return a;
}

// a graded wash is laid in overlapping horizontal strokes, each pushing a bead of wet pigment down to its
// lower edge, where it dries darker: faint bands with wavering edges
fn strokes(px: vec2<f32>) -> f32 {
  let s = u.size.x / 600.0;
  let v = (px.y + 7.0 * s * (noise(vec2<f32>(px.x / (90.0 * s), px.y / (40.0 * s))) - 0.5)) / (26.0 * s);
  let f = fract(v);
  let bead = exp(-(1.0 - f) / 0.07) * 0.22;
  let skip = (noise(vec2<f32>(px.x / (55.0 * s), floor(v) * 3.7)) - 0.5) * 0.16;
  return 1.0 + bead + skip;
}

fn sky(m: Model, px: vec2<f32>, hz: f32) -> vec3<f32> {
  let up = clamp((hz - px.y) / hz, 0.0, 1.0);
  let st = strokes(px);
  var col = PAPER;
  // the first wash, the glow, laid all over and graded off upward
  col = wash(col, m.glow, density(px, 1.0 - 0.6 * up, 99.0, 1.0));
  // then the evening's colour from the top, wet into wet, graded down to nothing at the horizon
  col = wash(col, m.sky_mid, density(px, smoothstep(0.0, 0.55, up) * st, 99.0, 2.0));
  col = wash(col, m.sky_top, density(px, smoothstep(0.25, 1.0, up) * 1.15 * st, 99.0, 3.0));
  return col;
}

fn moon_at(model_i: i32) -> vec3<f32> {
  // x, y (fractions of the painting) and radius (of its width)
  if (model_i == 0) { return vec3<f32>(0.76, 0.115, 0.042); }
  if (model_i == 1) { return vec3<f32>(0.66, 0.205, 0.04); }
  return vec3<f32>(-1.0, -1.0, 0.0);
}

fn heavens(m: Model, mi: i32, px: vec2<f32>, hz: f32, base: vec3<f32>) -> vec3<f32> {
  var col = base;
  let mo = moon_at(mi);
  let s = u.size.x / 600.0;
  if (mo.z > 0.0) {
    let c = mo.xy * u.size;
    let r = mo.z * u.size.x;
    // a young moon: the lit crescent toward the set sun (down and right)
    let lit = length(px - c) < r && length(px - (c + vec2<f32>(-0.42, -0.30) * r)) > r * 0.98;
    // a halo the painter lifted out with a damp brush round it
    let halo = exp(-max(length(px - c) - r, 0.0) / (34.0 * s));
    col = mix(col, col * 1.0 + vec3<f32>(0.05, 0.04, 0.05), halo * 0.5);
    if (lit) {
      col = wash(PAPER, m.moon, density(px, 0.95, (r - length(px - c)), 9.0));
    }
  }
  // stars, the gold of the app's: dots of gouache, few at dusk, more at night, the morning star at dawn
  var nstar = 0.0;
  if (mi == 0) { nstar = 0.035; } else if (mi == 1) { nstar = 0.1; } else { nstar = 0.0; }
  let cell = 26.0 * s;
  let g = floor(px / cell);
  let h = hash(g + vec2<f32>(3.0, 11.0));
  if (h < nstar && px.y < hz * 0.8) {
    let at = (g + vec2<f32>(0.2 + 0.6 * hash(g + 1.7), 0.2 + 0.6 * hash(g + 5.3))) * cell;
    let rr = (0.7 + 1.3 * hash(g + 9.1)) * s;
    if (length(px - at) < rr) { col = mix(col, m.moon, 0.95); }
  }
  if (mi == 2) {
    let at = vec2<f32>(0.24, 0.16) * u.size;
    if (length(px - at) < 2.4 * s) { col = mix(col, m.moon, 0.95); }
  }
  return col;
}

struct Hit { z: f32, kind: i32, pad: i32 };

// What the ray through this pixel meets first: a pad's leaf, the outside or inside of its rim, or water.
fn hit(px: vec2<f32>) -> Hit {
  var best = Hit(1e9, 0, -1);
  let f = u.cam.x; let cx = u.cam.y; let hz = u.cam.z; let eye = u.cam.w;
  let dy = px.y - hz;
  if (dy <= 0.5) { return best; }
  let z0 = f * eye / dy;
  let x0 = (px.x - cx) * z0 / f;
  let rim = 0.07;
  let k = (eye - rim) / eye;
  for (var i = 0; i < i32(u.npads); i = i + 1) {
    let p = u.pads[i];
    let d0 = length(vec2<f32>(x0, z0) - p.xy);
    let dh = length(vec2<f32>(x0 * k, z0 * k) - p.xy);
    let in0 = d0 < p.z;
    let inh = dh < p.z;
    var kind = 0;
    var z = z0;
    if (in0 && inh) { kind = 1; }
    else if (in0 && !inh) { kind = 2; z = z0 * k; }
    else if (!in0 && inh) { kind = 3; }
    if (kind > 0 && z < best.z) { best = Hit(z, kind, i); }
  }
  return best;
}

fn pad_colour(m: Model, px: vec2<f32>, h: Hit, col0: vec3<f32>) -> vec3<f32> {
  let p = u.pads[h.pad];
  let f = u.cam.x; let cx = u.cam.y; let hz = u.cam.z; let eye = u.cam.w;
  let z0 = f * eye / (px.y - hz);
  let x0 = (px.x - cx) * z0 / f;
  let d = vec2<f32>(x0, z0) - p.xy;
  let r = length(d);
  let ppm = f / z0; // pixels a metre here
  var col = PAPER;
  if (h.kind == 2) {
    // the rim's outside: the leaf's underside colour, red-purple, darker toward the water
    let up = clamp((p.z - r) / 0.07 * 1.4, 0.0, 1.0);
    col = wash(col, m.rim, density(px, 1.0 + 0.35 * (1.0 - up), 3.0 + up * 6.0, p.w + 4.0));
    // the rim's top edge catches the sky: the painter left a thin line lighter
    let lip = smoothstep(0.78, 0.95, up);
    col = mix(col, wash(PAPER, m.rim_in, 0.8), lip * 0.6);
    return col;
  }
  if (h.kind == 3) {
    // the inside of the far rim, a band of lighter green
    col = wash(col, m.rim_in, density(px, 1.0, 2.0, p.w + 5.0));
    return col;
  }
  // the leaf: a green wash, darkest at its edge where the rim turns up
  let inside = (p.z - r) * ppm;
  col = wash(col, m.leaf, density(px, 1.0, inside, p.w));
  // the ribs: radial veins and the cross-veins between them, a quilt of little domes
  let ang = atan2(d.y, d.x) + p.w * 6.0;
  let n = 26.0;
  let a = fract(ang / 6.2831 * n);
  let across = abs(a - 0.5) * 6.2831 / n * r * ppm; // pixels from the cell's middle line
  let rad = r / p.z;
  let ring = fract(sqrt(rad) * 6.0 + 0.3 * sin(floor(ang / 6.2831 * n) * 1.7));
  let ringpx = abs(ring - 0.5) * p.z * ppm / 6.0 * 2.0 * sqrt(rad);
  let half_cell = 3.14159 / n * r * ppm;
  let vein_r = 1.0 - smoothstep(0.4, 1.4, half_cell - across);
  let vein_c = 1.0 - smoothstep(0.5, 1.5, ringpx);
  let vein = max(vein_r * step(0.08, rad), vein_c * 0.7) * smoothstep(0.02, 0.15, rad);
  // the domes: lighter in a cell's middle (the painter lifted a little colour)
  let dome = (1.0 - across / max(half_cell, 0.001)) * 0.12;
  col = col * (1.0 + dome);
  col = wash(col, m.vein, vein * 0.55 * smoothstep(0.6, 2.5, half_cell));
  // the leaf's top edge: a dark line where it meets the rim
  let lip = exp(-max(inside, 0.0) / 1.2) * 0.6;
  col = wash(col, m.rim, lip);
  return col;
}

fn water(m: Model, mi: i32, px: vec2<f32>, hz: f32) -> vec3<f32> {
  let s = u.size.x / 600.0;
  // the sky's reflection, a darker wash
  let mirror = vec2<f32>(px.x, 2.0 * hz - px.y);
  var col = sky(m, mirror, hz);
  col = wash(col, m.water, density(px, 0.75 + 0.35 * clamp((px.y - hz) / (u.size.y - hz), 0.0, 1.0), 99.0, 6.0));
  // the far shore's reflection under it, soft-edged (painted into the wet wash)
  let below = px.y - hz;
  let soft = (fbm(vec2<f32>(px.x / (9.0 * s), px.y / (2.0 * s))) - 0.5) * 5.0 * s;
  if (below < crowns(px.x) * 0.92 + soft) {
    col = wash(col, m.trees, 0.85);
  }
  // dry-brush streaks: the brush dragged across, skipping the paper's tops (light from the sky on ripples)
  let streak = fbm(vec2<f32>(px.x / (70.0 * s), px.y / (2.2 * s)));
  let skip = smoothstep(0.62, 0.72, streak) * smoothstep(0.0, 40.0 * s, below);
  col = mix(col, col * 1.5 + vec3<f32>(0.07, 0.055, 0.08), skip * 0.6);
  // the moon's road: broken gold dashes under it on the water
  let mo = moon_at(mi);
  if (mo.z > 0.0) {
    let mx = mo.x * u.size.x;
    let spread = (6.0 + below * 0.05) * s;
    let dash = fbm(vec2<f32>(px.x / (6.0 * s), px.y / (1.4 * s)));
    let q = (px.x - mx) / spread;
    let near = exp(-q * q);
    if (dash > 0.68 - 0.05 * near && near > 0.3 && below < u.size.y * 0.25) {
      col = mix(col, m.moon, 0.85 * near);
    }
  }
  return col;
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  // four samples a pixel (painted once, so it can afford them): the washes' edges are smooth, not stepped
  var col = vec3<f32>(0.0);
  for (var k = 0; k < 4; k = k + 1) {
    let o = vec2<f32>(f32(k & 1) - 0.5, f32(k >> 1u) - 0.5) * 0.5 + vec2<f32>(f32(k >> 1u) - 0.5, 0.5 - f32(k & 1)) * 0.125;
    col = col + shade(fc.xy + vec2<f32>(0.0, u.strip.x) + o);
  }
  return vec4<f32>(col * 0.25, 1.0);
}

fn shade(px: vec2<f32>) -> vec3<f32> {
  let mi = i32(u.model + 0.5);
  let m = model(mi);
  let hz = u.cam.z;
  var col: vec3<f32>;
  if (px.y < hz) {
    col = heavens(m, mi, px, hz, sky(m, px, hz));
    // the far forest, one dark wash with a ragged crown, and three palms over it
    let s = u.size.x / 600.0;
    let top = hz - crowns(px.x);
    var t = select(0.0, 1.0, px.y > top);
    t = max(t, palm(px, hz, u.size.x * 0.18, 42.0 * s));
    t = max(t, palm(px, hz, u.size.x * 0.23, 33.0 * s));
    t = max(t, palm(px, hz, u.size.x * 0.86, 38.0 * s));
    col = wash(col, m.trees, t * density(px, 1.0, px.y - top, 5.0));
  } else {
    let h = hit(px);
    if (h.kind > 0) {
      col = pad_colour(m, px, h, vec3<f32>(0.0));
    } else {
      col = water(m, mi, px, hz);
      // a dark accent where the water meets a pad's foot
      let f = u.cam.x; let cx = u.cam.y; let eye = u.cam.w;
      let z0 = f * eye / (px.y - hz);
      let x0 = (px.x - cx) * z0 / f;
      for (var i = 0; i < i32(u.npads); i = i + 1) {
        let p = u.pads[i];
        let d = length(vec2<f32>(x0, z0) - p.xy) - p.z;
        if (d > 0.0 && d < 0.05) {
          col = wash(col, m.trees, 0.5 * (1.0 - d / 0.05));
        }
      }
    }
  }
  return col;
}
