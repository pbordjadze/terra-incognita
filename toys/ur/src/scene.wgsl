// The table, as one picture a pixel at a time, all of it lit by one low light from the table's left:
// the ground of dry clay, each player's strip of wet clay with their seal's frieze rolled into it and the
// seal itself lying at its end, the board of shell, lapis and red limestone, the pieces of shell and
// shale, and the four tetrahedral dice. Heights make the light: the board's from its texture's alpha, the
// frieze's from the seal's carved map (raised in the clay where the stone was cut), the pieces' and dice's
// from their shapes. Everything is in the table's frame, points (layout.rs); the uniforms are packed as
// lib.rs's `Uniforms` writes them.

struct U { v: array<vec4<f32>, 64> };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

const ATLAS: vec2<f32> = vec2<f32>(800.0, 896.0);
const BOARD_PX: vec2<f32> = vec2<f32>(800.0, 320.0);
const FRAME_FRAC: f32 = 0.16666667; // the frame's width, in squares (16 of 96 pixels)
const SEAL_Y: array<f32, 2> = array<f32, 2>(320.0, 608.0);
const SEAL_PX: vec2<f32> = vec2<f32>(512.0, 288.0);
const PIECES: u32 = 14u;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}
fn sq(x: f32) -> f32 { return x * x; }

// the uniforms by name
fn ppp() -> f32 { return u.v[0].z; }
fn now() -> f32 { return u.v[0].w; }
fn side() -> f32 { return u.v[2].z; }      // a square's side, points
fn across() -> f32 { return u.v[2].w; }
fn deep() -> f32 { return u.v[3].x; }
fn mid() -> vec2<f32> { return u.v[3].yz; }
fn band() -> vec4<f32> { return u.v[4]; }  // u0, v0, u1, v1 in a player's own frame
fn offset(p: u32) -> f32 { return u.v[5][p]; } // how far each frieze has been rolled on (points)
fn circ() -> f32 { return u.v[5].z; }      // the seals' circumference (points)
fn light() -> vec3<f32> { return normalize(vec3<f32>(-0.62, 0.30, 0.72)); }

// a player's own frame from the table's, and a direction back
fn own(p: u32, q: vec2<f32>) -> vec2<f32> {
  if (p == 0u) { return q; }
  return vec2<f32>(across(), deep()) - q;
}
fn own_dir(p: u32, d: vec2<f32>) -> vec2<f32> {
  if (p == 0u) { return d; }
  return -d;
}

fn lit(albedo: vec3<f32>, n: vec3<f32>, shine: f32, glossy: f32) -> vec3<f32> {
  let l = light();
  let diff = max(dot(n, l), 0.0);
  let h = normalize(l + vec3<f32>(0.0, 0.0, 1.0));
  let spec = pow(max(dot(n, h), 0.0), glossy) * shine;
  return albedo * (0.38 + 0.78 * diff) + vec3<f32>(spec);
}

// ---- the ground: dry clay, mottled, finely grained
fn ground(q: vec2<f32>) -> vec3<f32> {
  let big = noise2(q * 0.018) * 0.6 + noise2(q * 0.05) * 0.4;
  let fine = noise2(q * 0.9);
  let e = 0.6;
  let hx = noise2((q + vec2(e, 0.0)) * 0.35) - noise2((q - vec2(e, 0.0)) * 0.35);
  let hy = noise2((q + vec2(0.0, e)) * 0.35) - noise2((q - vec2(0.0, e)) * 0.35);
  let n = normalize(vec3<f32>(-hx * 0.5, -hy * 0.5, 1.0));
  let albedo = vec3<f32>(0.70, 0.57, 0.41) * (0.86 + 0.18 * big) * (0.96 + 0.06 * fine);
  return lit(albedo, n, 0.02, 8.0);
}

