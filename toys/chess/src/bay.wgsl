// The background the cards lie on, painted once as Peter Firmin painted Smallfilms' backgrounds: washes of
// watercolour on paper, the pigment pooling dark at each wash's edge and settling in the paper's grain,
// the shapes outlined in a brown ink. In the middle the chessboard, a sheet of card with its dark squares
// washed in slate, lying on the picture and throwing its shadow; at each player's edge, the right way up
// for them, the bay at Uig: the machair's turf and its flowers, the dunes and their marram, the white
// shell sand, the sea in its two blues, the hills beyond and the sky.
//
// u.p0, u.p1.xy: the screen's pixels to the table's squares (a1's middle at 0.5, 0.5); u.p1.z: each
// margin's depth (squares); u.center: the board's shadow's offset (px).

fn fbm(q: vec2<f32>) -> f32 {
  var s = 0.0;
  var a = 0.5;
  var x = q;
  for (var i = 0; i < 4; i++) {
    s += a * noise2(x);
    x = x * 2.03 + vec2<f32>(17.0, 9.0);
    a *= 0.5;
  }
  return s;
}

fn to_board(px: vec2<f32>) -> vec2<f32> {
  return vec2<f32>(u.p0.x * px.x + u.p0.y * px.y + u.p1.x, u.p0.z * px.x + u.p0.w * px.y + u.p1.y);
}

// a wash of `c`, `d` squares inside its edge: the pigment pooled darker at the edge, settled unevenly
fn wash(c: vec3<f32>, d: f32, q: vec2<f32>) -> vec3<f32> {
  let pool = 1.0 - 0.2 * exp(-max(d, 0.0) / 0.045);
  let settle = 0.93 + 0.12 * fbm(q * 3.1) + 0.05 * noise2(q * 31.0);
  return c * pool * settle;
}

// a pen line `w` squares wide at distance `d` from it: how much ink
fn ink(d: f32, w: f32) -> f32 {
  return 1.0 - smoothstep(w * 0.5, w * 0.5 + 0.012, abs(d));
}

const INK = vec3<f32>(0.20, 0.13, 0.09);

// the bands of the bay, `v` up from the player's edge, `x` across, `top` where the board's card begins
fn dune(x: f32, top: f32, k: f32) -> f32 {
  return top * 0.2 + top * 0.07 * sin(x * 0.9 + 1.0 + k) + 0.35 * (fbm(vec2<f32>(x * 0.6, k)) - 0.5);
}
fn shore(x: f32, top: f32, k: f32) -> f32 {
  return top * 0.4 + 0.25 * sin(x * 0.45 + k) + 0.12 * (fbm(vec2<f32>(x * 1.5, 7.0 + k)) - 0.5);
}
fn hill(x: f32, top: f32, k: f32) -> f32 {
  let h = 0.5 + 0.5 * sin(x * 0.7 + 2.0 + k) * sin(x * 0.31 + k);
  return top * 0.57 + top * 0.24 * h * h + 0.3 * (fbm(vec2<f32>(x * 0.8, 3.0 + k)) - 0.5);
}
fn far_hill(x: f32, top: f32, k: f32) -> f32 {
  return top * 0.66 + top * 0.2 * (0.5 + 0.5 * sin(x * 0.45 - 1.0 + k)) + 0.3 * (fbm(vec2<f32>(x * 0.5, 11.0 + k)) - 0.5);
}

// a filled shape `d` squares inside it (negative outside), its ink edge drawn: (how much fill, how much ink)
fn shape(d: f32) -> vec2<f32> {
  return vec2<f32>(smoothstep(-0.006, 0.006, d), ink(d, 0.018));
}

fn sd_box(p: vec2<f32>, h: vec2<f32>) -> f32 {
  let q = abs(p) - h;
  return -(length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0));
}

