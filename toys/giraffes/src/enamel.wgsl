// The board: square-cut hardboard painted in gloss bicycle enamel, one unmixed tin at a time, as Tingatinga
// painted from 1968 in Dar es Salaam. The layers go on in the painter's order (the ground colour flat, the
// trees, the bulls' bodies, their patches, the black outlines, the dots last), each a flat colour from the
// tins (`TIN_*`), each a little thicker than the one under it. Enamel levels itself, so a layer's edge is a
// rounded lip (`LIP` px wide) and the board's gloss catches the window on every lip that faces it; the flat
// fields carry the faint orange peel of a brushed enamel.
//
// u.s[0]: screen px (w, h), px a point, time
// u.s[1]: count-in dots left, stage (0 ready, 1 count-in, 2 play, 3 point, 4 won), the round's or match's
//         winner (-1 none), seconds the winner has stood
// u.s[2]: motion (0/1), heavy skulls (0/1), braced legs (0/1), -
// u.s[4 + 8i ..]: bull i (see lib.rs `pack`)
// u.s[20..26]: score dots (x px, y px, won, r px); u.s[26..32]: dust (x px, y px, age, size)

const TIN_SKY = vec3<f32>(0.06, 0.36, 0.66);
const TIN_SKY_LOW = vec3<f32>(0.10, 0.55, 0.70);
const TIN_GRASS = vec3<f32>(0.36, 0.60, 0.16);
const TIN_LEAF = vec3<f32>(0.08, 0.34, 0.16);
const TIN_LIME = vec3<f32>(0.62, 0.80, 0.20);
const TIN_YELLOW = vec3<f32>(0.97, 0.76, 0.12);
const TIN_CREAM = vec3<f32>(0.98, 0.92, 0.70);
const TIN_RED = vec3<f32>(0.78, 0.16, 0.08);
const TIN_BROWN = vec3<f32>(0.55, 0.22, 0.08);
const TIN_DARK = vec3<f32>(0.36, 0.14, 0.06);
const TIN_BLACK = vec3<f32>(0.05, 0.04, 0.04);
const TIN_WHITE = vec3<f32>(0.97, 0.96, 0.92);
const TIN_ORANGE = vec3<f32>(0.95, 0.45, 0.08);
const LIP = 3.2;
const NECK = 0.95;

fn sq(x: f32) -> f32 { return x * x; }
fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn hash22(p: vec2<f32>) -> vec2<f32> {
  return vec2<f32>(hash2(p), hash2(p + vec2<f32>(17.3, 41.9)));
}
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}

fn seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> vec2<f32> {
  let pa = p - a; let ba = b - a;
  let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
  return vec2<f32>(length(pa - ba * h), h);
}
// a capsule from a (radius ra) to b (radius rb)
fn cone(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, ra: f32, rb: f32) -> f32 {
  let s = seg(p, a, b);
  return s.x - mix(ra, rb, s.y);
}
fn rot(a: f32) -> vec2<f32> { return vec2<f32>(sin(a), cos(a)); }

// The paint so far: its colour, and the enamel's height (in layers), smooth at the lips.
struct Paint { c: vec3<f32>, h: f32 };

// A layer of enamel over the paint: a shape's distance (px, < 0 inside), its tin and its thickness.
fn lay(p: Paint, d: f32, tin: vec3<f32>, thick: f32) -> Paint {
  var o = p;
  let a = clamp(0.5 - d, 0.0, 1.0);
  o.c = mix(p.c, tin, a);
  o.h = p.h + thick * smoothstep(LIP, -LIP, d);
  return o;
}

struct Bull {
  o: vec2<f32>, ax: vec2<f32>, ay: vec2<f32>, ppp: f32, unit: f32,
  withers: vec2<f32>, th: f32, hurt: f32, stride: f32, walking: f32, facing: f32, spread: f32,
  ground: f32, deep: f32, across: f32, dark: f32, heavy: f32,
};