// ---- the board
fn board_rect() -> vec4<f32> {
  let s = side();
  let f = s * FRAME_FRAC;
  let m = mid();
  return vec4<f32>(m.x - 4.0 * s - f, m.y - 1.5 * s - f, 8.0 * s + 2.0 * f, 3.0 * s + 2.0 * f);
}
fn board_texel(q: vec2<f32>) -> vec2<f32> {
  let r = board_rect();
  return (q - r.xy) / r.zw * BOARD_PX;
}
fn board_at(t: vec2<f32>) -> vec4<f32> {
  if (t.x < 0.0 || t.y < 0.0 || t.x > BOARD_PX.x || t.y > BOARD_PX.y) { return vec4<f32>(0.0); }
  return textureSampleLevel(atlas, samp, t / ATLAS, 0.0);
}
// the board's surface over the table: colour and how high (0 off it)
fn board(q: vec2<f32>) -> vec4<f32> {
  let t = board_texel(q);
  let c = board_at(t);
  if (c.a < 0.004) { return vec4<f32>(0.0); }
  let hx = board_at(t + vec2(1.0, 0.0)).a - board_at(t - vec2(1.0, 0.0)).a;
  let hy = board_at(t + vec2(0.0, 1.0)).a - board_at(t - vec2(0.0, 1.0)).a;
  let n = normalize(vec3<f32>(-hx * 3.0, -hy * 3.0, 1.0));
  // lapis and bitumen polished, shell a soft sheen
  let blue = step(c.b, 0.7) * step(c.r * 2.2, c.b);
  let dark = step(c.r + c.g + c.b, 0.3);
  let shine = 0.10 + 0.35 * blue + 0.45 * dark;
  return vec4<f32>(lit(c.rgb, n, shine, 30.0 + 40.0 * dark), 1.0);
}

// ---- a seal's carved map: how deep at a point round it (0 to 1) and along it (0 to 1)
fn seal_depth(p: u32, around: f32, along: f32) -> f32 {
  let x = fract(around) * SEAL_PX.x;
  // the figures stand with their heads away from the player whose strip it is
  let y = (1.0 - clamp(along, 0.0, 1.0)) * SEAL_PX.y;
  return textureSampleLevel(atlas, samp, (vec2<f32>(x, SEAL_Y[p] + y) + 0.5) / ATLAS, 0.0).r;
}

// the strip of wet clay along a player's edge, rolled with their seal: colour, or none
fn frieze(p: u32, q: vec2<f32>) -> vec4<f32> {
  let l = own(p, q);
  let b = band();
  let s = side();
  // the slab's edge, pressed out by hand, a little uneven
  let wob = (noise2(l * 0.09 + f32(p) * 31.0) - 0.5) * s * 0.16;
  let inset = min(min(l.x - b.x, b.z - l.x), min(l.y - b.y, b.w - l.y)) + wob;
  if (inset < 0.0) { return vec4<f32>(0.0); }
  let r = circ() / 6.2831853;
  let contact = b.x + s * 0.25 + r;
  let along = (l.y - b.y) / (b.w - b.y);
  var h = 0.0; var hx = 0.0; var hy = 0.0;
  let relief = s * 0.11;
  if (l.x > contact) {
    // rolled: the clay pushed up into every cut of the seal
    let a = (l.x - contact - offset(p)) / circ();
    let du = 1.0 / SEAL_PX.x; let dv = 1.0 / SEAL_PX.y;
    h = seal_depth(p, a, along);
    hx = (seal_depth(p, a + du, along) - seal_depth(p, a - du, along)) * relief / (2.0 * circ() * du);
    hy = (seal_depth(p, a, along + dv) - seal_depth(p, a, along - dv)) * relief / (2.0 * (b.w - b.y) * dv);
  }
  // the rounded edge of the slab, and the finger's smoothing elsewhere
  let edge = clamp(inset / (s * 0.18), 0.0, 1.0);
  let g = own_dir(p, vec2<f32>(hx, hy));
  var n = normalize(vec3<f32>(-g.x, -g.y, 1.0));
  let slope = (1.0 - edge) * 0.9;
  let dl = l.x - b.x; let dr = b.z - l.x; let db = l.y - b.y; let dt = b.w - l.y;
  var tw = vec2<f32>(-1.0, 0.0);
  let least = min(min(dl, dr), min(db, dt));
  if (dr == least) { tw = vec2<f32>(1.0, 0.0); } else if (db == least) { tw = vec2<f32>(0.0, -1.0); } else if (dt == least) { tw = vec2<f32>(0.0, 1.0); }
  let toward = own_dir(p, tw);
  n = normalize(n + vec3<f32>(toward * slope, 0.0));
  let wet = 0.75 + 0.25 * noise2(l * 0.2);
  let albedo = vec3<f32>(0.50, 0.40, 0.30) * (0.92 + 0.1 * noise2(l * 0.6)) * (1.0 - 0.10 * h);
  let c = lit(albedo, n, 0.16 * wet, 22.0);
  return vec4<f32>(c, smoothstep(0.0, 0.8, inset));
}