// the things Firmin would put in: a blackhouse with its thatch on the hill, a boat with a brown sail out
// in the bay, gulls over it; `c` the picture so far
fn things(c0: vec3<f32>, x: f32, v: f32, top: f32, k: f32, hz: f32, sh: f32) -> vec3<f32> {
  var c = c0;
  // the blackhouse: low stone walls, a thatched roof rounded over them, a dark door
  let hx = select(-1.9, -1.4, k > 1.0);
  let hp = vec2<f32>(x - hx, v - (hz + 0.16));
  let wall = shape(sd_box(hp, vec2<f32>(0.32, 0.09)));
  c = mix(c, vec3<f32>(0.74, 0.72, 0.66) * (0.92 + 0.12 * noise2(hp * 30.0)), wall.x);
  let roof = shape(-(length((hp - vec2<f32>(0.0, 0.08)) / vec2<f32>(0.36, 0.13)) - 1.0) * 0.12);
  let ry = step(0.08, hp.y);
  c = mix(c, vec3<f32>(0.62, 0.50, 0.28) * (0.85 + 0.25 * noise2(hp * vec2<f32>(60.0, 8.0))), roof.x * ry);
  let door = shape(sd_box(hp - vec2<f32>(0.08, -0.03), vec2<f32>(0.035, 0.06)));
  c = mix(c, vec3<f32>(0.22, 0.16, 0.12), door.x);
  c = mix(c, INK, max(wall.y, roof.y * ry) * 0.85);
  // the boat: a dark hull, its mast and a tanned sail
  let bx = select(0.3, 0.6, k > 1.0);
  let bv = sh + (hz - sh) * 0.55;
  let bp = vec2<f32>(x - bx, v - bv);
  let hull = shape(min(sd_box(bp, vec2<f32>(0.2 - 2.0 * max(-bp.y, 0.0), 0.04)), 0.04 + bp.y));
  c = mix(c, vec3<f32>(0.25, 0.20, 0.18), hull.x);
  let sail = shape(min(min(bp.x + 0.12, bp.y - 0.03), (0.38 - bp.y) * 0.4 - bp.x * 0.5 + 0.0));
  c = mix(c, vec3<f32>(0.66, 0.34, 0.20), sail.x);
  c = mix(c, INK, max(hull.y, sail.y) * 0.8);
  // gulls: two strokes each, a wing bent at the wrist
  for (var i = 0; i < 3; i++) {
    let fi = f32(i);
    let g = vec2<f32>(x - (fi * 1.7 - 1.6 + k * 0.3), v - (top * 0.8 + 0.25 * sin(fi * 2.1 + k)));
    let w = abs(g.x);
    let arc = g.y - (w * 0.7 - w * w * 2.2) * step(w, 0.16);
    let on = step(w, 0.16);
    c = mix(c, INK, ink(arc, 0.016) * on * 0.85);
  }
  return c;
}

