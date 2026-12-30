// The rostrum camera and the projector. Under the camera: the painted background (gouache on paper, the
// grove and the hills of olives behind it, `paper`) with the frame's cels (`tex`, premultiplied) laid on
// it. The camera shoots it on Dufaycolor, as Garbancito de la Mancha was shot in Barcelona and developed
// at Dufay's laboratory in London: one black-and-white emulsion behind a réseau, a mosaic of red lines
// ruled at 23° between rows of green and blue squares. The silver behind each little filter records only
// its own colour; reversed to a positive and projected back through the same mosaic, the colours add up
// again in the eye. What comes from the process, not a filter:
//   the réseau: each point of the picture is seen through one filter only, so up close it is a mosaic of
//     red, green and blue; the filters' colours overlap broadly, so every colour comes out softened, and
//     they swallow most of the lamp's light (the projector must be very bright)
//   the cels: sheets handled over and over carry faint scratches, each sheet its own (new with every
//     frame's set of cels, p1.y)
//   the film: the reversal stock's curve, its grain new every frame, a speck of dust now and then; the
//     film weaving a little in the gate, the lamp's flicker (p1.x)
// p0: x the walk along the row (m, for the background's parallax), y the frame, z pixels a point, w 1 for
// Reduce Motion (no weave, flicker or moving grain). p1: x the flicker, y the cels' seed, z the ground's
// line (px), w pixels a metre.

const RED_T: vec3<f32> = vec3<f32>(0.86, 0.20, 0.12);
const GREEN_T: vec3<f32> = vec3<f32>(0.16, 0.78, 0.26);
const BLUE_T: vec3<f32> = vec3<f32>(0.12, 0.24, 0.86);

fn sat(x: f32) -> f32 { return clamp(x, 0.0, 1.0); }

// A band of hills: its top edge at `y0` (px), rolling.
fn hill_top(x: f32, y0: f32, amp: f32, seed: f32) -> f32 {
  return y0 - amp * (0.6 * sin(x * 0.0021 + seed) + 0.4 * sin(x * 0.0053 + seed * 2.3) + 0.25 * noise2(vec2<f32>(x * 0.004, seed)));
}

// The olive trees on a hill in rows: (cell size px, how far down the hill from its top px) -> (crown,
// shadow) coverage. Rows run with the hill's contour, closer together toward its top, each row set half a
// tree along from the last (the groves are planted in a staggered grid), a tree missing here and there.
fn grove(p: vec2<f32>, top: f32, cell: f32, seed: f32) -> vec3<f32> {
  let down = p.y - top;
  if (down < cell * 0.2) { return vec3<f32>(0.0); }
  let ry = down / (cell * 0.7);
  let row = floor(ry);
  let x = p.x / cell + select(0.0, 0.5, fract(row * 0.5) > 0.25);
  let i = vec2<f32>(floor(x), row);
  if (hash2(i + seed + 9.0) < 0.07) { return vec3<f32>(0.0); }
  let f = vec2<f32>(fract(x), fract(ry)) - vec2<f32>(0.5, 0.45);
  let j = (vec2<f32>(hash2(i + seed), hash2(i + seed + 7.0)) - 0.5) * 0.16;
  // a crown: two dabs of a round brush, side by side and a little apart, each an uneven round a little
  // wider than tall (no two alike, never a regular star), its edge ragged where the bristles ran dry;
  // the sunny upper left dabbed again in a lighter green
  let q = (f - j) * vec2<f32>(1.0, 1.25);
  let h = hash2(i + seed + 5.0);
  let a = atan2(q.y, q.x);
  let lump = 0.03 * sin(a * 2.0 + h * 6.28) + 0.025 * sin(a * 3.0 + hash2(i + 1.7) * 6.28) + 0.06 * (noise2(p / (cell * 0.2)) - 0.5);
  let r = 0.24 + 0.05 * hash2(i + seed + 3.0) + lump;
  let d2 = vec2<f32>((h - 0.5) * 0.3, -0.05 - 0.05 * h);
  let r2 = r * (0.6 + 0.2 * hash2(i + seed + 8.0));
  let crown = max(sat((r - length(q)) * cell * 0.9), sat((r2 - length(q - d2)) * cell * 0.9));
  let lq = q + vec2<f32>(0.08, 0.09);
  let lit = sat((r * 0.62 - length(lq)) * cell * 0.9);
  // its shadow on the earth, down and to the right of it
  let sq = (f - j - vec2<f32>(0.1, 0.16)) * vec2<f32>(0.9, 1.9);
  let shadow = sat((0.3 - length(sq)) * cell * 0.4);
  return vec3<f32>(crown, shadow, lit);
}