fn bull(i: i32) -> Bull {
  let k = 4 + i * 8;
  var b: Bull;
  b.o = u.s[k].xy; b.ax = u.s[k].zw; b.ay = u.s[k + 1].xy; b.ppp = u.s[k + 1].z; b.unit = u.s[k + 1].w;
  b.withers = u.s[k + 2].xy; b.th = u.s[k + 2].z; b.hurt = u.s[k + 2].w;
  b.stride = u.s[k + 3].x; b.walking = u.s[k + 3].y; b.facing = u.s[k + 3].z; b.spread = u.s[k + 3].w;
  b.ground = u.s[k + 4].x; b.deep = u.s[k + 4].y; b.across = u.s[k + 4].z; b.dark = u.s[k + 4].w;
  b.heavy = u.s[2].y;
  return b;
}

// A screen px in a seat's own frame (points: x across from its player's left, y in from their edge).
fn local(b: Bull, px: vec2<f32>) -> vec2<f32> {
  let d = px - b.o;
  return vec2<f32>(dot(d, b.ax), dot(d, b.ay)) / (b.ppp * b.ppp);
}

// The patches' cells: the distance (in cells) from p to the nearest cell's edge, and that cell's id.
fn cells(p: vec2<f32>) -> vec2<f32> {
  let i = floor(p); let f = fract(p);
  var best = 8.0; var second = 8.0; var id = 0.0;
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let g = vec2<f32>(f32(x), f32(y));
      let o = 0.15 + 0.7 * hash22(i + g);
      let d = length(g + o - f);
      if (d < best) { second = best; best = d; id = hash2(i + g); } else if (d < second) { second = d; }
    }
  }
  return vec2<f32>(second - best, id);
}

// The background in the half the pixel is in: the sky of the middle, the grass of the player's edge, an
// acacia, the painted dots.
fn ground(p0: Paint, b: Bull, q: vec2<f32>, px: f32) -> Paint {
  var p = p0;
  // the sky: two tins, the lower lighter one laid over toward the horizon
  let horizon = b.ground + 0.11 * b.deep + 0.018 * b.deep * sin(q.x / b.across * 9.0 + b.dark * 3.0);
  p = lay(p, (q.y - b.deep * 0.55) * px, TIN_SKY_LOW, 1.0);
  // a row of white dots along where the two sky tins meet
  let rowk = floor(q.x / (0.03 * b.deep));
  let rowc = vec2<f32>((rowk + 0.5) * 0.03 * b.deep, b.deep * 0.55);
  p = lay(p, (length(q - rowc) - 0.006 * b.deep) * px, TIN_WHITE, 0.5);
  p = lay(p, (q.y - horizon) * px, TIN_GRASS, 1.0);
  // the lime band at the hooves
  let band = b.ground + 0.012 * b.deep * sin(q.x * 0.09 + 1.0);
  p = lay(p, (q.y - band) * px, TIN_LIME, 0.6);
  // the grass's dots, in rows, as the brush's end puts them
  let gp = vec2<f32>(q.x, q.y) / (0.028 * b.deep);
  let gi = floor(gp);
  let gc = (gi + 0.5 + (hash22(gi) - 0.5) * 0.5) * 0.028 * b.deep;
  let gd = (length(q - gc) - 0.0055 * b.deep) * px;
  let in_grass = step(q.y, horizon - 0.012 * b.deep) * step(band + 0.01 * b.deep, q.y);
  if (in_grass > 0.5 && hash2(gi + 3.1) > 0.35) {
    p = lay(p, gd, TIN_YELLOW, 0.5);
  }
  // an acacia, flat-topped, on the side of the board the bull's neck leaves open
  let tx = b.across * 0.8;
  let trunk = cone(q, vec2<f32>(tx, horizon - 0.02 * b.deep), vec2<f32>(tx - 0.02 * b.deep, horizon + 0.3 * b.deep), 0.012 * b.deep, 0.006 * b.deep);
  let bough = cone(q, vec2<f32>(tx - 0.01 * b.deep, horizon + 0.17 * b.deep), vec2<f32>(tx + 0.07 * b.deep, horizon + 0.29 * b.deep), 0.006 * b.deep, 0.004 * b.deep);
  p = lay(p, min(trunk, bough) * px, TIN_BLACK, 1.0);
  let cr = (q - vec2<f32>(tx - 0.01 * b.deep, horizon + 0.31 * b.deep)) / vec2<f32>(0.14 * b.deep, 0.04 * b.deep);
  let crown = (length(cr) - 1.0) * 0.04 * b.deep * px;
  p = lay(p, crown - 1.8, TIN_BLACK, 0.4);
  p = lay(p, crown, TIN_LEAF, 1.0);
  if (crown < -2.0) {
    let lp = q / (0.022 * b.deep);
    let li = floor(lp);
    let lc = (li + 0.5) * 0.022 * b.deep;
    p = lay(p, (length(q - lc) - 0.004 * b.deep) * px, TIN_LIME, 0.5);
  }
  return p;
}

