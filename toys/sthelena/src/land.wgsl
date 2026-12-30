// St Helena's leeward coast as the cloth shows it, seen from James Bay looking south, east at the left:
// the Barn, Flagstaff, Sugarloaf, Rupert's Valley and its lines, Munden's Hill with Munden's battery at
// the bay's east point, James Valley with Jamestown in it, Ladder Hill with Jacob's Ladder up its face and
// the fort on top, High Knoll's fort behind, then the cliffs running west past Breakneck and Lemon
// Valleys to Egg Island. Heights are in cloth heights above the horizon; x runs along the cloth (0 to 1.7).
const HZ: f32 = 0.42;

fn bump(x: f32, c: f32, w: f32) -> f32 {
  let d = (x - c) / w;
  return exp(-d * d);
}
fn plateau(x: f32, a: f32, b: f32, e: f32) -> f32 {
  return ss(a - e, a, x) * (1.0 - ss(b, b + e, x));
}
fn seg_d(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
  let ab = b - a;
  let t = clamp(dot(p - a, ab) / dot(ab, ab), 0.0, 1.0);
  return length(p - (a + ab * t));
}
// The near cliffs and hills.
fn main_h(x: f32) -> f32 {
  let barn = 0.25 * plateau(x, -0.3, 0.17, 0.05) + 0.012 * sin(x * 41.0) * plateau(x, -0.3, 0.14, 0.04);
  // Flagstaff's broad rounded hill; Sugarloaf's steep thin pinnacle with a shoulder on its seaward side
  let fu = (x - 0.285) / 0.135;
  let flag = 0.185 * pow(max(1.0 - fu * fu, 0.0), 0.42) + 0.008 * sin(x * 70.0) * step(abs(fu), 1.0);
  let su = abs(x - 0.435) / 0.07;
  let sugar = 0.225 * pow(max(1.0 - su, 0.0), 1.7) + 0.06 * bump(x, 0.46, 0.03);
  let munden = (0.12 + 0.018 * sin(x * 23.0)) * plateau(x, 0.55, 0.84, 0.05);
  let ladder = (0.2 + 0.004 * sin(x * 60.0)) * plateau(x, 0.985, 1.24, 0.012);
  let west = (0.17 - 0.13 * max(x - 1.3, 0.0)) * plateau(x, 1.2, 1.9, 0.06);
  var h = max(max(max(barn, flag), max(sugar, munden)), max(ladder, west));
  h = max(h, 0.05 + 0.02 * noise2(vec2<f32>(x * 9.0, 0.5)));
  // Rupert's Valley; James Valley with its steep west wall (Ladder Hill); Breakneck and Lemon Valleys
  h = min(h, 0.012 + abs(x - 0.525) * 2.2);
  let jv = select((0.95 - x) * 1.3, (x - 0.95) * 3.6, x > 0.95);
  h = min(h, 0.004 + max(jv, 0.0));
  h = min(h, 0.03 + abs(x - 1.36) * 2.6);
  h = min(h, 0.01 + abs(x - 1.53) * 1.9);
  return h;
}
// What shows inside the valleys and over the cliffs: the valleys' heads climbing inland, and High Knoll.
fn back_h(x: f32) -> f32 {
  let james = (0.1 + 0.05 * ss(0.88, 1.0, x)) * plateau(x, 0.86, 1.0, 0.05);
  let rupert = 0.09 * plateau(x, 0.49, 0.56, 0.03);
  let knoll = 0.245 * bump(x, 1.12, 0.2);
  let lemon = 0.1 * plateau(x, 1.5, 1.56, 0.03);
  return max(max(james, rupert), max(knoll, lemon));
}
// The green central peaks (Diana's Peak's ridge) in the haze.
fn far_h(x: f32) -> f32 {
  return 0.17 + 0.065 * bump(x, 0.78, 0.22) + 0.045 * bump(x, 0.3, 0.12) + 0.02 * noise2(vec2<f32>(x * 6.0, 3.0));
}