// the seal lying at its strip's end: a cylinder of lapis (player 0) or dark chlorite (player 1), its
// carving showing as it turns; colour and coverage
fn seal(p: u32, q: vec2<f32>) -> vec4<f32> {
  let l = own(p, q);
  let b = band();
  let s = side();
  let r = circ() / 6.2831853;
  let cx = b.x + s * 0.25 + r;
  let x = (l.x - cx) / r;
  let y0 = b.y - s * 0.1; let y1 = b.w + s * 0.1;
  if (abs(x) >= 1.0 || l.y < y0 || l.y > y1) { return vec4<f32>(0.0); }
  let theta = asin(clamp(x, -1.0, 1.0));
  // the part of the surface facing up: the stone turned on by as much as the frieze has rolled
  let around = offset(p) / circ() + 0.5 + theta / 6.2831853;
  let along = (l.y - b.y) / (b.w - b.y);
  let d = seal_depth(p, -around, along);
  let ends = smoothstep(0.0, s * 0.06, min(l.y - y0, y1 - l.y));
  let dir = own_dir(p, vec2<f32>(x, 0.0));
  let n = normalize(vec3<f32>(dir * 1.0, sqrt(max(1.0 - x * x, 0.0)) + 0.05));
  var stone = vec3<f32>(0.11, 0.2, 0.52);
  if (p == 1u) { stone = vec3<f32>(0.16, 0.17, 0.15); }
  let fleck = step(0.985, hash2(floor(l * 2.0)));
  stone = mix(stone, vec3<f32>(0.75, 0.62, 0.3), fleck * select(0.0, 1.0, p == 0u));
  // a cut is rough and holds the dust: duller, darker
  let albedo = stone * (1.0 - 0.45 * d) + vec3<f32>(0.06) * d;
  let c = lit(albedo, n, 0.5 * (1.0 - d), 40.0);
  return vec4<f32>(c, ends);
}

// ---- the pieces
fn piece_shade(i: u32, q: vec2<f32>) -> vec4<f32> {
  let a = u.v[8u + i];
  let b = u.v[22u + i];
  let s = side();
  let lift = a.z;
  let rad = s * 0.4 * (1.0 + lift / (s * 6.0));
  let d = q - a.xy;
  let dist = length(d);
  if (dist >= rad || b.w < 0.01) { return vec4<f32>(0.0); }
  let rim = s * 0.07;
  let e = clamp((rad - dist) / rim, 0.0, 1.0);
  let out_dir = d / max(dist, 1e-4);
  var n = normalize(vec3<f32>(out_dir * (1.0 - e) * 1.4, 1.0));
  // five dots in a quincunx, as on the cemetery's pieces
  var dot5 = 0.0;
  for (var k = 0; k < 5; k = k + 1) {
    var o = vec2<f32>(0.0);
    if (k == 1) { o = vec2(1.0, 1.0); } else if (k == 2) { o = vec2(-1.0, 1.0); }
    else if (k == 3) { o = vec2(1.0, -1.0); } else if (k == 4) { o = vec2(-1.0, -1.0); }
    let c = a.xy + o * rad * 0.36;
    dot5 = max(dot5, 1.0 - smoothstep(rad * 0.1, rad * 0.14, length(q - c)));
  }
  var albedo: vec3<f32>; var spot: vec3<f32>;
  if (a.w < 0.5) {
    albedo = vec3<f32>(0.90, 0.86, 0.75) * (0.95 + 0.05 * noise2(q * 0.5));
    spot = vec3<f32>(0.12, 0.2, 0.5);
  } else {
    albedo = vec3<f32>(0.13, 0.12, 0.11) * (0.9 + 0.2 * noise2(q * 0.4));
    spot = vec3<f32>(0.88, 0.84, 0.74);
  }
  albedo = mix(albedo, spot, dot5);
  var c = lit(albedo, n, 0.22, 26.0);
  // a piece that may move glows faintly at its rim, as polished shell catches the light
  c = c + vec3<f32>(0.9, 0.7, 0.35) * b.x * (1.0 - e) * 0.5;
  return vec4<f32>(c, smoothstep(0.0, 1.0, (rad - dist) * ppp()) * b.w);
}
fn piece_shadow(i: u32, q: vec2<f32>) -> f32 {
  let a = u.v[8u + i];
  let b = u.v[22u + i];
  let s = side();
  let l = light();
  let up = a.z + s * 0.12;
  let c = a.xy - l.xy / l.z * up;
  let rad = s * 0.4 * (1.0 + a.z / (s * 6.0));
  let soft = s * 0.04 + up * 0.15;
  return (1.0 - smoothstep(rad - soft, rad + soft, length(q - c))) * 0.45 * b.w / (1.0 + a.z / (s * 3.0));
}

