// The painted papers on the stand: each piece's ground of gouache (its brush marks, a sheet a little
// unlike the next), then what Luzzati painted over it before it was cut: crayon dragged across, rows of
// dots, arcades, the marble's bands, a section's clay and sand, grass, a sun's rings, a curtain's folds.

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
};

@vertex fn vs_main(v: VI) -> VO {
  var o: VO;
  let c = v.pos / u.size * 2.0 - 1.0;
  o.pos = vec4<f32>(c.x, -c.y, 0.0, 1.0);
  o.sheet = v.sheet;
  o.paint = v.paint;
  o.more = v.more;
  return o;
}

fn h2(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn h22(q: vec2<f32>) -> vec2<f32> {
  return vec2<f32>(h2(q), h2(q + vec2<f32>(19.19, 7.31)));
}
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

// coverage of a mark `w` points wide at distance `d` points, antialiased over `aa`
fn stroke(d: f32, w: f32, aa: f32) -> f32 { return 1.0 - smoothstep(w * 0.5, w * 0.5 + aa, d); }
// inside a region whose signed distance is `d` (negative inside)
fn fill(d: f32, aa: f32) -> f32 { return 1.0 - smoothstep(-aa * 0.5, aa * 0.5, d); }

fn lighter(c: vec3<f32>, k: f32) -> vec3<f32> { return mix(c, vec3<f32>(1.0, 0.97, 0.86), k); }
fn darker(c: vec3<f32>, k: f32) -> vec3<f32> { return mix(c, vec3<f32>(0.05, 0.04, 0.1), k); }

// wax crayon dragged along the sheet's x: it catches on the paper's tooth, so it skips in streaks
fn crayon(c: vec3<f32>, q: vec2<f32>, seed: f32) -> vec3<f32> {
  let streak = vnoise(vec2<f32>(q.x * 0.05, q.y * 0.9) + seed);
  let tooth = vnoise(q * 1.3 + seed * 2.0);
  let on = smoothstep(0.55, 0.75, streak * 0.7 + tooth * 0.45);
  let dark = smoothstep(0.72, 0.9, vnoise(vec2<f32>(q.x * 0.03, q.y * 0.6) + seed * 5.0));
  return darker(lighter(c, on * 0.32), dark * 0.18);
}

fn dots(c: vec3<f32>, q: vec2<f32>, a: f32, aa: f32) -> vec3<f32> {
  let s = max(a, 2.0);
  let row = floor(q.y / s);
  let x = q.x + 0.5 * s * (row - 2.0 * floor(row * 0.5));
  let lq = vec2<f32>(fract(x / s) - 0.5, fract(q.y / s) - 0.5) * s;
  return lighter(c, 0.75 * stroke(length(lq), s * 0.36, aa));
}

// a round-headed opening `hw` half wide from `top` (its spring) down to `foot`, at local x `lx`
fn arch(lx: f32, y: f32, hw: f32, top: f32, foot: f32) -> f32 {
  let side = max(abs(lx) - hw, max(top - y, y - foot));
  let head = length(vec2<f32>(lx, y - top)) - hw;
  return select(side, min(side, head), y < top + 0.001);
}

fn arcade(c: vec3<f32>, q: vec2<f32>, a: f32, b: f32, aa: f32) -> vec3<f32> {
  let hgt = abs(b);
  let s = max(a, 4.0);
  let lx = (fract(q.x / s) - 0.5) * s;
  let hw = s * 0.31;
  let d = arch(lx, q.y, hw, hgt * 0.2 + hw, hgt * 0.88);
  var o = c;
  // the cornices, a band of red-brown marble above and below
  let band = max(stroke(q.y - hgt * 0.04, hgt * 0.1, aa), stroke(hgt - q.y, hgt * 0.1, aa));
  o = mix(o, vec3<f32>(0.62, 0.3, 0.2), band * 0.85);
  if (b < 0.0) {
    // the ground storey's blind arcade: the arches only painted in, a shade on the marble, a diamond in each
    o = mix(o, darker(c, 0.22), fill(d, aa));
    let dq = abs(vec2<f32>(lx, q.y - hgt * 0.5));
    o = mix(o, vec3<f32>(0.2, 0.38, 0.5), fill(dq.x + dq.y - hw * 0.35, aa));
  } else {
    // a loggia: its arches open on the dark gallery behind the columns, a lamp of light at each head
    o = mix(o, vec3<f32>(0.08, 0.1, 0.3), fill(d, aa));
    let lamp = stroke(length(vec2<f32>(lx, q.y - hgt * 0.2 - hw * 0.9)), hw * 0.45, aa);
    o = mix(o, vec3<f32>(0.95, 0.75, 0.3), lamp * fill(d, aa));
  }
  return o;
}

fn belfry(c: vec3<f32>, q: vec2<f32>, a: f32, b: f32, aa: f32) -> vec3<f32> {
  let s = max(a, 4.0);
  let lx = (fract(q.x / s) - 0.5) * s;
  let hw = s * 0.34;
  let d = arch(lx, q.y, hw, b * 0.16 + hw, b * 0.9);
  var o = mix(c, vec3<f32>(0.07, 0.09, 0.28), fill(d, aa));
  // a bell hung in each: a gold bell's shape, a clapper's dot under it
  let by = q.y - (b * 0.16 + hw * 0.7);
  let bw = hw * (0.42 + 0.35 * clamp(by / (hw * 1.1), 0.0, 1.0));
  let bell = max(abs(lx) - bw, max(-by, by - hw * 1.1));
  o = mix(o, vec3<f32>(0.93, 0.68, 0.2), fill(bell, aa));
  o = mix(o, vec3<f32>(0.5, 0.3, 0.1), stroke(length(vec2<f32>(lx, by - hw * 1.2)), hw * 0.22, aa));
  let band = stroke(q.y - b * 0.05, b * 0.1, aa);
  return mix(o, vec3<f32>(0.62, 0.3, 0.2), band * 0.85);
}

fn bands(c: vec3<f32>, q: vec2<f32>, a: f32, aa: f32) -> vec3<f32> {
  let s = max(a, 2.0);
  let k = stroke(abs(fract(q.y / s) - 0.5) * s, s * 0.5, aa);
  return mix(c, vec3<f32>(0.3, 0.36, 0.38), k * 0.75);
}

fn clay(c: vec3<f32>, q: vec2<f32>, aa: f32, seed: f32) -> vec3<f32> {
  let row = floor(q.y / 6.5);
  let yy = (fract(q.y / 6.5) - 0.5) * 6.5;
  let xx = fract((q.x + row * 5.3 + seed * 13.0) / 11.0) * 11.0;
  let len = 6.0 + 2.0 * h2(vec2<f32>(row, floor((q.x + row * 5.3) / 11.0)));
  let along = max(max(-xx, xx - len), 0.0);
  return darker(c, 0.45 * stroke(length(vec2<f32>(along, yy)), 1.1, aa));
}

fn sand(c: vec3<f32>, q: vec2<f32>, aa: f32, seed: f32) -> vec3<f32> {
  let g = q / 4.6;
  let i = floor(g);
  let ctr = (i + 0.2 + 0.6 * h22(i + seed)) * 4.6;
  let r = 0.5 + 0.4 * h2(i + 3.1);
  let on = step(0.35, h2(i + 7.7));
  let k = on * stroke(length(q - ctr), 2.0 * r, aa);
  return select(darker(c, k * 0.4), lighter(c, k * 0.5), h2(i + 1.3) > 0.5);
}

fn grass(c: vec3<f32>, q: vec2<f32>, aa: f32, seed: f32) -> vec3<f32> {
  let s = 3.4;
  let col = floor(q.x / s);
  let lx = (fract(q.x / s) - 0.5) * s;
  let row = floor(q.y / 5.0 + h2(vec2<f32>(col, seed)));
  let ly = fract(q.y / 5.0 + h2(vec2<f32>(col, seed))) * 5.0;
  let blade = stroke(lx + (ly - 2.5) * 0.3, 0.8, aa) * step(ly, 3.4);
  let pick = h2(vec2<f32>(col, row));
  return select(darker(c, blade * 0.35), lighter(c, blade * 0.3), pick > 0.55);
}

fn rings(c: vec3<f32>, q: vec2<f32>, a: f32, aa: f32) -> vec3<f32> {
  let s = max(a, 2.0);
  let r = length(q);
  let k = stroke(abs(fract(r / s) - 0.5) * s, s * 0.32, aa);
  return mix(c, vec3<f32>(0.98, 0.55, 0.12), k * 0.7);
}

fn folds(c: vec3<f32>, q: vec2<f32>, a: f32, b: f32, aa: f32) -> vec3<f32> {
  let s = max(a, 4.0);
  let fold = 0.5 + 0.5 * sin(q.x / s * 6.2831);
  var o = darker(lighter(c, fold * 0.12), (1.0 - fold) * 0.4);
  // the gold fringe at its foot: a braid, then tassels
  let braid = stroke(abs(q.y - (b - 9.0)), 3.0, aa);
  o = mix(o, vec3<f32>(0.9, 0.7, 0.25), braid);
  let tx = (fract(q.x / 6.0) - 0.5) * 6.0;
  let tassel = stroke(tx, 2.2, aa) * step(b - 8.0, q.y);
  return mix(o, vec3<f32>(0.85, 0.62, 0.2), tassel);
}

fn grain(c: vec3<f32>, q: vec2<f32>, aa: f32, seed: f32) -> vec3<f32> {
  let y = q.y + 2.5 * vnoise(vec2<f32>(q.x * 0.03, q.y * 0.2) + seed);
  let line = stroke(abs(fract(y / 3.0) - 0.5) * 3.0, 0.6, aa);
  return darker(c, line * 0.25 * vnoise(vec2<f32>(q.x * 0.05, floor(y / 3.0))));
}

// a monotype: ink rolled on a glass plate, a sheet laid on it and rubbed by hand, then peeled off. The
// roller leaves broad bands of thicker and thinner ink; peeling pulls the ink into veins; where the hand
// pressed lightly the paper shows through in a mottle. Printed once, so it moves with its piece.
fn printed(c: vec3<f32>, q: vec2<f32>, seed: f32) -> vec3<f32> {
  let roll = 0.5 + 0.5 * sin(q.y * 0.045 + 2.0 * vnoise(vec2<f32>(q.x * 0.004, q.y * 0.01) + seed));
  let m1 = vnoise(q * 0.03 + seed * 1.7);
  let m2 = vnoise(q * 0.11 + seed * 3.1);
  let m3 = vnoise(q * 0.45 + seed * 0.7);
  // veins: the ink pulled along where the sheet came away, the lines of a noise's middle
  let vein = 1.0 - smoothstep(0.0, 0.035, abs(vnoise(q * vec2<f32>(0.02, 0.05) + seed * 4.3) - 0.5));
  let press = m1 * 0.55 + m2 * 0.3 + m3 * 0.15 + 0.18 * roll;
  let bare = smoothstep(0.6, 0.78, press);
  let heavy = smoothstep(0.36, 0.2, press);
  var o = mix(c, lighter(c, 0.5), bare * 0.85);
  o = darker(o, heavy * 0.22 + vein * 0.2);
  // the paper's tooth catching ink in specks where it is thin
  let tooth = step(0.8, h2(floor(q * 1.2) + seed)) * bare;
  return darker(o, tooth * 0.18);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let q = i.sheet / u.ppp;
  // derivatives first, outside any branch (Chrome's compiler refuses them in one)
  let aa = max(length(fwidth(q)), 0.05);
  let seed = i.more.z;
  let a = i.more.x;
  let b = i.more.y;
  let kind = i32(i.paint.w + 0.5);
  // the gouache: laid with a brush, a touch uneven, the paper's fibre through it
  var c = i.paint.rgb * (1.0 + (h2(vec2<f32>(seed, 1.7)) - 0.5) * 0.06);
  c = c * (1.0 + (vnoise(q * vec2<f32>(0.05, 0.12) + seed) - 0.5) * 0.12);
  c = c * (1.0 + (vnoise(q * 0.9 + seed * 3.0) - 0.5) * 0.05);
  if (kind == 1) { c = crayon(c, q, seed); }
  else if (kind == 2) { c = dots(c, q, a, aa); }
  else if (kind == 3) { c = arcade(c, q, a, b, aa); }
  else if (kind == 4) { c = bands(c, q, a, aa); }
  else if (kind == 5) { c = clay(c, q, aa, seed); }
  else if (kind == 6) { c = sand(c, q, aa, seed); }
  else if (kind == 7) { c = grass(c, q, aa, seed); }
  else if (kind == 8) { c = rings(c, q, a, aa); }
  else if (kind == 9) { c = folds(c, q, a, b, aa); }
  else if (kind == 10) { c = grain(c, q, aa, seed); }
  else if (kind == 11) { c = belfry(c, q, a, b, aa); }
  else if (kind == 12) { c = printed(c, q, seed); }
  let al = clamp(i.more.w, 0.0, 1.0);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)) * al, al);
}
