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
// u.s[44]: the sun (x px, y px, r px)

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
const TIN_INDIGO = vec3<f32>(0.16, 0.20, 0.58);
const TIN_NAVY = vec3<f32>(0.08, 0.10, 0.34);
const TIN_PINK = vec3<f32>(0.94, 0.48, 0.60);
const TIN_TEAL = vec3<f32>(0.05, 0.62, 0.62);
const TIN_LILAC = vec3<f32>(0.70, 0.54, 0.86);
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
  jolt: f32, daze: f32, tall: f32, head: vec2<f32>, cue: vec2<f32>,
};

fn bull(i: i32) -> Bull {
  let k = 4 + i * 8;
  var b: Bull;
  b.o = u.s[k].xy; b.ax = u.s[k].zw; b.ay = u.s[k + 1].xy; b.ppp = u.s[k + 1].z; b.unit = u.s[k + 1].w;
  // a blow taken shudders the neck back for a moment (`pack`'s recoil)
  b.withers = u.s[k + 2].xy; b.th = u.s[k + 2].z + u.s[k + 5].w; b.hurt = u.s[k + 2].w;
  b.stride = u.s[k + 3].x; b.walking = u.s[k + 3].y; b.facing = u.s[k + 3].z; b.spread = u.s[k + 3].w;
  b.ground = u.s[k + 4].x; b.deep = u.s[k + 4].y; b.across = u.s[k + 4].z; b.dark = u.s[k + 4].w;
  b.heavy = u.s[2].y;
  b.jolt = u.s[k + 5].x; b.daze = u.s[k + 5].y; b.tall = u.s[k + 5].z;
  b.head = u.s[k + 6].xy; b.cue = u.s[k + 6].zw;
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

// A bull's coat: its fill, its patches' two tins, and the colour of its marks (the near bull yellow with
// brown patches, the far one cream with indigo: one tin each player can find their own by).
struct Coat { fill: vec3<f32>, spot: vec3<f32>, spot2: vec3<f32> };
fn coat(i: f32) -> Coat {
  var c: Coat;
  if (i < 0.5) {
    c.fill = TIN_YELLOW; c.spot = TIN_BROWN; c.spot2 = TIN_DARK;
  } else {
    c.fill = TIN_CREAM; c.spot = TIN_INDIGO; c.spot2 = TIN_NAVY;
  }
  return c;
}

// The head's shapes, in the bull's drawing's frame: the whole head's distance (skull, muzzle, jaw, boss,
// ear), the ossicones' stalks, their knobs, the ear's inside, and where the eye and nostril go.
struct Head { fig: f32, stalks: f32, knobs: f32, inner: f32, eye: vec2<f32>, nose: vec2<f32>, hd: vec2<f32>, up: vec2<f32> };

fn head_of(q: vec2<f32>, tip: vec2<f32>, a: f32, heavy: f32) -> Head {
  var h: Head;
  let hd = rot(a);            // along the head, toward the muzzle
  let up = rot(a - 1.5708);   // the head's top, where the ossicones stand
  let c = tip + hd * 0.012 + up * 0.012; // the skull's crown
  // a heavy round skull, the long muzzle tapering from it, the jaw's line under it
  let skull = cone(q, c - hd * 0.01, c + hd * 0.03, 0.052, 0.046);
  let muzzle = cone(q, c + hd * 0.05 - up * 0.004, c + hd * 0.175 - up * 0.02, 0.032, 0.019);
  let jaw = cone(q, c - up * 0.026, c + hd * 0.12 - up * 0.036, 0.026, 0.013);
  // the bull's middle lump on its brow, a third horn of bone
  let boss = length(q - (c + hd * 0.065 + up * 0.03)) - mix(0.008, 0.016, heavy);
  // the ear, a long leaf laid back behind the horns
  let ed = rot(a - 1.5708 - 1.05);
  let e0 = c - hd * 0.03 + up * 0.026;
  let ear = min(cone(q, e0, e0 + ed * 0.045, 0.008, 0.02), cone(q, e0 + ed * 0.045, e0 + ed * 0.1, 0.02, 0.003));
  h.inner = cone(q, e0 + ed * 0.025, e0 + ed * 0.08, 0.004, 0.007);
  // the ossicones: two thick stalks of the head's own colour standing up from the crown, a black knob on each
  // (thin, with black tufts, on a light skull)
  let ol = mix(0.05, 0.08, heavy);
  let od = rot(a - 1.5708 - 0.22);
  let o1 = c + up * 0.036 + hd * 0.012;
  let o2 = c + up * 0.032 - hd * 0.018;
  let od2 = rot(a - 1.5708 - 0.42);
  h.stalks = min(cone(q, o1, o1 + od * ol, 0.016, 0.012), cone(q, o2, o2 + od2 * ol * 0.88, 0.015, 0.011));
  let kr = mix(0.011, 0.021, heavy);
  h.knobs = min(length(q - (o1 + od * ol)) - kr, length(q - (o2 + od2 * ol * 0.88)) - kr * 0.92);
  h.fig = min(min(min(skull, muzzle), min(jaw, boss)), ear);
  h.eye = c + hd * 0.04 + up * 0.006;
  h.nose = c + hd * 0.178 - up * 0.01;
  h.hd = hd; h.up = up;
  return h;
}

// One bull, in the painter's order. `q` is its seat's frame (points); `px` px a point.
fn giraffe(p0: Paint, b: Bull, q0: vec2<f32>, px: f32) -> Paint {
  var p = p0;
  let unit = b.unit;
  // its own drawing's frame: the withers at 0, a unit its drawing's size, x toward the other bull
  var q = (q0 - b.withers) / unit;
  q.x = q.x * b.facing;
  if (q.x < -0.6 || q.x > 1.3 || q.y < -0.4 || q.y > 1.3) { return p; }
  let ppu = unit * px; // px a unit
  let gy = (b.ground - b.withers.y) / unit; // the ground's height
  let s = b.stride;
  let w = b.walking;
  let spread = b.spread;
  let cc = coat(b.dark);
  // the legs: front pair spread to brace (or walking), hind pair
  let swing1 = sin(s) * 0.05 * w;
  let swing2 = sin(s + 3.14) * 0.05 * w;
  let f1 = vec2<f32>(0.035 + spread + swing1, gy);
  let f2 = vec2<f32>(-0.04 - spread * 0.4 + swing2, gy);
  let h1 = vec2<f32>(-0.22 + swing2, gy);
  let h2 = vec2<f32>(-0.29 - spread * 0.3 + swing1, gy);
  let fl1 = cone(q, vec2<f32>(0.0, -0.07), f1, 0.024, 0.012);
  let fl2 = cone(q, vec2<f32>(-0.035, -0.07), f2, 0.022, 0.011);
  let hl1 = cone(q, vec2<f32>(-0.23, -0.09), h1, 0.026, 0.012);
  let hl2 = cone(q, vec2<f32>(-0.27, -0.09), h2, 0.024, 0.011);
  let legs = min(min(fl1, fl2), min(hl1, hl2));
  // the body, sloping from the high withers to the rump
  let body = cone(q, vec2<f32>(-0.01, -0.035), vec2<f32>(-0.25, -0.075), 0.075, 0.052);
  // the neck about the withers
  let n = rot(b.th);
  let tip = n * NECK;
  let neck = cone(q, vec2<f32>(0.02, -0.02), tip, 0.05, 0.026);
  // the head, at a right angle to the neck's top, knocked askew by a blow taken
  let hh = head_of(q, tip, b.th + 1.85 + b.jolt, b.heavy);
  let head = hh.fig;
  let tail = cone(q, vec2<f32>(-0.29, -0.06), vec2<f32>(-0.31 + sin(s * 0.7) * 0.01, -0.22), 0.006, 0.004);
  let tuft = cone(q, vec2<f32>(-0.31, -0.2), vec2<f32>(-0.312, -0.25), 0.006, 0.014);
  let hooves = min(min(length(q - f1), length(q - f2)), min(length(q - h1), length(q - h2))) - 0.014;
  let fig = min(min(min(legs, body), min(neck, head)), min(min(tail, tuft), hh.stalks));
  let whole = min(min(fig, hh.knobs), hooves);
  // the black outline first (Tingatinga's figures sit on a black line laid wider than the fill)
  let line = 2.2 + 0.0035 * ppu;
  p = lay(p, whole * ppu - line, TIN_BLACK, 1.0);
  // the fill
  p = lay(p, fig * ppu, cc.fill, 1.0);
  // the patches, cells of the coat's dark tin with the fill between, on the neck in the neck's frame
  if (fig * ppu < -1.0) {
    let on_neck = step(neck, body) * step(neck, legs);
    let nf = vec2<f32>(dot(q, vec2<f32>(n.y, -n.x)), dot(q, n));
    let cp = mix(q, nf, on_neck) * vec2<f32>(19.0, 17.0) + vec2<f32>(b.dark * 7.3, 0.0);
    let c = cells(cp);
    let low = smoothstep(gy + 0.07, gy + 0.16, q.y); // the socks, unpatched
    let gap = 0.16;
    let pd = (gap - c.x) / 17.0 * ppu;
    let tin = mix(cc.spot, cc.spot2, 0.3 + c.y * 0.4);
    if (low > 0.5 && head > 0.0 && hh.stalks > 0.0) {
      p = lay(p, max(pd, fig * ppu + 2.5) , tin, 0.8);
    }
    // the mane: a dark comb down the back of the neck
    let mane = abs(dot(q - vec2<f32>(0.02, -0.02), vec2<f32>(n.y, -n.x)) + mix(0.048, 0.028, clamp(dot(q, n) / NECK, 0.0, 1.0)));
    let comb = max(mane - 0.008, -neck - 0.025) ;
    if (dot(q, n) > 0.05 && dot(q, n) < NECK - 0.08) {
      p = lay(p, comb * ppu, cc.spot2, 0.6);
    }
  }
  // the blows it has taken: three tall lozenges down its flank (not the score's round medallions), white
  // with a black edge, each filled from its point with a red lozenge as a blow lands on it (a weak blow
  // fills part of one); three and it walks away
  let taken = b.hurt * 3.0;
  for (var j = 0; j < 3; j++) {
    let x = -0.055 - 0.07 * f32(j);
    let c = vec2<f32>(x, -0.035 + (x + 0.01) * 0.1667);
    let r = 0.03;
    let d = lozenge(q - c, r);
    p = lay(p, d * ppu - 1.8, TIN_BLACK, 0.7);
    p = lay(p, d * ppu, TIN_WHITE, 0.7);
    let f = clamp(taken - f32(j), 0.0, 1.0);
    if (f > 0.02) {
      p = lay(p, lozenge(q - c, r * 0.72 * sqrt(f)) * ppu, TIN_RED, 0.6);
    }
  }
  // the ear's inside, the ossicones' knobs and the hooves, black
  p = lay(p, hh.inner * ppu, TIN_PINK, 0.5);
  p = lay(p, min(hh.knobs, hooves) * ppu, TIN_BLACK, 1.2);
  // the eye: white, then black; shut (a black lid's line) for a beat after a blow
  let eye = length(q - hh.eye);
  if (b.daze > 0.5) {
    let lid = cone(q, hh.eye - hh.hd * 0.017 + hh.up * 0.004, hh.eye + hh.hd * 0.017 + hh.up * 0.004, 0.0045, 0.0045);
    p = lay(p, lid * ppu, TIN_BLACK, 0.6);
  } else {
    p = lay(p, (eye - 0.017) * ppu - 1.5, TIN_BLACK, 0.6);
    p = lay(p, (eye - 0.017) * ppu, TIN_WHITE, 0.6);
    p = lay(p, (length(q - (hh.eye + hh.hd * 0.004)) - 0.009) * ppu, TIN_BLACK, 0.6);
  }
  // the nostril, the mouth's line
  p = lay(p, (length(q - hh.nose) - 0.006) * ppu, TIN_BLACK, 0.5);
  let mouth = cone(q, hh.nose - hh.up * 0.018 - hh.hd * 0.005, hh.nose - hh.up * 0.014 - hh.hd * 0.05, 0.0025, 0.002);
  p = lay(p, mouth * ppu, TIN_BLACK, 0.4);
  // the white dots down the mane's edge, the brush's last touch
  let along = dot(q, n);
  let k0 = floor(along / 0.05 - 0.5);
  var dd = 1.0;
  for (var j = 0; j < 2; j++) {
    let k = k0 + f32(j);
    if (k >= 1.0 && k <= 16.0) {
      let dp = vec2<f32>(0.02, -0.02) + n * (k + 0.5) * 0.05 - vec2<f32>(n.y, -n.x) * mix(0.046, 0.028, (k + 0.5) / 19.0);
      dd = min(dd, length(q - dp) - 0.0075);
    }
  }
  if (head > 0.01) {
    p = lay(p, dd * ppu, TIN_WHITE, 0.5);
  }
  return p;
}

// A lozenge `r` tall and half as wide, standing on its point (a distance, near enough for an edge).
fn lozenge(q: vec2<f32>, r: f32) -> f32 {
  return (abs(q.x) * 2.0 + abs(q.y) - r) * 0.447;
}

// A star of eight sharp points, `r` to its points (iq's star; `m` from 2, an octagon, to 8, sharpest).
fn star8(p0: vec2<f32>, r: f32, m: f32) -> f32 {
  let an = 3.14159265 / 8.0;
  let en = 3.14159265 / m;
  let acs = vec2<f32>(cos(an), sin(an));
  let ecs = vec2<f32>(cos(en), sin(en));
  let a = atan2(p0.x, p0.y);
  let bn = a - 2.0 * an * floor(a / (2.0 * an)) - an;
  var p = length(p0) * vec2<f32>(cos(bn), abs(sin(bn)));
  p -= r * acs;
  p += ecs * clamp(-dot(p, ecs), 0.0, r * acs.y / ecs.y);
  return length(p) * sign(p.x);
}

// A blow's burst at the point where the ossicones land: a big sharp star of eight white spikes with a black
// edge, a second star of the striker's own dark tin turned between them (red for a good blow, which is
// larger), and a yellow heart; it springs open, holds for half a second, and goes, laid over the bulls where
// they touch.
fn bursts(p0: Paint, px: vec2<f32>) -> Paint {
  var p = p0;
  let ppp = u.s[0].z;
  for (var i = 26; i < 32; i++) {
    let s = u.s[i];
    if (s.w <= 0.0 || s.z >= 0.65) { continue; }
    let rel = px - s.xy;
    let open = min(s.z / 0.05, 1.0) * (1.0 + 0.25 * (1.0 - smoothstep(0.05, 0.2, s.z)))
      * (1.0 - smoothstep(0.45, 0.65, s.z));
    let good = u.s[i + 6].y > 0.5;
    let rs = (0.5 + 0.5 * s.w) * select(40.0, 56.0, good) * ppp * open;
    if (length(rel) > rs + 4.0 * ppp) { continue; }
    let d = length(rel);
    // straight-edged spikes, sharp: eight points, a second star turned between them
    let ds = star8(rel, rs, 4.6);
    let ds2 = star8(vec2<f32>(rel.x * 0.9239 - rel.y * 0.3827, rel.x * 0.3827 + rel.y * 0.9239), rs * 0.5, 4.0);
    let cc = coat(u.s[i + 6].x);
    p = lay(p, ds - 2.5 * ppp, TIN_BLACK, 0.8);
    p = lay(p, ds, TIN_WHITE, 0.8);
    p = lay(p, ds2 - 1.5 * ppp, TIN_BLACK, 0.6);
    p = lay(p, ds2, select(cc.spot, TIN_RED, good), 0.6);
    p = lay(p, d - rs * 0.13, TIN_YELLOW, 0.5);
  }
  return p;
}

// The score's medallions, the blows' bursts and dust, the count-in's suns: the dots, laid last.
fn dots(p0: Paint, px: vec2<f32>) -> Paint {
  var p = p0;
  let ppp = u.s[0].z;
  // the score: a ring for each round to win, filled in the bull's coat (its spot tin, its fill's heart)
  // when won; the newest swells past full with the beat, and throws a ring of dots
  for (var i = 20; i < 26; i++) {
    let s = u.s[i];
    if (s.w <= 0.0) { continue; }
    let cc = coat(u.s[i + 18].y);
    let age = u.s[i + 18].x;
    let d = length(px - s.xy);
    if (d > s.w * 4.0) { continue; }
    p = lay(p, d - s.w, TIN_BLACK, 0.8);
    p = lay(p, d - s.w * 0.8, TIN_LEAF, 0.4);
    if (s.z > 0.0) {
      let rf = s.w * 0.86 * s.z;
      p = lay(p, d - rf - 1.5 * ppp, TIN_BLACK, 0.6);
      p = lay(p, d - rf, cc.spot, 0.8);
      p = lay(p, d - rf * 0.42, cc.fill, 0.6);
    }
    if (age < 0.9) {
      let rel = px - s.xy;
      let a = atan2(rel.y, rel.x);
      let k = round(a / 0.6283) * 0.6283;
      let c = s.xy + vec2<f32>(cos(k), sin(k)) * s.w * (1.3 + 1.9 * age / 0.9);
      let dr = s.w * 0.22 * (1.0 - age / 0.9);
      p = lay(p, length(px - c) - dr - 1.2 * ppp, TIN_BLACK, 0.5);
      p = lay(p, length(px - c) - dr, cc.fill, 0.5);
    }
  }
  // round a blow's burst (`bursts`), a small ring of cream dots thrown out from the contact point and gone
  // in half a second (two heads meeting, white)
  for (var i = 26; i < 32; i++) {
    let s = u.s[i];
    if (s.w <= 0.0) { continue; }
    let by = u.s[i + 6].x;
    let rel = px - s.xy;
    let a = atan2(rel.y, rel.x);
    if (s.z > 0.9) { continue; }
    let r = s.w * (20.0 + 46.0 * sqrt(s.z)) * ppp;
    let dr = max(0.0, 1.0 - s.z / 0.9) * s.w * 5.0 * ppp;
    let k = round(a / 0.6981) * 0.6981;
    let c = s.xy + vec2<f32>(cos(k), sin(k)) * r;
    p = lay(p, length(px - c) - dr, select(TIN_CREAM, TIN_WHITE, by > 1.5), 0.6);
  }
  // the count-in: three orange suns across the middle, one fewer at each beat
  let left = u.s[1].x;
  if (left > 0.0) {
    let ctr = u.s[0].xy * 0.5;
    let r = 13.0 * ppp;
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
    p = flowers(p, bm, qm, ppp, u.s[1].w, select(1.0, 2.0, u.s[1].y > 3.5));
  }
  // the bull whose head is over the pixel's half goes on last, so a neck reaching across lies over the
  // other's ground
  p = giraffe(p, bo, qo, ppp);
  p = giraffe(p, bm, qm, ppp);
  p = bursts(p, px);
  p = dots(p, px);
  if (u.s[3].y > 0.5) {
    p = cue(p, bm, px);
  }
  p = halo(p, px);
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
  c = c + vec3<f32>(0.05, 0.05, 0.045) * band;
  // a lip facing the window catches it as a bright line
  let rim = clamp(-(gx * 0.45 + gy * 0.65) * 0.9, 0.0, 1.0);
  c = c + vec3<f32>(0.42, 0.41, 0.38) * rim * 0.5;
  // the board's edges, where the enamel thins over the hardboard's cut
  let e = min(min(px.x, size.x - px.x), min(px.y, size.y - px.y));
  c = mix(vec3<f32>(0.36, 0.24, 0.14), c, smoothstep(0.0, 3.0 * u.s[0].z, e));
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