// ---- the dice: four corners each, (u, v, height, inlaid)
fn corner(d: u32, k: u32) -> vec4<f32> { return u.v[36u + d * 4u + k]; }
fn tri(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, c: vec2<f32>) -> f32 {
  let e0 = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
  let e1 = (c.x - b.x) * (p.y - b.y) - (c.y - b.y) * (p.x - b.x);
  let e2 = (a.x - c.x) * (p.y - c.y) - (a.y - c.y) * (p.x - c.x);
  let all_pos = e0 >= 0.0 && e1 >= 0.0 && e2 >= 0.0;
  let all_neg = e0 <= 0.0 && e1 <= 0.0 && e2 <= 0.0;
  return select(0.0, 1.0, all_pos || all_neg);
}
fn die(d: u32, q: vec2<f32>) -> vec4<f32> {
  var out = vec4<f32>(0.0);
  var best = -1.0;
  for (var f = 0u; f < 4u; f = f + 1u) {
    let i0 = (f + 1u) % 4u; let i1 = (f + 2u) % 4u; let i2 = (f + 3u) % 4u;
    let a = corner(d, i0).xyz; let b = corner(d, i1).xyz; let c = corner(d, i2).xyz;
    let opp = corner(d, f).xyz;
    var n = normalize(cross(b - a, c - a));
    if (dot(n, a - opp) < 0.0) { n = -n; }
    if (n.z <= 0.0) { continue; }
    if (tri(q, a.xy, b.xy, c.xy) < 0.5) { continue; }
    // (faces facing up don't overlap; the highest wins a seam)
    let zz = (a.z + b.z + c.z);
    if (zz < best) { continue; }
    best = zz;
    let albedo = vec3<f32>(0.20, 0.27, 0.50) * (0.9 + 0.2 * noise2(q * 0.8 + f32(d) * 7.0));
    var col = lit(albedo, n, 0.35, 30.0);
    out = vec4<f32>(col, 1.0);
  }
  if (out.a > 0.0) {
    // the inlaid points of the two marked corners, where they are raised
    for (var k = 0u; k < 2u; k = k + 1u) {
      let c = corner(d, k);
      let top = max(max(corner(d, 0u).z, corner(d, 1u).z), max(corner(d, 2u).z, corner(d, 3u).z));
      if (c.z < top * 0.55) { continue; }
      let r = side() * 0.075;
      let w = 1.0 - smoothstep(r * 0.7, r, length(q - c.xy));
      out = vec4<f32>(mix(out.rgb, vec3<f32>(0.97, 0.95, 0.88), w), 1.0);
    }
  }
  return out;
}
fn die_shadow(d: u32, q: vec2<f32>) -> f32 {
  let l = light();
  var cs: array<vec2<f32>, 4>;
  var low = 1e9;
  for (var k = 0u; k < 4u; k = k + 1u) {
    let c = corner(d, k);
    cs[k] = c.xy - l.xy / l.z * c.z;
    low = min(low, c.z);
  }
  var inside = 0.0;
  for (var f = 0u; f < 4u; f = f + 1u) {
    inside = max(inside, tri(q, cs[(f + 1u) % 4u], cs[(f + 2u) % 4u], cs[(f + 3u) % 4u]));
  }
  return inside * 0.5 / (1.0 + low / (side() * 1.5));
}

// ---- the marks where a lifted piece may go: a ring of eight drilled pits in red ochre
fn marks(q: vec2<f32>) -> vec4<f32> {
  var a = 0.0;
  for (var k = 0u; k < 8u; k = k + 1u) {
    let m = u.v[52u + k];
    if (m.z <= 0.0) { continue; }
    let d = q - m.xy;
    let r = side() * 0.3;
    if (length(d) > r * 1.5) { continue; }
    let step_a = 6.2831853 / 8.0;
    let turn = now() * 0.4;
    let idx = round((atan2(d.y, d.x) - turn) / step_a);
    let ang = idx * step_a + turn;
    let pit = m.xy + vec2<f32>(cos(ang), sin(ang)) * r;
    let w = 1.0 - smoothstep(side() * 0.035, side() * 0.06, length(q - pit));
    a = max(a, w * m.z);
  }
  return vec4<f32>(vec3<f32>(0.5, 0.14, 0.07), a * 0.9);
}

