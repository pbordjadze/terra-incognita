// The papers on the table, as Ayam lists them: brown paper, cut paper painted in acrylic, soft pastel,
// ink and crayon; and the patterns of the room painted on them before cutting (zellige, the glasses'
// gold, the chased brass, the pot's metal, the tea, the foam, the mint, the plaster, the evening sky).

struct U { size: vec2<f32>, ppp: f32, drawing: f32 };
@group(0) @binding(0) var<uniform> u: U;

struct VI {
  @location(0) pos: vec2<f32>,
  @location(1) sheet: vec2<f32>,
  @location(2) paint: vec4<f32>,
  @location(3) more: vec4<f32>,
};
struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) sheet: vec2<f32>,
  @location(1) @interpolate(flat) paint: vec4<f32>,
  @location(2) @interpolate(flat) more: vec4<f32>,
  @location(3) screen: vec2<f32>,
};

@vertex fn vs_main(v: VI) -> VO {
  var o: VO;
  let c = v.pos / u.size * 2.0 - 1.0;
  o.pos = vec4<f32>(c.x, -c.y, 0.0, 1.0);
  o.sheet = v.sheet;
  o.paint = v.paint;
  o.more = v.more;
  o.screen = v.pos;
  return o;
}

fn h2(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(q: vec2<f32>) -> f32 {
  let i = floor(q);
  let f = fract(q);
  let s = f * f * (3.0 - 2.0 * f);
  let a = h2(i);
  let b = h2(i + vec2<f32>(1.0, 0.0));
  let c = h2(i + vec2<f32>(0.0, 1.0));
  let d = h2(i + vec2<f32>(1.0, 1.0));
  return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}
fn fbm(q: vec2<f32>) -> f32 {
  return vnoise(q) * 0.55 + vnoise(q * 2.1 + 3.7) * 0.3 + vnoise(q * 4.3 + 9.1) * 0.15;
}
fn stroke(d: f32, w: f32, aa: f32) -> f32 { return 1.0 - smoothstep(w * 0.5, w * 0.5 + aa, d); }
fn fill(d: f32, aa: f32) -> f32 { return 1.0 - smoothstep(-aa * 0.5, aa * 0.5, d); }
fn lighter(c: vec3<f32>, k: f32) -> vec3<f32> { return mix(c, vec3<f32>(1.0, 0.97, 0.88), k); }
fn darker(c: vec3<f32>, k: f32) -> vec3<f32> { return mix(c, vec3<f32>(0.09, 0.05, 0.04), k); }
fn rot(q: vec2<f32>, a: f32) -> vec2<f32> {
  let c = cos(a);
  let s = sin(a);
  return vec2<f32>(c * q.x - s * q.y, s * q.x + c * q.y);
}

// the brown paper: long fibres every way, a mottle, darker and paler flecks
fn kraft(c: vec3<f32>, q: vec2<f32>, seed: f32) -> vec3<f32> {
  let m = fbm(q * 0.012 + seed) - 0.5;
  var o = c * (1.0 + m * 0.16);
  for (var k = 0; k < 3; k = k + 1) {
    let a = f32(k) * 2.1 + seed;
    let r = rot(q, a);
    let f = vnoise(vec2<f32>(r.x * 0.03, r.y * 1.1) + f32(k) * 7.0);
    o = mix(o, o * 0.86, smoothstep(0.78, 0.92, f) * 0.6);
    o = mix(o, lighter(o, 0.25), smoothstep(0.8, 0.95, 1.0 - f) * 0.35);
  }
  let fleck = h2(floor(q * 0.45) + seed);
  o = mix(o, o * 0.55, step(0.996, fleck));
  return o;
}

// acrylic dragged with a flat brush along the sheet's x: streaks of thicker and thinner paint, the
// brown paper under a dry stroke showing at the edges of a pass
fn acrylic(c: vec3<f32>, q: vec2<f32>, seed: f32) -> vec3<f32> {
  let sweep = vnoise(vec2<f32>(q.x * 0.008, q.y * 0.09) + seed);
  let bristle = vnoise(vec2<f32>(q.x * 0.02, q.y * 0.9) + seed * 3.0);
  var o = c * (0.93 + 0.12 * sweep) + (bristle - 0.5) * 0.05;
  let dry = smoothstep(0.82, 0.95, vnoise(vec2<f32>(q.x * 0.015, q.y * 0.35) + seed * 5.0));
  o = mix(o, vec3<f32>(0.6, 0.45, 0.31), dry * 0.35);
  return o;
}

// soft pastel: the paper's tooth takes it on the peaks and leaves the hollows
fn pastel(c: vec3<f32>, q: vec2<f32>, seed: f32) -> f32 {
  let tooth = vnoise(q * 0.9 + seed) * 0.6 + vnoise(q * 2.3 + seed * 2.0) * 0.4;
  return smoothstep(0.25, 0.6, tooth);
}

fn crayon(c: vec3<f32>, q: vec2<f32>, seed: f32) -> vec3<f32> {
  let streak = vnoise(vec2<f32>(q.x * 0.05, q.y * 0.9) + seed);
  let tooth = vnoise(q * 1.3 + seed * 2.0);
  let on = smoothstep(0.55, 0.75, streak * 0.7 + tooth * 0.45);
  return mix(c * 0.8, lighter(c, 0.15), on);
}

// an eight-pointed star of `r` at the origin, signed distance (two squares, one turned an eighth)
fn star8(q: vec2<f32>, r: f32) -> f32 {
  let a = abs(q);
  let sq = max(a.x, a.y) - r;
  let b = abs(rot(q, 0.785398));
  let dm = max(b.x, b.y) - r;
  return min(sq, dm);
}

// zellige: a star in each cell, the cross between in another glaze, ink lines; each tile's glaze its own
fn zellige(c: vec3<f32>, q: vec2<f32>, a: f32, seed: f32, aa: f32) -> vec3<f32> {
  let s = max(a, 6.0);
  let cell = floor(q / s);
  let l = (fract(q / s) - 0.5) * s;
  let d = star8(l, s * 0.3);
  // the glazes: green, white, cobalt, ochre, black, in turn along the rows
  let pick = (cell.x + cell.y * 2.0) - 4.0 * floor((cell.x + cell.y * 2.0) / 4.0);
  var star = vec3<f32>(0.13, 0.42, 0.3);
  if (pick > 0.5) { star = vec3<f32>(0.14, 0.24, 0.52); }
  if (pick > 1.5) { star = vec3<f32>(0.78, 0.55, 0.2); }
  if (pick > 2.5) { star = vec3<f32>(0.12, 0.38, 0.4); }
  let ground = c;
  star = mix(star, ground, 0.22);
  let glaze = 0.92 + 0.16 * h2(cell + seed);
  var o = mix(ground * glaze, star * glaze, fill(d, aa));
  // a small white cross where four cells meet
  let corner = (fract(q / s + 0.5) - 0.5) * s;
  let cr = min(max(abs(corner.x) - s * 0.05, abs(corner.y) - s * 0.16), max(abs(corner.x) - s * 0.16, abs(corner.y) - s * 0.05));
  o = mix(o, vec3<f32>(0.93, 0.9, 0.82), fill(cr, aa));
  // the grout and the ink line round each piece
  o = mix(o, vec3<f32>(0.12, 0.08, 0.06), stroke(abs(d), 0.9 * u.ppp, aa) * 0.8);
  // a glaze's shine, the same on every tile
  o = lighter(o, smoothstep(0.1, 0.0, length(l - vec2<f32>(-s * 0.12, -s * 0.14)) / s) * 0.4);
  return o;
}

// the glass's gold: bands at the rim and the foot, a row of dots and little arches between
fn glassgold(c: vec3<f32>, q: vec2<f32>, a: f32, aa: f32) -> vec4<f32> {
  let gold = vec3<f32>(0.93, 0.72, 0.3);
  let hgt = max(a, 8.0);
  let y = q.y / hgt;
  var k = 0.0;
  k = max(k, stroke(abs(y - 0.06), 0.07, aa / hgt));
  k = max(k, stroke(abs(y - 0.93), 0.05, aa / hgt));
  let dot_s = hgt * 0.12;
  let lx = (fract(q.x / dot_s) - 0.5) * dot_s;
  k = max(k, stroke(length(vec2<f32>(lx, q.y - hgt * 0.2)), dot_s * 0.38, aa));
  // a row of little arches under the dots
  let arch = abs(length(vec2<f32>(lx, q.y - hgt * 0.34)) - dot_s * 0.36);
  k = max(k, stroke(arch, 0.9 * u.ppp, aa) * step(q.y, hgt * 0.34));
  return vec4<f32>(gold, k);
}

fn brass(c: vec3<f32>, q: vec2<f32>, a: f32, seed: f32, aa: f32) -> vec3<f32> {
  // the tray is laid as an ellipse: its sheet is squashed back to a circle by the caller (b)
  let r = length(q);
  let ra = max(a, 10.0);
  var o = c * (0.85 + 0.3 * vnoise(vec2<f32>(r * 0.05, atan2(q.y, q.x) * 3.0) + seed));
  // chased rings
  for (var k = 1; k < 5; k = k + 1) {
    let rr = ra * (0.25 + 0.17 * f32(k));
    o = mix(o, darker(o, 0.55), stroke(abs(r - rr), 0.9 * u.ppp, aa));
  }
  // a running leaf between the outer rings
  let ang = atan2(q.y, q.x);
  let seg = 6.28318 / 28.0;
  let la = (fract(ang / seg) - 0.5) * seg * r;
  let lr = r - ra * 0.84;
  let leaf = length(vec2<f32>(la * 0.8, lr * 1.6)) - ra * 0.05;
  o = mix(o, darker(o, 0.45), stroke(abs(leaf), 0.8 * u.ppp, aa) * step(abs(lr), ra * 0.07));
  // a sheen across it
  o = lighter(o, smoothstep(0.6, 1.0, vnoise(vec2<f32>(q.x * 0.004 + q.y * 0.003, 0.0) + seed)) * 0.25);
  return o;
}

fn metal(c: vec3<f32>, q: vec2<f32>, a: f32, aa: f32) -> vec3<f32> {
  let w = max(a, 10.0);
  let x = q.x / w;
  // bands of light and dark along a turned pot, as a painter lays them in acrylic
  var o = c * (0.72 + 0.5 * smoothstep(0.15, 0.32, x) * (1.0 - smoothstep(0.38, 0.52, x)));
  o = mix(o, lighter(o, 0.7), stroke(abs(x - 0.3), 0.05, aa / w));
  o = mix(o, darker(o, 0.35), smoothstep(0.7, 1.0, x));
  // a chased line of dots round its waist
  let s = w * 0.07;
  let lx = (fract(q.x / s) - 0.5) * s;
  o = mix(o, darker(o, 0.5), stroke(length(vec2<f32>(lx, q.y)), s * 0.35, aa));
  return o;
}

fn tea(c: vec3<f32>, q: vec2<f32>, a: f32, seed: f32) -> vec3<f32> {
  let d = clamp(q.y / max(a, 1.0), 0.0, 1.0);
  var o = mix(lighter(c, 0.35), c * 0.7, d);
  // the light through it, a brushed streak
  o = lighter(o, smoothstep(0.7, 0.95, vnoise(vec2<f32>(q.x * 0.05, q.y * 0.01) + seed)) * 0.18);
  return o;
}

fn foam(c: vec3<f32>, q: vec2<f32>, a: f32, seed: f32, aa: f32) -> vec3<f32> {
  let s = max(a, 2.0);
  var o = c;
  for (var k = 0; k < 2; k = k + 1) {
    let g = q / (s * (1.0 + f32(k) * 0.7)) + f32(k) * 3.3;
    let i = floor(g);
    let ctr = i + 0.25 + 0.5 * vec2<f32>(h2(i + seed), h2(i + seed + 4.0));
    let r = 0.18 + 0.2 * h2(i + 9.0);
    let d = length(g - ctr) - r;
    o = mix(o, darker(c, 0.28), stroke(abs(d), 0.11, aa / s) * step(0.35, h2(i + 2.0)));
  }
  return o;
}

fn leaf(c: vec3<f32>, q: vec2<f32>, a: f32, aa: f32) -> vec3<f32> {
  let len = max(a, 4.0);
  var o = c;
  o = mix(o, lighter(c, 0.35), stroke(abs(q.y), 0.8 * u.ppp, aa));
  let vx = fract(q.x / (len * 0.18)) * len * 0.18;
  let vein = abs(abs(q.y) * 0.9 - vx);
  o = mix(o, lighter(c, 0.2), stroke(vein, 0.6 * u.ppp, aa) * 0.7);
  return o;
}

fn plaster(c: vec3<f32>, q: vec2<f32>, a: f32, seed: f32) -> vec3<f32> {
  let s = max(a, 20.0);
  let sweep = vnoise(rot(q, 0.4) / s + seed) * 0.6 + vnoise(rot(q, -0.7) / (s * 0.5) + seed) * 0.4;
  var o = c * (0.9 + 0.2 * sweep);
  o = mix(o, lighter(o, 0.2), smoothstep(0.75, 0.9, vnoise(q / (s * 0.3) + seed * 2.0)) * 0.3);
  return o;
}

fn dusk(c: vec3<f32>, q: vec2<f32>, a: f32, seed: f32) -> vec3<f32> {
  let y = clamp(q.y / max(a, 10.0), 0.0, 1.0);
  let top = vec3<f32>(0.2, 0.22, 0.42);
  let mid = vec3<f32>(0.62, 0.36, 0.42);
  let low = vec3<f32>(0.95, 0.66, 0.42);
  var o = mix(top, mid, smoothstep(0.0, 0.55, y));
  o = mix(o, low, smoothstep(0.5, 1.0, y));
  // laid in pastel, side of the stick: horizontal strokes
  let s = vnoise(vec2<f32>(q.x * 0.01, q.y * 0.2) + seed);
  return o * (0.94 + 0.12 * s);
}

fn stripes(c: vec3<f32>, q: vec2<f32>, a: f32, aa: f32) -> vec3<f32> {
  let s = max(a, 4.0);
  let k = fract(q.y / s);
  var o = c;
  o = mix(o, vec3<f32>(0.85, 0.72, 0.35), stroke(abs(k - 0.2) * s, s * 0.12, aa));
  o = mix(o, vec3<f32>(0.16, 0.2, 0.42), stroke(abs(k - 0.55) * s, s * 0.22, aa));
  o = mix(o, vec3<f32>(0.95, 0.9, 0.8), stroke(abs(k - 0.8) * s, s * 0.06, aa));
  return o;
}

@fragment fn fs_main(v: VO) -> @location(0) vec4<f32> {
  let c = v.paint.rgb;
  let ink = v.paint.w;
  let a = v.more.x;
  let b = v.more.y;
  let seed = v.more.z;
  var alpha = v.more.w;
  let q = v.sheet;
  let aa = 1.0;
  var o = c;
  if (ink < 0.5) {
    o = acrylic(c, q, seed);
  } else if (ink < 1.5) {
    o = kraft(c, q, seed);
  } else if (ink < 2.5) {
    alpha = alpha * pastel(c, q, seed);
    o = c;
  } else if (ink < 3.5) {
    o = crayon(c, q, seed);
  } else if (ink < 4.5) {
    o = zellige(c, q, a, seed, aa);
  } else if (ink < 5.5) {
    let g = glassgold(c, q, a, aa);
    // the tinted glass itself, then its gold laid opaque
    o = mix(c, g.rgb, g.a);
    alpha = mix(alpha, 1.0, g.a);
  } else if (ink < 6.5) {
    o = brass(c, vec2<f32>(q.x, q.y * b), a, seed, aa);
  } else if (ink < 7.5) {
    o = metal(c, q, a, aa);
  } else if (ink < 8.5) {
    o = tea(c, q, a, seed);
  } else if (ink < 9.5) {
    o = foam(c, q, a, seed, aa);
    alpha = alpha * (0.85 + 0.15 * pastel(c, q, seed));
  } else if (ink < 10.5) {
    o = leaf(c, q, a, aa);
  } else if (ink < 11.5) {
    o = plaster(c, q, a, seed);
  } else if (ink < 12.5) {
    o = dusk(c, q, a, seed);
  } else {
    o = stripes(c, q, a, aa);
  }
  // the room's one lamp, warm, from above the tray
  let lp = (v.screen / u.size - vec2<f32>(0.5, 0.62)) * vec2<f32>(1.0, 1.3);
  let lamp = 1.08 - 0.42 * smoothstep(0.15, 0.9, length(lp));
  o = o * lamp;
  return vec4<f32>(o * alpha, alpha);
}