// One loosely painted house of the town: (colour, coverage).
fn house(p: vec2<f32>) -> vec4<f32> {
  let cell = vec2<f32>(0.0105, 0.0078);
  let row = floor(p.y / cell.y);
  let q = vec2<f32>(p.x / cell.x + 0.5 * (row % 2.0), p.y / cell.y);
  let id = floor(q);
  let f = fract(q);
  let r = hash2(id);
  let wob = (noise2(p * 2200.0) - 0.5) * 0.12;
  if (r < 0.2) {
    // a tree's dab of dark green
    let d = length((f - vec2<f32>(0.5, 0.55)) * vec2<f32>(1.0, 1.3));
    return vec4<f32>(0.24, 0.36, 0.24, 1.0 - ss(0.38, 0.5, d + wob));
  }
  var walls = array<vec3<f32>, 5>(vec3(0.93, 0.9, 0.8), vec3(0.95, 0.94, 0.9), vec3(0.9, 0.8, 0.56), vec3(0.82, 0.64, 0.46), vec3(0.74, 0.79, 0.82));
  var c = walls[u32(hash2(id + 3.1) * 4.99)];
  let inside = step(0.1 + wob, f.x) * step(f.x, 0.9 - wob) * step(0.22 + wob, f.y) * step(f.y, 0.98);
  if (f.y < 0.42) {
    c = select(vec3<f32>(0.56, 0.3, 0.26), vec3<f32>(0.46, 0.45, 0.47), hash2(id + 9.0) > 0.5);
  } else if (fract(f.x * 3.0) > 0.55 && fract(f.y * 2.2) > 0.5) {
    c = c * 0.45;
  }
  return vec4<f32>(c, inside);
}

// Jamestown in its valley, the church, the castle and the sea wall: (colour, coverage).
fn town(p: vec2<f32>) -> vec4<f32> {
  let up = HZ - p.y;
  // the valley floor's width at this height: the town fills it to about a tenth of the cloth up
  let half = 0.012 + up * 0.55;
  let inv = abs(p.x - 0.947 - up * 0.08) < half && up > 0.004 && up < 0.1;
  var out = vec4<f32>(0.0);
  if (inv) {
    out = house(p);
    out.a = out.a * (1.0 - ss(0.075, 0.1, up)) * step(up, main_h(p.x) + 0.02);
  }
  // St James' church: its tower and spire
  let cx = 0.94;
  let tower = abs(p.x - cx) < 0.0045 && p.y > 0.372 && p.y < 0.405;
  let spire = p.y > 0.343 && p.y <= 0.372 && abs(p.x - cx) < (p.y - 0.343) * 0.16;
  if (tower || spire) {
    out = vec4<f32>(vec3<f32>(0.9, 0.88, 0.82) * (0.9 + 0.1 * step(cx, p.x)), 1.0);
  }
  // the sea wall along the front, the castle's long white front, the landing steps
  if (p.x > 0.885 && p.x < 1.05 && up < 0.013 && up > -0.001) {
    let stone = vec3<f32>(0.6, 0.58, 0.53) * (0.9 + 0.2 * noise2(p * vec2<f32>(900.0, 3000.0)));
    out = vec4<f32>(select(stone, stone * 0.6, up > 0.011), 1.0);
  }
  if (p.x > 0.908 && p.x < 0.963 && up < 0.026 && up >= 0.013) {
    let win = step(0.55, fract(p.x * 300.0)) * step(0.4, fract(up * 160.0));
    out = vec4<f32>(mix(vec3<f32>(0.9, 0.86, 0.74), vec3<f32>(0.35, 0.3, 0.28), win * 0.7), 1.0);
  }
  return out;
}

// Jacob's Ladder: one straight pale line of steps from the town to the fort on Ladder Hill; the fort and
// its flagstaff on top.
fn ladder(p: vec2<f32>) -> vec4<f32> {
  let d = seg_d(p, vec2<f32>(0.969, 0.406), vec2<f32>(1.024, 0.224));
  let rail = ss(0.0011, 0.0008, abs(d - 0.0011));
  let steps = ss(0.0012, 0.0006, d);
  var c = vec4<f32>(0.0);
  if (steps > 0.0) {
    c = vec4<f32>(0.88, 0.86, 0.8, steps);
  }
  if (rail > 0.0 && d > 0.0009) {
    c = vec4<f32>(0.3, 0.25, 0.22, rail * 0.8);
  }
  let fort = p.x > 1.019 && p.x < 1.06 && p.y > 0.208 && p.y < 0.224 && (p.y > 0.212 || fract(p.x * 260.0) > 0.4);
  if (fort) {
    // whitewashed stone, the light from the east: the left face lit, the right in shade
    let stone = vec3<f32>(0.82, 0.78, 0.7) * (0.88 + 0.2 * noise2(p * vec2<f32>(900.0, 1500.0)));
    let face = select(1.08, 0.64, p.x > 1.046 + 0.0015 * noise2(p * 3000.0));
    c = vec4<f32>(stone * face * (1.0 - 0.18 * step(0.221, p.y)) * (1.0 + 0.08 * step(p.y, 0.212)), 1.0);
  }
  if (abs(p.x - 1.052) < 0.0007 && p.y > 0.178 && p.y < 0.21) {
    c = vec4<f32>(0.25, 0.2, 0.18, 1.0);
  }
  // the flag: a red ensign on the wind
  let fq = vec2<f32>(p.x - 1.0527, p.y - 0.178);
  if (fq.x > 0.0 && fq.x < 0.016 && fq.y > 0.001 * sin(fq.x * 500.0) && fq.y < 0.009 + 0.001 * sin(fq.x * 500.0)) {
    c = vec4<f32>(0.68, 0.18, 0.15, 1.0);
  }
  return c;
}