// One bull, in the painter's order. `q` is its seat's frame (points); `px` px a point.
fn giraffe(p0: Paint, b: Bull, q0: vec2<f32>, px: f32) -> Paint {
  var p = p0;
  let unit = b.unit;
  // its own drawing's frame: the withers at 0, a unit its drawing's size, x toward the other bull
  var q = (q0 - b.withers) / unit;
  q.x = q.x * b.facing;
  if (q.x < -0.6 || q.x > 1.2 || q.y < -0.4 || q.y > 1.2) { return p; }
  let ppu = unit * px; // px a unit
  let gy = (b.ground - b.withers.y) / unit; // the ground's height
  let s = b.stride;
  let w = b.walking;
  let spread = b.spread;
  // the legs: front pair spread to brace (or walking), hind pair
  let swing1 = sin(s) * 0.05 * w;
  let swing2 = sin(s + 3.14) * 0.05 * w;
  let fl1 = cone(q, vec2<f32>(0.0, -0.07), vec2<f32>(0.035 + spread + swing1, gy), 0.024, 0.012);
  let fl2 = cone(q, vec2<f32>(-0.035, -0.07), vec2<f32>(-0.04 - spread * 0.4 + swing2, gy), 0.022, 0.011);
  let hl1 = cone(q, vec2<f32>(-0.23, -0.09), vec2<f32>(-0.22 + swing2, gy), 0.026, 0.012);
  let hl2 = cone(q, vec2<f32>(-0.27, -0.09), vec2<f32>(-0.29 - spread * 0.3 + swing1, gy), 0.024, 0.011);
  let legs = min(min(fl1, fl2), min(hl1, hl2));
  // the body, sloping from the high withers to the rump
  let body = cone(q, vec2<f32>(-0.01, -0.035), vec2<f32>(-0.25, -0.075), 0.075, 0.052);
  // the neck about the withers
  let n = rot(b.th);
  let tip = n * NECK;
  let neck = cone(q, vec2<f32>(0.02, -0.02), tip, 0.05, 0.024);
  // the head, pointing on from the neck's top: a round skull, a long muzzle, the jaw under it
  let hd = rot(b.th + 1.85);
  let up = rot(b.th + 0.28);
  let skull = tip + hd * 0.015 + up * 0.006;
  let head = min(cone(q, skull, tip + hd * 0.165 - up * 0.004, 0.04, 0.021),
                 cone(q, tip + hd * 0.03 - up * 0.02, tip + hd * 0.14 - up * 0.014, 0.02, 0.014));
  // the ossicones: stalks of the head's own colour ending in heavy black knobs on a bull (thin with black
  // tufts on a light skull), and the ear behind them
  let back = rot(b.th - 0.35);
  let ol = mix(0.042, 0.055, b.heavy);
  let o1a = skull + up * 0.03 + hd * 0.012;
  let o2a = skull + up * 0.03 - hd * 0.016;
  let stalks = min(cone(q, o1a, o1a + back * ol, 0.011, 0.009), cone(q, o2a, o2a + back * ol * 0.9, 0.011, 0.009));
  let kr = mix(0.008, 0.017, b.heavy);
  let ossi = min(length(q - (o1a + back * ol)) - kr, length(q - (o2a + back * ol * 0.9)) - kr);
  let ear = cone(q, skull + up * 0.018 - hd * 0.03, skull + up * 0.01 - hd * 0.085, 0.009, 0.016);
  let tail = cone(q, vec2<f32>(-0.29, -0.06), vec2<f32>(-0.31 + sin(s * 0.7) * 0.01, -0.22), 0.006, 0.004);
  let tuft = cone(q, vec2<f32>(-0.31, -0.2), vec2<f32>(-0.312, -0.25), 0.006, 0.014);
  let hooves = min(min(seg(q, vec2<f32>(0.035 + spread + swing1, gy), vec2<f32>(0.035 + spread + swing1, gy)).x,
                       seg(q, vec2<f32>(-0.04 - spread * 0.4 + swing2, gy), vec2<f32>(-0.04 - spread * 0.4 + swing2, gy)).x),
                   min(seg(q, vec2<f32>(-0.22 + swing2, gy), vec2<f32>(-0.22 + swing2, gy)).x,
                       seg(q, vec2<f32>(-0.29 - spread * 0.3 + swing1, gy), vec2<f32>(-0.29 - spread * 0.3 + swing1, gy)).x)) - 0.014;
  let fig = min(min(min(legs, body), min(neck, head)), min(min(ear, tail), min(tuft, stalks)));
  let whole = min(min(fig, ossi), hooves);
  // the black outline first (Tingatinga's figures sit on a black line laid wider than the fill)
  let line = 2.2 + 0.0035 * ppu;
  p = lay(p, whole * ppu - line, TIN_BLACK, 1.0);
  // the fill
  let fill = mix(TIN_YELLOW, TIN_ORANGE, 0.18 * b.dark);
  p = lay(p, fig * ppu, fill, 1.0);
  // the patches, cells of brown with the fill between, on the neck in the neck's frame
  if (fig * ppu < -1.0) {
    let on_neck = step(neck, body) * step(neck, legs);
    let nf = vec2<f32>(dot(q, vec2<f32>(n.y, -n.x)), dot(q, n));
    let cp = mix(q, nf, on_neck) * vec2<f32>(19.0, 17.0) + vec2<f32>(b.dark * 7.3, 0.0);
    let c = cells(cp);
    let low = smoothstep(gy + 0.07, gy + 0.16, q.y); // the socks, unpatched
    let gap = 0.16;
    let pd = (gap - c.x) / 17.0 * ppu;
    let tin = mix(TIN_BROWN, TIN_DARK, b.dark * 0.6 + c.y * 0.25);
    if (low > 0.5 && head > 0.0) {
      p = lay(p, max(pd, fig * ppu + 2.5) , tin, 0.8);
    }
    // the mane: a dark comb down the back of the neck
    let mane = abs(dot(q - vec2<f32>(0.02, -0.02), vec2<f32>(n.y, -n.x)) + mix(0.048, 0.026, clamp(dot(q, n) / NECK, 0.0, 1.0)));
    let comb = max(mane - 0.008, -neck - 0.025) ;
    if (dot(q, n) > 0.05 && dot(q, n) < NECK - 0.08) {
      p = lay(p, comb * ppu, TIN_DARK, 0.6);
    }
  }
  p = lay(p, min(ossi, hooves) * ppu, TIN_BLACK, 1.2);
  // the eye: white, then black
  let eye = length(q - (skull + hd * 0.035 + up * 0.012));
  p = lay(p, (eye - 0.013) * ppu, TIN_WHITE, 0.6);
  p = lay(p, (eye - 0.007) * ppu, TIN_BLACK, 0.6);
  // the nostril
  p = lay(p, (length(q - (tip + hd * 0.15 + up * 0.004)) - 0.004) * ppu, TIN_BLACK, 0.5);
  // the white dots down the mane's edge, the brush's last touch
  let along = dot(q, n);
  let k0 = floor(along / 0.05 - 0.5);
  var dd = 1.0;
  for (var j = 0; j < 2; j++) {
    let k = k0 + f32(j);
    if (k >= 1.0 && k <= 16.0) {
      let dp = vec2<f32>(0.02, -0.02) + n * (k + 0.5) * 0.05 - vec2<f32>(n.y, -n.x) * mix(0.046, 0.026, (k + 0.5) / 19.0);
      dd = min(dd, length(q - dp) - 0.0075);
    }
  }
  if (head > 0.01) {
    p = lay(p, dd * ppu, TIN_WHITE, 0.5);
  }
  return p;
}

