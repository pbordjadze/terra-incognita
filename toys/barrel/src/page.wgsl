// The page: laid paper with its tooth (the same sum as noise.rs's `tooth`, so the ink sits in it as it was
// pressed), the ink pressed and written on it (the log's ruling too), the card lying on the page with its own ink, the cards
// waiting in the barrel, the ink pad, and the carved blocks lying on the page, lit from their own heights.

struct U {
  screen: vec4<f32>,   // px w, px h, points a px... (ppp), time
  card: vec4<f32>,     // centre (pt), half size (pt)
  card2: vec4<f32>,    // turn, shown (0..1), lift, the days since it was left
  log: vec4<f32>,      // (unused: the log is ruled by the pen, in the page's ink)
  log2: vec4<f32>,     // (unused)
  tray: vec4<f32>,     // the box: x, y, w, h (pt)
  pad: vec4<f32>,      // the pad: centre, radius, how wet
  misc: vec4<f32>,     // the barrel: centre, highlight, 0
  blocks: array<array<vec4<f32>, 4>, 10>,
  wet: array<vec4<f32>, 8>,
  wet_age: array<vec4<f32>, 2>,
  minis: array<vec4<f32>, 6>,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var page_ink: texture_2d<f32>;
@group(0) @binding(2) var card_ink: texture_2d<f32>;
@group(0) @binding(3) var atlas: texture_2d<f32>;
@group(0) @binding(4) var samp: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

// ---- noise.rs's twins
fn hash3(x: i32, y: i32, s: u32) -> u32 {
  var h = bitcast<u32>(x) * 0x8da6b343u + bitcast<u32>(y) * 0xd8163841u + s * 0xcb1ab31fu;
  h = h ^ (h >> 15u); h = h * 0x2c1b3c6du; h = h ^ (h >> 12u); h = h * 0x297a2d39u; h = h ^ (h >> 15u);
  return h;
}
fn unit3(x: i32, y: i32, s: u32) -> f32 { return f32(hash3(x, y, s) >> 8u) / 16777216.0; }
fn value(p: vec2<f32>, s: u32) -> f32 {
  let f = floor(p); let i = vec2<i32>(f); let t = p - f; let w = t * t * (3.0 - 2.0 * t);
  let a = unit3(i.x, i.y, s); let b = unit3(i.x + 1, i.y, s);
  let c = unit3(i.x, i.y + 1, s); let d = unit3(i.x + 1, i.y + 1, s);
  return mix(mix(a, b, w.x), mix(c, d, w.x), w.y);
}
fn fbm(p: vec2<f32>, s: u32, oct: u32) -> f32 {
  var sum = 0.0; var amp = 1.0; var f = 1.0; var norm = 0.0;
  for (var o = 0u; o < oct; o = o + 1u) {
    sum = sum + amp * (value(p * f, s + o * 101u) * 2.0 - 1.0);
    norm = norm + amp; amp = amp * 0.5; f = f * 2.03;
  }
  return sum / norm;
}
const LAID: f32 = 2.6;
const CHAIN: f32 = 72.0;
fn tooth(p: vec2<f32>) -> f32 {
  let fibre = fbm(vec2(p.x * 0.9 + p.y * 0.15, p.y * 2.2), 11u, 3u);
  let laid = sin(p.y * 6.2831853 / LAID);
  let wander = value(vec2(p.y * 0.02, 0.0), 5u) * 3.0;
  let c = fract((p.x + wander) / CHAIN) - 0.5;
  let k = c * CHAIN / 1.6;
  let chain = max(1.0 - k * k, 0.0);
  return clamp(0.55 * fibre + 0.32 * laid - 0.10 * chain, -1.0, 1.0);
}

fn rot(v: vec2<f32>, a: f32) -> vec2<f32> {
  let c = cos(a); let s = sin(a);
  return vec2(c * v.x - s * v.y, s * v.x + c * v.y);
}
fn box_sd(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
  let q = abs(p) - half + vec2(r);
  return length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

// ---- the paper
const INK_FRESH: vec3<f32> = vec3(0.075, 0.066, 0.062);
const INK_OLD: vec3<f32> = vec3(0.29, 0.205, 0.13);

fn paper(p: vec2<f32>, seed: u32, base: vec3<f32>, old: f32) -> vec3<f32> {
  let t = tooth(p);
  let tx = tooth(p + vec2(0.6, 0.0)) - t;
  let ty = tooth(p + vec2(0.0, 0.6)) - t;
  // the tooth lit from the top left, raking
  var c = base * (1.0 + 0.045 * t - 0.09 * (tx + ty));
  // the pulp's cloudiness, seen in the sheet's tone
  let cloud = fbm(p * 0.035, seed + 3u, 4u);
  c = c * (1.0 + 0.035 * cloud);
  // foxing: small rust spots, and a tide line of an old damp
  let fox = value(p * 0.16, seed + 17u) * value(p * 0.011, seed + 19u) * value(p * 0.05, seed + 23u);
  let spot = smoothstep(0.36, 0.48, fox);
  c = mix(c, c * vec3(0.88, 0.78, 0.64), spot * 0.45 * old);
  let tide = fbm(p * 0.005, seed + 29u, 3u);
  c = mix(c, c * vec3(0.96, 0.92, 0.84), smoothstep(0.30, 0.34, tide) * (1.0 - smoothstep(0.34, 0.46, tide)) * 0.5 * old);
  return c;
}

fn ink_col(d: f32, age: f32, under: vec3<f32>) -> vec3<f32> {
  let ink = mix(INK_FRESH, INK_OLD, age);
  return mix(under, ink, clamp(d * 1.02, 0.0, 1.0));
}

// the shine of wet ink over the last few impressions
fn wet_at(p: vec2<f32>) -> f32 {
  var w = 0.0;
  for (var i = 0; i < 8; i = i + 1) {
    let b = u.wet[i];
    let age = u.wet_age[i / 4][i % 4];
    if (age >= 0.0 && p.x > b.x && p.y > b.y && p.x < b.z && p.y < b.w) {
      w = max(w, 1.0 - smoothstep(2.0, 24.0, age));
    }
  }
  return w;
}

fn inked(under: vec3<f32>, t: texture_2d<f32>, uv: vec2<f32>, texel: vec2<f32>, p: vec2<f32>) -> vec3<f32> {
  let k = textureSampleLevel(t, samp, uv, 0.0);
  var c = ink_col(k.r, k.g, under);
  if (k.r > 0.02) {
    let w = wet_at(p);
    if (w > 0.0) {
      let dx = textureSampleLevel(t, samp, uv + vec2(texel.x, 0.0), 0.0).r - k.r;
      let dy = textureSampleLevel(t, samp, uv + vec2(0.0, texel.y), 0.0).r - k.r;
      let lit = clamp(-(dx + dy) * 3.0, 0.0, 1.0);
      c = c + vec3(0.55, 0.53, 0.5) * lit * w * k.r + vec3(0.04) * w * k.r;
    }
  }
  return c;
}

// ---- the blocks
struct Hit { c: vec3<f32>, a: f32 };

fn wood(stuff: f32, g: f32, p: vec2<f32>) -> vec3<f32> {
  if (stuff < 0.5) {
    let late = pow(g, 3.0);
    return mix(vec3(0.76, 0.58, 0.37), vec3(0.52, 0.34, 0.19), late) * (0.94 + 0.06 * value(p * 0.7, 9u));
  } else if (stuff < 1.5) {
    return mix(vec3(0.84, 0.76, 0.58), vec3(0.90, 0.83, 0.66), g);
  }
  return mix(vec3(0.94, 0.88, 0.72), vec3(0.88, 0.80, 0.62), g * 0.5);
}

// block `i` at `p`: its colour and cover (face up: the carving lit; face down: its back), or its shadow
fn block_at(i: i32, p: vec2<f32>) -> Hit {
  let a = u.blocks[i][0]; let b = u.blocks[i][1]; let c = u.blocks[i][2]; let d = u.blocks[i][3];
  var h: Hit; h.c = vec3(0.0); h.a = 0.0;
  if (c.w <= 0.0) { return h; }
  let lift = c.y;
  // a block held up toward the eye looks a little larger
  let half = a.zw * (1.0 + 0.10 * lift);
  let local = rot(p - a.xy, -c.x);
  let reach = half + vec2(2.0 + lift * 6.0);
  if (abs(local.x) > reach.x + 4.0 || abs(local.y) > reach.y + 4.0) { return h; }
  var q = local / (2.0 * half) + vec2(0.5);
  // a carved face is the mirror of what it prints; its back, seen from above, the print's way round
  if (c.z > 0.5) { q.x = 1.0 - q.x; }
  let uv = mix(b.xy, b.zw, q);
  let asz = vec2<f32>(textureDimensions(atlas));
  let tx = 1.0 / asz;
  let inside = q.x >= 0.0 && q.y >= 0.0 && q.x <= 1.0 && q.y <= 1.0;
  let s = textureSampleLevel(atlas, samp, uv, 0.0);
  if (!inside || s.a < 0.5) {
    // lying face up on the page, its side shows below and right of the face: the block's thickness
    if (c.z > 0.5 && lift < 0.5) {
      var qd = (local - rot(vec2(1.1, 1.9), -c.x)) / (2.0 * half) + vec2(0.5);
      qd.x = 1.0 - qd.x;
      if (qd.x >= 0.0 && qd.y >= 0.0 && qd.x <= 1.0 && qd.y <= 1.0) {
        let sd2 = textureSampleLevel(atlas, samp, mix(b.xy, b.zw, qd), 0.0);
        if (sd2.a > 0.5) {
          h.c = wood(d.x, sd2.b, p) * 0.46;
          h.a = c.w;
          return h;
        }
      }
    }
    // its shadow on what lies below, longer the higher it is held
    let off = vec2(2.0, 3.0) * (1.0 + lift * 3.0);
    var qs = (local - rot(off, -c.x)) / (2.0 * half) + vec2(0.5);
    if (c.z > 0.5) { qs.x = 1.0 - qs.x; }
    if (qs.x >= 0.0 && qs.y >= 0.0 && qs.x <= 1.0 && qs.y <= 1.0) {
      let sh = textureSampleLevel(atlas, samp, mix(b.xy, b.zw, qs), 1.5).a;
      h.a = -sh * (0.42 - 0.15 * lift) * c.w;
    }
    return h;
  }
  let ht = s.r * 1.06;
  let hx = textureSampleLevel(atlas, samp, uv + vec2(tx.x, 0.0), 0.0).r * 1.06 - textureSampleLevel(atlas, samp, uv - vec2(tx.x, 0.0), 0.0).r * 1.06;
  let hy = textureSampleLevel(atlas, samp, uv + vec2(0.0, tx.y), 0.0).r * 1.06 - textureSampleLevel(atlas, samp, uv - vec2(0.0, tx.y), 0.0).r * 1.06;
  let edge = textureSampleLevel(atlas, samp, uv + vec2(tx.x, tx.y) * 1.5, 0.0).a;
  var col: vec3<f32>;
  if (c.z > 0.5) {
    // face up: the carving, lit from the top left
    let n = normalize(vec3(-hx * 9.0, -hy * 9.0, 1.0));
    let lam = clamp(dot(n, normalize(vec3(-0.5, -0.6, 0.65))), 0.0, 1.0);
    let ao = 0.42 + 0.58 * smoothstep(0.42, 1.0, ht);
    col = wood(d.x, s.b, p) * (0.35 + 0.8 * lam) * ao;
    let spec = pow(clamp(dot(reflect(normalize(vec3(0.5, 0.6, -0.65)), n), vec3(0.0, 0.0, 1.0)), 0.0, 1.0), 18.0);
    let wet = smoothstep(0.0, 0.35, s.g);
    let top = smoothstep(0.80, 0.92, ht);
    col = mix(col, INK_FRESH * (0.55 + 0.5 * lam), clamp(wet * top * 0.86, 0.0, 0.86)) + vec3(0.42) * spec * wet * top;
  } else {
    // face down: the block's back, sawn and planed
    col = wood(d.x, s.b, p) * 0.92;
  }
  // the block's side, seen as a dark rim at its edge
  col = col * (0.62 + 0.38 * edge);
  h.c = col; h.a = c.w;
  return h;
}

// ---- the pad: the blocks lie loose on the page beside a pad of cloth soaked in ink, which has stained the
// page round it where it was set down before
fn tray(p: vec2<f32>, under: vec3<f32>) -> vec3<f32> {
  let r = u.tray;
  if (r.z <= 0.0) { return under; }
  var c = under;
  let q = rot(p - u.pad.xy, 0.06);
  let half = vec2(u.pad.z * 1.2, u.pad.z * 0.95);
  // the board the cloth is tacked to, and the cloth on it
  let board = box_sd(q, half, 2.0);
  let rag = 0.5 * (value(q * 0.6, 43u) - 0.5);
  let sd = box_sd(q, half - vec2(2.6), 2.5) + rag;
  // the old stain, ink soaked into the page a little off where the pad lies now
  let st = box_sd(q - vec2(-3.0, 3.5), half * 1.06, 3.0) + 2.4 * (value(q * 0.2, 53u) - 0.5);
  let ring = (1.0 - smoothstep(0.0, 1.8, abs(st))) * 0.35 + (1.0 - smoothstep(-6.0, 0.0, st)) * 0.10;
  c = mix(c, c * vec3(0.58, 0.53, 0.50), ring);
  // its shadow, close under it
  let sh = box_sd(q - vec2(1.2, 2.0), half, 2.0);
  c = c * (1.0 - 0.34 * (1.0 - smoothstep(-0.5, 2.0, sh)));
  if (board < 0.0) {
    let g = sin((q.x + 4.0 * value(q * vec2(0.04, 0.3), 31u)) * 1.1) * 0.5 + 0.5;
    c = mix(vec3(0.62, 0.45, 0.28), vec3(0.47, 0.32, 0.19), pow(g, 3.0));
    c = c * (0.86 + 0.18 * smoothstep(-2.0, 0.0, board) * step(q.x + q.y, 0.0));
  }
  if (sd < 0.0) {
    // the cloth: a coarse weave, black and wet with ink where the blocks are dabbed, drier at its edges
    let wx = sin(q.x * 2.4 + 0.7 * sin(q.y * 0.8));
    let wy = sin(q.y * 2.4 + 0.5 * sin(q.x * 0.7));
    let weave = 0.5 + 0.25 * (wx + wy);
    let wet = u.pad.w * (0.6 + 0.4 * smoothstep(0.0, 4.0, -sd));
    var cl = mix(vec3(0.33, 0.30, 0.27), vec3(0.085, 0.078, 0.072), wet) * (0.7 + 0.55 * weave);
    // the wet ink's sheen, from the top left
    let g = value(q * 0.22, 59u);
    let lit = clamp((-q.x - q.y) / (u.pad.z * 2.0) + 0.5, 0.0, 1.0);
    cl = cl + vec3(0.20, 0.20, 0.21) * wet * smoothstep(0.4, 0.8, g) * lit * weave * weave;
    c = cl;
  }
  return c;
}

// ---- the card: a piece of the same laid paper, cut, aged by the days it has waited: toned toward the log's
// own brown, foxed, its edges browned with handling, folded once across (the crease opening as it is
// carried), its corners worn round, and after months one corner turned down on itself.
fn card_on(p: vec2<f32>, under: vec3<f32>) -> vec3<f32> {
  var c = under;
  let l = rot(p - u.card.xy, -u.card2.x);
  let half = u.card.zw;
  let days = max(u.card2.w, 0.0);
  let old = 1.0 - exp(-days / 90.0);
  let s = half.x / 120.0;
  // the corners worn round, the more the longer it was carried
  let wear = (1.2 + 9.0 * sqrt(smoothstep(2.0, 300.0, days))) * s;
  let deckle = 0.7 * (value(l * 0.7, 61u) - 0.5) + 0.5 * (value(l * 0.16, 67u) - 0.5) * (0.4 + old);
  var sd = box_sd(l, half, wear) + deckle;
  // one corner (the top left) turned down after a couple of months
  let dog = 26.0 * s * smoothstep(50.0, 160.0, days);
  let corner = -half.x - half.y;
  let fold = corner + dog * 1.41;
  let k = l.x + l.y;
  var flap = false;
  var flap_l = l;
  if (dog > 0.5) {
    if (k < fold) {
      sd = max(sd, 0.6);
    } else {
      // the turned-down corner lies over the card: the mirror of the corner across the fold
      let m = l - vec2(k - fold) ;
      if (box_sd(m, half, wear) < 0.0 && m.x + m.y < fold) {
        flap = true;
        flap_l = m;
      }
    }
  }
  // lying flat on the page it shows only a thin dark line of shadow; held up, a soft one
  let lift = u.card2.z;
  let off = vec2(0.9, 1.3) + vec2(2.0, 3.5) * lift * 2.0;
  var shs = box_sd(l - off, half, wear) + deckle;
  if (dog > 0.5 && l.x + l.y - off.x - off.y < fold) { shs = max(shs, 0.6); }
  let soft = 1.2 + lift * 12.0;
  c = c * (1.0 - (0.26 - 0.08 * lift) * u.card2.y * (1.0 - smoothstep(-soft, soft, shs)));
  if (sd < 0.0 || flap) {
    let q = l + half;
    // the log's paper, toning toward its brown as the days go
    // (a fresh card is the same paper, newer: a shade lighter than the log's old leaves)
    let base = mix(vec3(0.952, 0.922, 0.835), vec3(0.905, 0.842, 0.712), old);
    var cc = paper(q, 3u, base, 0.1 + 0.4 * old);
    // more foxing on a card left out in the sea air: spots that come with the months
    let fox = value(q * 0.45, 71u) * value(q * 0.06, 73u) * value(q * 0.013, 77u);
    let spots = smoothstep(0.30 - 0.12 * old, 0.38 - 0.12 * old, fox);
    cc = mix(cc, cc * vec3(0.80, 0.66, 0.50), spots * 0.55 * old);
    // the edges browned and grubby with handling
    let edge = 1.0 - smoothstep(0.0, (3.0 + 14.0 * old) * s, -sd);
    cc = mix(cc, cc * vec3(0.80, 0.70, 0.57), edge * (0.18 + 0.55 * old));
    // its cut edge catches the light along the top and left
    cc = cc * (1.0 - 0.07 * (1.0 - smoothstep(0.0, 0.9, -sd)));
    let uv = q / (2.0 * half);
    cc = inked(cc, card_ink, uv, 1.0 / vec2<f32>(textureDimensions(card_ink)), p);
    // the crease: folded once across to carry, opening into a valley lit on one side, rubbed along its ridge
    let crease = smoothstep(8.0, 60.0, days);
    if (crease > 0.0) {
      let n = normalize(vec2(0.16, 1.0));
      let along = value(vec2(l.x * 0.05, 0.0), 79u) * 1.5;
      let dl = dot(l, n) - half.y * 0.08 + along;
      let w = 1.1 * s;
      let ridge = exp(-dl * dl / (w * w));
      let side = smoothstep(-6.0 * s, 0.0, dl) - smoothstep(0.0, 6.0 * s, dl);
      cc = cc * (1.0 - 0.16 * crease * ridge) * (1.0 + 0.035 * crease * side);
      cc = mix(cc, cc * vec3(0.86, 0.78, 0.66), ridge * crease * old * 0.6);
    }
    if (flap) {
      // the back of the card: unprinted, a little shadowed under the fold's lip
      let fd = (k - fold) / 1.41;
      var back = paper(flap_l + half, 5u, base * 0.96, 0.4 + 0.6 * old);
      back = mix(back, back * vec3(0.82, 0.72, 0.58), (1.0 - smoothstep(0.0, 5.0 * s, box_sd(flap_l, half, wear) * -1.0)) * 0.5);
      back = back * (0.90 + 0.10 * smoothstep(0.0, 4.0 * s, fd));
      cc = back;
    } else if (dog > 0.5) {
      // the turned-down corner's shadow on the card beside it
      let l2 = l - vec2(1.0, 1.5) * s;
      let k2 = l2.x + l2.y;
      let m2 = l2 - vec2(k2 - fold);
      if (k2 > fold && m2.x + m2.y < fold && box_sd(m2, half, wear) < 0.0) { cc = cc * 0.84; }
    }
    c = mix(c, cc, u.card2.y);
  }
  return c;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * u.screen.xy;
  let ppp = u.screen.z;
  let p = px / ppp;
  let pts = u.screen.xy / ppp;
  // the page
  var c = paper(p, 0u, vec3(0.925, 0.885, 0.785), 1.0);
  // its edges darkened with handling
  let e = min(min(p.x, pts.x - p.x), min(p.y, pts.y - p.y));
  c = c * (0.86 + 0.14 * smoothstep(0.0, 28.0, e + 6.0 * value(p * 0.05, 51u)));
  c = inked(c, page_ink, i.uv, 1.0 / u.screen.xy, p);
  // the cards waiting in the barrel
  for (var k = 0; k < 6; k = k + 1) {
    let m = u.minis[k];
    if (m.w > 0.0) {
      let l = rot(p - m.xy, -m.z);
      let sd = box_sd(l, vec2(10.0, 6.5), 0.8);
      let sh = box_sd(l - vec2(1.0, 1.6), vec2(10.0, 6.5), 0.8);
      c = c * (1.0 - 0.3 * m.w * (1.0 - smoothstep(-0.5, 2.5, sh)));
      if (sd < 0.0) {
        c = mix(c, paper(l * 3.0, 7u, vec3(0.935, 0.90, 0.80), 0.3) * (0.9 + 0.1 * smoothstep(-1.5, 0.0, -sd)), m.w);
      }
    }
  }
  // the card
  if (u.card2.y > 0.0) {
    c = card_on(p, c);
  }
  c = tray(p, c);
  // the blocks: the box's first, then the one in the hand and the keeper's over them
  for (var k = 0; k < 10; k = k + 1) {
    let h = block_at(k, p);
    if (h.a < 0.0) {
      c = c * (1.0 + h.a);
    } else if (h.a > 0.0) {
      c = mix(c, h.c, h.a);
    }
  }
  return vec4(clamp(c, vec3(0.0), vec3(1.0)), 1.0);
}