// High Knoll's fort on the skyline behind Ladder Hill: a pale ring of walls round the knoll's top.
fn knoll_fort(p: vec2<f32>) -> vec4<f32> {
  let up = HZ - p.y;
  let top = back_h(1.12) - 0.004;
  let wall = abs(p.x - 1.12) < 0.028 && up > top - 0.014 && up < top + 0.006;
  let crenel = up < top + 0.003 || fract(p.x * 220.0) > 0.45;
  if (wall && crenel) {
    let shade = select(1.06, 0.66, p.x > 1.128 + 0.0015 * noise2(p * 3000.0)) * (1.0 - 0.18 * step(up, top - 0.011));
    let stone = 0.88 + 0.2 * noise2(p * vec2<f32>(900.0, 1500.0));
    return vec4<f32>(vec3<f32>(0.8, 0.76, 0.68) * shade * stone, 1.0);
  }
  return vec4<f32>(0.0);
}

// Munden's battery at the east point of the bay: a long stone rampart along the water with the guns'
// embrasures and the powder house behind; Rupert's Lines, the wall
// across Rupert's Valley.
fn munden(p: vec2<f32>) -> vec4<f32> {
  let up = HZ - p.y;
  var c = vec4<f32>(0.0);
  if (p.x > 0.8 && p.x < 0.885 && up > -0.001 && up < 0.017) {
    let embrasure = up > 0.011 && fract((p.x - 0.8) * 140.0) > 0.62;
    let stone = vec3<f32>(0.62, 0.58, 0.52) * (0.88 + 0.2 * noise2(p * vec2<f32>(700.0, 2400.0)));
    if (!embrasure) {
      c = vec4<f32>(mix(stone, stone * 0.7, step(0.013, up)), 1.0);
    } else if (up < 0.0145) {
      c = vec4<f32>(0.16, 0.15, 0.15, 1.0);
    }
  }
  if (p.x > 0.825 && p.x < 0.845 && up >= 0.017 && up < 0.03 - abs(p.x - 0.835) * 0.6) {
    c = vec4<f32>(0.86, 0.82, 0.72, 1.0);
  }
  if (abs(p.x - 0.875) < 0.0006 && up > 0.017 && up < 0.05) {
    c = vec4<f32>(0.25, 0.2, 0.18, 1.0);
  }
  if (p.x > 0.5 && p.x < 0.55 && up > 0.004 && up < 0.017 && (up < 0.014 || fract(p.x * 300.0) > 0.5)) {
    let gate = abs(p.x - 0.525) < 0.003 && up < 0.012;
    c = vec4<f32>(select(vec3<f32>(0.7, 0.66, 0.58), vec3<f32>(0.2, 0.17, 0.16), gate), 1.0);
  }
  return c;
}