// ---- the token by a side the toy plays: a clay ball pressed with one, two or three drill pits
fn token(k: u32, q: vec2<f32>) -> vec4<f32> {
  let t = u.v[60u + k];
  if (t.w <= 0.0) { return vec4<f32>(0.0); }
  let r = side() * 0.42;
  let d = q - t.xy;
  let dist = length(d);
  if (dist > r) { return vec4<f32>(0.0); }
  let z = sqrt(max(1.0 - sq(dist / r), 0.0));
  var h = vec2<f32>(0.0);
  let lvl = i32(t.z + 0.5);
  var pit = 0.0;
  for (var j = 0; j < 3; j = j + 1) {
    if (j >= lvl) { continue; }
    let ang = f32(j) * 2.094 + 1.571 + select(0.0, 3.1416, k == 1u);
    var c = t.xy + vec2<f32>(cos(ang), sin(ang)) * r * 0.42;
    if (lvl == 1) { c = t.xy; }
    let e = length(q - c) / (r * 0.24);
    if (e < 1.0) { pit = max(pit, sqrt(1.0 - e * e)); h = h + (q - c) / (r * 0.24) * 0.9; }
  }
  let n = normalize(vec3<f32>(d / r + h, z + 0.1));
  let albedo = vec3<f32>(0.62, 0.48, 0.34) * (1.0 - 0.35 * pit);
  return vec4<f32>(lit(albedo, n, 0.05, 10.0), smoothstep(r, r - 1.0, dist) * t.w);
}

fn over(dst: vec3<f32>, src: vec4<f32>) -> vec3<f32> { return mix(dst, src.rgb, clamp(src.a, 0.0, 1.0)); }

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * u.v[0].xy;
  let pt = px / ppp();
  let m = u.v[1];
  let q = vec2<f32>(m.x * pt.x + m.y * pt.y, m.z * pt.x + m.w * pt.y) + u.v[2].xy;
  var c = ground(q);
  // the board's shadow on the ground (the board stands a little proud of it)
  let l = light();
  let hb = side() * 0.22;
  let bs = board_at(board_texel(q + l.xy / l.z * hb)).a;
  let on_board = board(q);
  c = c * (1.0 - 0.38 * step(0.004, bs) * (1.0 - on_board.a));
  for (var p = 0u; p < 2u; p = p + 1u) {
    c = over(c, frieze(p, q));
  }
  c = over(c, on_board);
  c = over(c, marks(q));
  // shadows of what stands on the table
  var shade = 0.0;
  for (var k = 0u; k < PIECES; k = k + 1u) { shade = max(shade, piece_shadow(k, q)); }
  for (var d = 0u; d < 4u; d = d + 1u) { shade = max(shade, die_shadow(d, q)); }
  for (var p = 0u; p < 2u; p = p + 1u) {
    // the seal's shadow, a long one beside it
    let lq = own(p, q - l.xy / l.z * side() * 0.35);
    let b = band();
    let r = circ() / 6.2831853;
    let cx = b.x + side() * 0.25 + r;
    // soft at its sides, as a round thing's shadow is
    let across_c = 1.0 - smoothstep(r * 0.55, r * 1.05, abs(lq.x - cx));
    let along_c = smoothstep(b.y - side() * 0.15, b.y + side() * 0.05, lq.y) * (1.0 - smoothstep(b.w - side() * 0.05, b.w + side() * 0.15, lq.y));
    shade = max(shade, 0.36 * across_c * along_c);
  }
  c = c * (1.0 - shade);
  for (var p = 0u; p < 2u; p = p + 1u) { c = over(c, seal(p, q)); }
  for (var k = 0u; k < 2u; k = k + 1u) { c = over(c, token(k, q)); }
  // pieces, the lifted ones last (their order is set on the CPU: lowest first)
  for (var k = 0u; k < PIECES; k = k + 1u) { c = over(c, piece_shade(k, q)); }
  for (var d = 0u; d < 4u; d = d + 1u) { c = over(c, die(d, q)); }
  // the room's light falls off a little toward the table's ends
  let edge = abs(q.y / deep() - 0.5) * 2.0;
  c = c * (1.0 - 0.12 * sq(edge));
  return vec4<f32>(c, 1.0);
}