fn bay(x: f32, v: f32, top: f32, k: f32) -> vec3<f32> {
  let q = vec2<f32>(x, v) + vec2<f32>(k * 13.0, 0.0);
  let du = dune(x, top, k);
  let sh = shore(x, top, k);
  let hz = top * 0.53;
  let hl = max(hill(x, top, k), hz + 0.05);
  let fh = far_hill(x, top, k);
  var c: vec3<f32>;
  var line = 0.0;
  if (v < du) {
    // the machair: turf, its flowers in specks of yellow and white
    c = wash(vec3<f32>(0.47, 0.60, 0.30), du - v, q);
    c = mix(c, vec3<f32>(0.62, 0.68, 0.36), 0.4 * smoothstep(0.0, 0.5, du - v) * fbm(q * 1.7));
    let cell = floor(q * 9.0);
    let h = hash2(cell);
    let f = length(fract(q * 9.0) - 0.5);
    let fl = step(0.86, h) * (1.0 - smoothstep(0.12, 0.2, f));
    c = mix(c, select(vec3<f32>(0.96, 0.95, 0.86), vec3<f32>(0.95, 0.80, 0.25), h > 0.93), fl);
    line = ink(v - du, 0.022);
  } else if (v < sh) {
    // the shell sand, white, darker and wetter at the water's edge
    c = wash(vec3<f32>(0.95, 0.91, 0.79), min(v - du, sh - v), q);
    c = mix(c, vec3<f32>(0.82, 0.77, 0.64), smoothstep(0.25, 0.0, sh - v) * 0.7);
    // the marram grass on the dunes' crest: tufts of fine strokes leaning in the wind
    let g = v - du;
    let tuft = step(0.45, noise2(vec2<f32>(x * 2.2, k * 5.0)));
    let blade = abs(fract(x * 16.0 + g * 3.0) - 0.5);
    let grass = tuft * (1.0 - smoothstep(0.0, 0.16, g)) * (1.0 - smoothstep(0.06, 0.12, blade));
    c = mix(c, vec3<f32>(0.42, 0.50, 0.26), grass * 0.85);
    line = ink(v - du, 0.022);
  } else if (v < hz) {
    // the sea: turquoise over the sand, deep blue out in the bay, the surf at the edge
    let depth = clamp((v - sh) / max(hz - sh, 0.2), 0.0, 1.0);
    c = mix(vec3<f32>(0.42, 0.74, 0.72), vec3<f32>(0.16, 0.36, 0.55), smoothstep(0.1, 0.8, depth));
    c = wash(c, min(v - sh, hz - v), q * vec2<f32>(0.6, 2.0));
    let surf = 1.0 - smoothstep(0.03, 0.08, v - sh + 0.02 * sin(x * 7.0));
    c = mix(c, vec3<f32>(0.96, 0.97, 0.94), surf * 0.85);
    // the swell: short strokes of a darker blue
    let row = floor((v - sh) * 7.0);
    let along = fract(x * 1.6 + hash2(vec2<f32>(row, k)) * 7.0);
    let sw = step(0.45, along) * (1.0 - smoothstep(0.01, 0.025, abs(fract((v - sh) * 7.0) - 0.5) / 7.0));
    c = mix(c, vec3<f32>(0.12, 0.28, 0.45), sw * 0.5 * smoothstep(0.1, 0.4, depth));
    line = ink(v - sh, 0.014) * 0.7;
  } else if (v < hl) {
    // the near hills: heather, brown and green, darker on their shaded slopes
    let slope = hill(x + 0.05, top, k) - hill(x - 0.05, top, k);
    var hc = mix(vec3<f32>(0.56, 0.42, 0.50), vec3<f32>(0.40, 0.56, 0.32), smoothstep(0.3, 0.7, fbm(q * 0.6)));
    hc = hc * (0.95 + 1.5 * clamp(slope, -0.12, 0.12));
    c = wash(hc, min(hl - v, v - hz), q);
    line = ink(v - hz, 0.014) * 0.6;
  } else if (v < fh) {
    // the far hills, blue with distance
    c = wash(vec3<f32>(0.58, 0.62, 0.72), fh - v, q);
    line = ink(v - hl, 0.02);
  } else {
    // the sky, pale, warm low down, with clouds washed in and left to dry
    let up = clamp((v - max(fh, hl)) / max(top - fh, 0.3), 0.0, 1.0);
    c = mix(vec3<f32>(0.94, 0.90, 0.80), vec3<f32>(0.68, 0.81, 0.90), smoothstep(0.0, 0.9, up));
    let cl = smoothstep(0.55, 0.72, fbm(vec2<f32>(x * 0.5, v * 1.3) + vec2<f32>(k * 3.0, 0.0)));
    c = mix(c, vec3<f32>(0.98, 0.97, 0.94), cl * 0.85);
    c = wash(c, 1.0, q * 0.5);
    line = max(ink(v - fh, 0.014) * 0.6, ink(v - hl, 0.02));
  }
  c = mix(c, INK, line * 0.85);
  // the house sits on the near hills, the boat on the sea, the gulls in the sky
  return things(c, x, v, top, k, hz, sh);
}