// A ship at anchor, painted as the panorama painted its ships: dark hull, a white band of painted ports,
// masts with sails furled on their yards, the stays.
fn ship(p: vec2<f32>, at: vec2<f32>, k: f32, masts_n: i32) -> vec4<f32> {
  let q = (p - at) / k;
  var c = vec4<f32>(0.0);
  let hull = abs(q.x) < 0.04 - max(q.y, 0.0) * 0.6 && q.y > -0.006 + 0.003 * ss(0.025, 0.04, -q.x) && q.y < 0.008;
  if (hull) {
    let band = q.y > -0.004 && q.y < -0.0015;
    let port = band && fract(q.x * 160.0) > 0.6;
    c = vec4<f32>(select(vec3<f32>(0.24, 0.19, 0.17), select(vec3<f32>(0.9, 0.88, 0.82), vec3<f32>(0.15), port), band), 1.0);
  }
  var masts = array<vec3<f32>, 3>(vec3(-0.024, 0.07, 0.02), vec3(0.0, 0.082, 0.024), vec3(0.023, 0.068, 0.018));
  for (var i = 0; i < 3; i = i + 1) {
    if (i >= masts_n) {
      break;
    }
    let m = masts[i + 3 - masts_n];
    if (abs(q.x - m.x) < 0.0009 && q.y < -0.005 && q.y > -m.y) {
      c = vec4<f32>(0.3, 0.24, 0.2, 1.0);
    }
    for (var j = 1; j < 4; j = j + 1) {
      let yy = -m.y * (0.28 + 0.22 * f32(j));
      let w = m.z * (1.15 - 0.2 * f32(j));
      // the sail furled on its yard: a bundle of canvas fattest in the middle, lit above, its folds
      let fx = (q.x - m.x) / w;
      let hh = 0.0024 * (1.0 - 0.5 * fx * fx);
      if (abs(q.y - yy) < hh && abs(fx) < 1.0) {
        let v = (q.y - yy) / hh;
        let fold = 0.9 + 0.1 * sin(q.x * 1400.0 + f32(j) * 2.0 + 3.0 * v);
        let canvas = mix(vec3<f32>(0.95, 0.91, 0.8), vec3<f32>(0.6, 0.55, 0.5), ss(-0.7, 0.9, v)) * fold;
        c = vec4<f32>(select(canvas, vec3<f32>(0.3, 0.24, 0.2), v < -0.75), 1.0);
      }
    }
  }
  let stay = min(seg_d(q, vec2<f32>(0.056, -0.003), vec2<f32>(0.023, -0.068)), seg_d(q, vec2<f32>(-0.04, -0.006), vec2<f32>(-0.024, -0.07)));
  if (stay < 0.0005 && c.a == 0.0) {
    c = vec4<f32>(0.3, 0.26, 0.24, 0.7);
  }
  let sprit = seg_d(q, vec2<f32>(0.035, -0.004), vec2<f32>(0.056, -0.003));
  if (sprit < 0.0008) {
    c = vec4<f32>(0.3, 0.24, 0.2, 1.0);
  }
  return c;
}

// A whaleboat pulling for the landing: a white double-ended boat, the crew at the oars, the oars dipping.
fn whaleboat(p: vec2<f32>, at: vec2<f32>, k: f32) -> vec4<f32> {
  let q = (p - at) / k;
  let e = q.x / 0.02;
  var c = vec4<f32>(0.0);
  let top = -0.0022 - 0.0022 * e * e;
  let bot = 0.0022 - 0.0016 * e * e;
  if (abs(e) < 1.0 && q.y > top && q.y < bot) {
    c = vec4<f32>(select(vec3<f32>(0.9, 0.88, 0.82), vec3<f32>(0.3, 0.25, 0.22), q.y < top + 0.0008), 1.0);
  }
  for (var i = 0; i < 5; i = i + 1) {
    let x = -0.013 + f32(i) * 0.0062;
    let body = abs(q.x - x) < 0.0011 && q.y < top + 0.0004 && q.y > top - 0.004;
    let head = length(vec2<f32>(q.x - x - 0.0003, q.y - top + 0.0052)) < 0.0011;
    if (body || head) {
      c = vec4<f32>(select(vec3<f32>(0.22, 0.24, 0.32), vec3<f32>(0.55, 0.4, 0.3), head), 1.0);
    }
    if (i < 4) {
      let oar = seg_d(q, vec2<f32>(x + 0.002, top + 0.0005), vec2<f32>(x - 0.006, 0.0075));
      if (oar < 0.00045) {
        c = vec4<f32>(0.62, 0.52, 0.38, 1.0);
      }
    }
  }
  // the steersman standing at the stern with his long oar
  let st = abs(q.x + 0.019) < 0.001 && q.y < top && q.y > top - 0.0075;
  if (st || length(vec2<f32>(q.x + 0.019, q.y - top + 0.0085)) < 0.0012) {
    c = vec4<f32>(0.2, 0.22, 0.28, 1.0);
  }
  if (seg_d(q, vec2<f32>(-0.019, top - 0.004), vec2<f32>(-0.034, 0.004)) < 0.0005) {
    c = vec4<f32>(0.62, 0.52, 0.38, 1.0);
  }
  return c;
}

// Egg Island off Lemon Valley: a dark rock with the white of its birds.
fn egg_island(p: vec2<f32>) -> vec4<f32> {
  let x = (p.x - 1.6) / 0.03;
  let up = HZ - p.y;
  let h = 0.028 * sqrt(max(1.0 - x * x, 0.0)) + 0.004 * sin(x * 9.0) * step(abs(x), 1.0);
  if (up > -0.001 && up < h) {
    let white = step(0.8, hash2(floor(p * vec2<f32>(900.0, 1200.0)))) * step(0.004, up);
    return vec4<f32>(mix(vec3<f32>(0.36, 0.28, 0.25), vec3<f32>(0.92, 0.9, 0.86), white), 1.0);
  }
  return vec4<f32>(0.0);
}