// The painted background: a winter morning over the Sierra Mágina, hills of olive groves in rows on
// ochre earth, the near ground ploughed between the trees.
fn paper(px: vec2<f32>) -> vec3<f32> {
  let size = u.size;
  let walk = u.p0.x * u.p1.w;
  let ground = u.p1.z;
  let y = px.y;
  // the horizon's heights are set from the tree's foot (the grove's ground line)
  let gy = ground / size.y;
  // brush and paper: the gouache lies a little unevenly, in horizontal strokes
  let brush = (noise2(vec2<f32>(px.x * 0.004, px.y * 0.05)) - 0.5) * 0.05 + (noise2(px * 0.03) - 0.5) * 0.025;
  let sky_t = sat(y / (size.y * (gy - 0.18)));
  var col = mix(vec3<f32>(0.50, 0.66, 0.88), vec3<f32>(0.97, 0.88, 0.72), sky_t * sky_t);
  // a few long winter clouds
  let cl = noise2(vec2<f32>((px.x + walk * 0.05) * 0.0025, y * 0.012)) * sat(1.0 - y / (size.y * (gy - 0.3)));
  col = mix(col, vec3<f32>(0.97, 0.95, 0.9), sat((cl - 0.55) * 4.0) * 0.7);
  // the sierra, far and blue
  let sx = px.x + walk * 0.08;
  let sierra = size.y * (gy - 0.265) - size.y * 0.035 * (noise2(vec2<f32>(sx * 0.003, 1.0)) * 0.7 + noise2(vec2<f32>(sx * 0.011, 2.0)) * 0.3);
  if (y > sierra) {
    col = mix(vec3<f32>(0.56, 0.62, 0.72), vec3<f32>(0.66, 0.68, 0.72), sat((y - sierra) / (size.y * 0.04)));
  }
  // three bands of hills, far to near, each its own groves
  let tops = array<f32, 3>(gy - 0.23, gy - 0.17, gy - 0.095);
  let par = array<f32, 3>(0.16, 0.3, 0.5);
  let cell = array<f32, 3>(0.022, 0.038, 0.066);
  let earth = array<vec3<f32>, 3>(vec3<f32>(0.80, 0.70, 0.55), vec3<f32>(0.82, 0.66, 0.46), vec3<f32>(0.80, 0.60, 0.40));
  let haze = array<f32, 3>(0.45, 0.25, 0.08);
  for (var k = 0; k < 3; k = k + 1) {
    let hx = px.x + walk * par[k];
    let top = hill_top(hx, size.y * tops[k], size.y * 0.03, f32(k) * 1.7 + 0.5);
    if (y > top) {
      let c = size.x * cell[k];
      let gt = grove(vec2<f32>(hx, y), top, c, f32(k) * 11.0);
      // the crowns lit from the upper left, silvery there
      let tree = mix(vec3<f32>(0.24, 0.31, 0.19), vec3<f32>(0.45, 0.52, 0.36), gt.z);
      var e = mix(earth[k], earth[k] * 0.72, gt.y * 0.7);
      e = mix(e, tree, gt.x);
      col = mix(e, vec3<f32>(0.78, 0.80, 0.82), haze[k]);
    }
  }
  // the grove's own ground: red-ochre earth, ploughed in furrows across
  let gtop = ground - u.p1.w * 0.55;
  if (y > gtop) {
    let gx = px.x + walk * u.p1.w / max(u.p1.w, 1.0);
    let depth = (y - gtop) / max(size.y - gtop, 1.0);
    let fur = sin((y - gtop) * (0.06 / (0.3 + depth))) * 0.5 + 0.5;
    var g = mix(vec3<f32>(0.76, 0.52, 0.30), vec3<f32>(0.66, 0.43, 0.25), fur * 0.35);
    g = g * (1.0 - 0.1 * noise2(vec2<f32>(gx * 0.02, y * 0.04)));
    col = mix(col, g, sat((y - gtop) / (u.p1.w * 0.12)));
    // the cart track along the row, where the cart waits for the crates (cart.rs: its wheels touch
    // 2.45 + 0.12 + 0.84 m below the tree's foot): two ruts, packed paler between them
    let m = u.p1.w;
    let my = ground + 3.41 * m;
    let wob = sin(gx * 0.004) * m * 0.04;
    let rut = sat(1.0 - abs(y - (my - 0.55 * m) - wob) / (0.07 * m)) + sat(1.0 - abs(y - (my + 0.02 * m) - wob) / (0.09 * m));
    let packed = sat(1.0 - abs(y - (my - 0.27 * m) - wob) / (0.4 * m));
    col = mix(col, col * 1.08 + vec3<f32>(0.03), packed * 0.5);
    col = mix(col, col * 0.72, rut * 0.8);
    // stones and dry tufts in the near earth
    let cellp = vec2<f32>(gx, y) / (0.45 * m);
    let ci = floor(cellp);
    let cf = fract(cellp) - 0.5;
    let hk = hash2(ci + vec2<f32>(3.1, 9.7));
    if (y > ground + 1.1 * m && abs(y - my + 0.27 * m) > 0.55 * m && hk > 0.72) {
      let off = (hash2(ci + 2.7) - 0.5) * 0.5;
      let blade = sat(1.0 - abs(fract((cf.x - off) * 5.0) - 0.5) * 6.0) * sat(0.25 - abs(cf.x - off)) * 6.0 * sat(-cf.y * 4.0 + 0.6) * sat(cf.y + 0.45);
      col = mix(col, vec3<f32>(0.62, 0.58, 0.34), sat(blade));
    }
  }
  return col * (1.0 + brush);
}