fn dots(p0: Paint, px: vec2<f32>) -> Paint {
  var p = p0;
  // the score: a red dot with a white heart for a round won, an empty ring for one to win
  for (var i = 20; i < 26; i++) {
    let s = u.s[i];
    if (s.w <= 0.0) { continue; }
    let d = length(px - s.xy);
    p = lay(p, d - s.w, TIN_BLACK, 0.8);
    if (s.z > 0.5) {
      p = lay(p, d - s.w * 0.8, TIN_RED, 0.8);
      p = lay(p, d - s.w * 0.3, TIN_WHITE, 0.6);
    } else {
      p = lay(p, d - s.w * 0.72, TIN_GRASS, 0.4);
    }
  }
  // the dust a blow raises, painted as a ring of ochre dots opening out
  for (var i = 26; i < 32; i++) {
    let s = u.s[i];
    if (s.w <= 0.0) { continue; }
    let r = s.w * (28.0 + 70.0 * sqrt(s.z)) * u.s[0].z;
    let dr = max(0.0, 1.0 - s.z / 1.4) * s.w * 7.0 * u.s[0].z;
    let rel = px - s.xy;
    let a = atan2(rel.y, rel.x);
    let k = round(a / 0.6981) * 0.6981;
    let c = s.xy + vec2<f32>(cos(k), sin(k)) * r;
    p = lay(p, length(px - c) - dr, TIN_CREAM, 0.6);
  }
  // the count-in: three orange suns across the middle, one fewer at each beat
  let left = u.s[1].x;
  if (left > 0.0) {
    let ctr = u.s[0].xy * 0.5;
    let r = 13.0 * u.s[0].z;
    for (var i = 0; i < 3; i++) {
      if (f32(i) >= left) { continue; }
      let c = ctr + vec2<f32>((f32(i) - 1.0) * 2.8 * r, 0.0);
      let d = length(px - c);
      p = lay(p, d - r - 2.5, TIN_BLACK, 0.8);
      p = lay(p, d - r, TIN_ORANGE, 0.8);
      p = lay(p, d - r * 0.45, TIN_YELLOW, 0.6);
    }
  }
  return p;
}