// the hand's unevenness at the board's grid point (i, j), squares: where Firmin's pen met the line it
// crossed (scene.rs's `grid` draws the pen through the same points)
fn grid(i: f32, j: f32) -> vec2<f32> {
  return 0.055 * vec2<f32>(
    sin(i * 2.71 + j * 5.13 + 0.3) * cos(i * 1.37 - j * 3.91 + 0.8),
    sin(i * 4.19 - j * 2.07 + 1.9) * cos(i * 3.33 + j * 1.61 + 0.2));
}

// how far inside dark square `sq`'s piece of slate paper `b` is (squares, negative outside): each piece
// cut by hand with scissors, its corners a little off the grid's, and pasted on the board's card
fn piece(b: vec2<f32>, sq: vec2<f32>) -> f32 {
  var c: array<vec2<f32>, 4>;
  let o = array<vec2<f32>, 4>(vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0), vec2<f32>(0.0, 1.0));
  for (var k = 0; k < 4; k++) {
    let g = sq + o[k];
    let fk = f32(k);
    let cut = 0.03 * vec2<f32>(sin(sq.x * 3.7 + sq.y * 1.9 + fk * 2.3), cos(sq.x * 2.9 - sq.y * 4.3 + fk * 1.7));
    c[k] = g + grid(g.x, g.y) + cut;
  }
  var d = 1e3;
  for (var k = 0; k < 4; k++) {
    let a = c[k];
    let e = c[(k + 1) % 4] - a;
    let n = normalize(vec2<f32>(-e.y, e.x));
    d = min(d, dot(b - a, n));
  }
  return d;
}

// the board's card: the paper, its dark squares pieces of slate paper pasted on
fn board(b: vec2<f32>) -> vec3<f32> {
  let paper = vec3<f32>(0.95, 0.91, 0.81);
  var c = paper * (0.97 + 0.04 * noise2(b * 23.0));
  let home = floor(b);
  var d = -1e3;
  var sq = home;
  for (var dy = -1; dy <= 1; dy++) {
    for (var dx = -1; dx <= 1; dx++) {
      let s = home + vec2<f32>(f32(dx), f32(dy));
      if (all(s >= vec2<f32>(0.0)) && all(s < vec2<f32>(8.0)) && u32(s.x + s.y) % 2u == 0u) {
        let k = piece(b, s);
        if (k > d) {
          d = k;
          sq = s;
        }
      }
    }
  }
  // the pasted paper's shadow on the card, a hair down and right of its edge
  let sh = piece(b - vec2<f32>(0.025, -0.025), sq);
  c = c * (1.0 - 0.16 * smoothstep(-0.004, 0.004, sh) * (1.0 - smoothstep(-0.004, 0.004, d)));
  if (d > 0.0) {
    let h = hash2(sq);
    let slate = vec3<f32>(0.47, 0.54, 0.60) * (0.92 + 0.14 * h);
    c = wash(slate, d, b * 1.3 + sq);
    // the scissors' cut: the paper's edge a shade darker
    c = mix(c, slate * 0.72, 1.0 - smoothstep(0.006, 0.016, d));
  }
  return c;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let b = to_board(px);
  let m = u.p1.z;
  let edge = 0.5;
  let inside = all(abs(b - vec2<f32>(4.0)) < vec2<f32>(4.0 + edge));
  var c: vec3<f32>;
  if (inside) {
    c = board(b);
  } else {
    let white = b.y < 4.0;
    let x = select(4.0 - b.x, b.x - 4.0, white);
    let v = select(8.0 - b.y + m, b.y + m, white);
    c = bay(x, v, m - edge, select(5.0, 0.0, white));
    // the board's card lies on the picture: its shadow, soft-edged, away from the lamp
    let s = to_board(px - u.center);
    let o = abs(s - vec2<f32>(4.0)) - vec2<f32>(4.0 + edge);
    let out = length(max(o, vec2<f32>(0.0)));
    c = c * (1.0 - 0.42 * (1.0 - smoothstep(0.0, 0.12, out)));
  }
  // the paper's grain over everything
  c = c * (0.975 + 0.05 * noise2(px * 0.9));
  return vec4<f32>(c, 1.0);
}