// The réseau at `px`: which filter covers it (0 red line, 1 green square, 2 blue square).
fn element(px: vec2<f32>, ppp: f32) -> i32 {
  // ruled at 23°, about 3 px a line on a phone's screen (19 to 25 lines a millimetre, enlarged)
  let a = 0.4014;
  let ca = cos(a);
  let sa = sin(a);
  let p = vec2<f32>(ca * px.x + sa * px.y, -sa * px.x + ca * px.y) / (1.05 * ppp);
  // a thinner red line, then a row of squares
  let row = fract(p.y * 0.5);
  if (row < 0.36) { return 0; }
  if (fract(p.x * 0.5) < 0.5) { return 1; }
  return 2;
}

fn filter_t(e: i32) -> vec3<f32> {
  if (e == 0) { return RED_T; }
  if (e == 1) { return GREEN_T; }
  return BLUE_T;
}

// The reversal stock's curve: exposure to the positive's transmission.
fn stock(x: f32) -> f32 {
  let s = sat(x);
  return mix(s, s * s * (3.0 - 2.0 * s), 0.6);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p0.z, 1.0);
  let e = u.p0.y;
  let still = u.p0.w;
  let weave = (vec2<f32>(hash2(vec2<f32>(e, 1.7)), hash2(vec2<f32>(e, 5.3))) - 0.5) * 0.8 * ppp * (1.0 - still);
  let q = px + weave;
  let cel = textureSample(tex, samp, q / size);
  var scene = paper(q) * (1.0 - cel.a) + cel.rgb;

  // the cels' faint scratches, new with each set of cels
  let sd = u.p1.y;
  let sq = vec2<f32>(q.x * 0.9 + q.y * 0.2, q.y) / ppp;
  let lane = floor(sq.y * 0.7 + noise2(vec2<f32>(sq.x * 0.004, sd)) * 6.0);
  let mark = hash2(vec2<f32>(lane, sd));
  let len = noise2(vec2<f32>(sq.x * 0.01 + mark * 50.0, lane));
  let scratch = select(0.0, 1.0, mark > 0.985) * sat((len - 0.6) * 5.0);
  scene = scene + vec3<f32>(0.06) * scratch * (1.0 - still);

  // the camera: the emulsion behind this point's filter records only its share of the light
  let el = element(q, ppp);
  let ft = filter_t(el);
  let lamp = u.p1.x;
  let grain_cell = floor(px / (1.2 * ppp));
  let gr = (hash2(grain_cell + vec2<f32>(e * 3.17, e * 1.31)) + hash2(grain_cell * 1.9 + vec2<f32>(e, 2.0)) - 1.0) * (1.0 - 0.7 * still);
  let expo = dot(scene, ft) / (ft.x + ft.y + ft.z) * 1.02;
  let tr = stock(expo + gr * 0.035);
  // ...and the projector shines back through the same filter. Seen from a seat, a point's neighbours
  // through the other two filters mix with it: a share of the mosaic, the rest merged
  let mosaic = tr * ft / vec3<f32>(1.14, 1.22, 1.24) * 2.9;
  let r = stock(dot(scene, RED_T) / 1.18 + gr * 0.03);
  let g = stock(dot(scene, GREEN_T) / 1.20 + gr * 0.03);
  let b = stock(dot(scene, BLUE_T) / 1.22 + gr * 0.03);
  let merged = (r * RED_T + g * GREEN_T + b * BLUE_T) / vec3<f32>(1.14, 1.22, 1.24);
  var col = mix(merged, mosaic, 0.16) * lamp;

  // dust on the film: a dark speck in some frames
  let h = hash2(vec2<f32>(e * 0.37, 4.1));
  let at = vec2<f32>(hash2(vec2<f32>(e, 2.0)), hash2(vec2<f32>(4.0, e))) * size;
  let d = length(px - at) / ((1.0 + 2.5 * hash2(vec2<f32>(e, 7.0))) * ppp);
  col = mix(col, col * 0.3, select(0.0, 1.0, h > 0.86) * sat(1.5 - d) * (1.0 - still));

  // the projector's lamp, warm, falling off at the corners
  let uv = px / size;
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.7)) * 1.25;
  col = col * (1.0 - 0.3 * vig * vig * vig) * vec3<f32>(1.0, 0.97, 0.92);
  return vec4<f32>(col, 1.0);
}