// The sun in the middle of the board, where the necks meet: a flat disc, a ring of red dots round it.
fn sun(p0: Paint, px: vec2<f32>, ppp: f32) -> Paint {
  var p = p0;
  let size = u.s[0].xy;
  let ctr = size * 0.5;
  let r = 0.2 * min(size.x, size.y);
  let rel = px - ctr;
  let d = length(rel);
  p = lay(p, d - r * 1.04, TIN_ORANGE, 1.0);
  p = lay(p, d - r, TIN_YELLOW, 0.8);
  let a = atan2(rel.y, rel.x);
  let step_a = 6.2831853 / 28.0;
  let k = round(a / step_a) * step_a;
  let c = ctr + vec2<f32>(cos(k), sin(k)) * r * 1.2;
  p = lay(p, length(px - c) - r * 0.05, TIN_RED, 0.6);
  let k2 = round((a - step_a * 0.5) / step_a) * step_a + step_a * 0.5;
  let c2 = ctr + vec2<f32>(cos(k2), sin(k2)) * r * 1.36;
  p = lay(p, length(px - c2) - r * 0.028, TIN_WHITE, 0.5);
  return p;
}

// The winner's grass flowers, opening one by one along its horizon while the win stands.
fn flowers(p0: Paint, b: Bull, q: vec2<f32>, px: f32, grown: f32) -> Paint {
  var p = p0;
  let gap = 0.075 * b.across;
  let k = floor(q.x / gap);
  let order = hash2(vec2<f32>(k, 2.0));
  let r = 0.022 * b.deep * clamp(grown * 1.5 - order, 0.0, 1.0);
  if (r <= 0.0) { return p; }
  let c = vec2<f32>((k + 0.5) * gap, b.ground + (0.04 + 0.05 * hash2(vec2<f32>(k, 5.0))) * b.deep);
  let d = (length(q - c) - r) * px;
  p = lay(p, d - 1.5, TIN_BLACK, 0.6);
  p = lay(p, d, TIN_RED, 0.8);
  p = lay(p, d + r * 0.55 * px, TIN_YELLOW, 0.6);
  return p;
}

fn paint(px: vec2<f32>) -> Paint {
  let ppp = u.s[0].z;
  var p: Paint;
  p.c = TIN_SKY;
  p.h = 1.0;
  let b0 = bull(0);
  let b1 = bull(1);
  let q0 = local(b0, px);
  let q1 = local(b1, px);
  var mine = 1;
  var bm = b1; var qm = q1; var bo = b0; var qo = q0;
  if (q0.y < b0.deep) { mine = 0; bm = b0; qm = q0; bo = b1; qo = q1; }
  p = ground(p, bm, qm, ppp);
  p = sun(p, px, ppp);
  let winner = i32(u.s[1].z);
  if (winner == mine && u.s[1].y >= 3.0) {
    p = flowers(p, bm, qm, ppp, u.s[1].w);
  }
  // the bull whose head is over the pixel's half goes on last, so a neck reaching across lies over the
  // other's ground
  p = giraffe(p, bo, qo, ppp);
  p = giraffe(p, bm, qm, ppp);
  p = dots(p, px);
  return p;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let size = u.s[0].xy;
  let px = i.uv * size;
  let p = paint(px);
  // the gloss: the enamel's lips tilt toward and away from the window (up and to the left)
  let gx = dpdx(p.h);
  let gy = dpdy(p.h);
  let peel = (noise2(px * 0.09) - 0.5) * 0.06;
  let nrm = normalize(vec3<f32>(-gx * 0.9 + peel, -gy * 0.9 - peel, 1.0));
  let light = normalize(vec3<f32>(-0.45, -0.65, 0.62));
  let lit = clamp(dot(nrm, light) / light.z, 0.55, 1.6);
  var c = p.c * mix(1.0, lit, 0.55);
  // the window's reflection across the board, a soft band, bent where the paint rises
  let v = (px.x * 0.55 + px.y * 0.35) / max(size.x, 1.0) + nrm.x * 0.6 + nrm.y * 0.4;
  let band = smoothstep(0.32, 0.40, v) * (1.0 - smoothstep(0.52, 0.64, v));
  c = c + vec3<f32>(0.10, 0.10, 0.09) * band;
  // a lip facing the window catches it as a bright line
  let rim = clamp(-(gx * 0.45 + gy * 0.65) * 0.9, 0.0, 1.0);
  c = c + vec3<f32>(0.42, 0.41, 0.38) * rim * 0.5;
  // the board's edges, where the enamel thins over the hardboard's cut
  let e = min(min(px.x, size.x - px.x), min(px.y, size.y - px.y));
  c = mix(vec3<f32>(0.36, 0.24, 0.14), c, smoothstep(0.0, 3.0 * u.s[0].z, e));
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
