// St Helena's leeward coast as the cloth shows it, seen from James Bay looking south: the Barn at the
// cloth's left (east) end, Flagstaff, Sugarloaf, Rupert's Valley, Munden's, James Valley with Jamestown
// in it, Ladder Hill with Jacob's Ladder up its face, and the cliffs running west. Heights are in cloth
// heights above the horizon; x runs along the cloth (0 to 2.4).
const HZ: f32 = 0.42;

fn bump(x: f32, c: f32, w: f32) -> f32 {
  let d = (x - c) / w;
  return exp(-d * d);
}
fn plateau(x: f32, a: f32, b: f32, e: f32) -> f32 {
  return ss(a - e, a, x) * (1.0 - ss(b, b + e, x));
}
// The near cliffs and hills.
fn main_h(x: f32) -> f32 {
  let barn = 0.235 * plateau(x, -0.3, 0.34, 0.1) + 0.008 * sin(x * 37.0) * plateau(x, -0.3, 0.3, 0.05);
  let flag = 0.27 * bump(x, 0.5, 0.085);
  let sugar = 0.215 * pow(max(1.0 - abs(x - 0.71) / 0.1, 0.0), 1.25);
  let munden = (0.13 + 0.025 * sin(x * 11.0)) * plateau(x, 0.74, 1.46, 0.08);
  let ladder = (0.198 + 0.004 * sin(x * 60.0)) * plateau(x, 1.565, 2.02, 0.015);
  let west = (0.17 - 0.08 * max(x - 2.0, 0.0)) * plateau(x, 1.98, 2.7, 0.1);
  var h = max(max(max(barn, flag), max(sugar, munden)), max(ladder, west));
  h = max(h, 0.06 + 0.02 * noise2(vec2<f32>(x * 9.0, 0.5)));
  // Rupert's Valley, and James Valley with its steep west wall (Ladder Hill)
  h = min(h, 0.012 + abs(x - 0.905) * 2.3);
  let jv = select((1.5 - x) * 1.25, (x - 1.5) * 3.4, x > 1.5);
  h = min(h, 0.004 + max(jv, 0.0));
  return h;
}
// What shows inside the valleys and over the cliffs: the valleys' heads climbing inland, then the green
// central peaks (Diana's Peak's ridge) in the haze.
fn back_h(x: f32) -> f32 {
  let james = (0.1 + 0.12 * ss(1.43, 1.62, x)) * plateau(x, 1.4, 1.62, 0.06);
  let rupert = 0.09 * plateau(x, 0.86, 0.95, 0.03);
  return max(james, rupert);
}
fn far_h(x: f32) -> f32 {
  return 0.17 + 0.06 * bump(x, 1.2, 0.28) + 0.04 * bump(x, 0.6, 0.15) + 0.02 * noise2(vec2<f32>(x * 6.0, 3.0));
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

// Jamestown in its valley, the church, the sea wall; (colour, coverage) over the back layer.
fn town(p: vec2<f32>) -> vec4<f32> {
  let up = HZ - p.y;
  // the valley floor's width at this height: the town fills it to about a tenth of the cloth up
  let half = 0.012 + up * 0.55;
  let inv = abs(p.x - 1.497 - up * 0.08) < half && up > 0.004 && up < 0.1;
  var out = vec4<f32>(0.0);
  if (inv) {
    out = house(p);
    out.a = out.a * (1.0 - ss(0.075, 0.1, up));
  }
  // St James' church: its tower and spire
  let cx = 1.487;
  let tower = abs(p.x - cx) < 0.0045 && p.y > 0.372 && p.y < 0.405;
  let spire = p.y > 0.343 && p.y <= 0.372 && abs(p.x - cx) < (p.y - 0.343) * 0.16;
  if (tower || spire) {
    out = vec4<f32>(vec3<f32>(0.9, 0.88, 0.82) * (0.9 + 0.1 * step(cx, p.x)), 1.0);
  }
  // the sea wall and the castle along the front
  if (p.x > 1.43 && p.x < 1.6 && up < 0.013 && up > -0.001) {
    let stone = vec3<f32>(0.6, 0.58, 0.53) * (0.9 + 0.2 * noise2(p * vec2<f32>(900.0, 3000.0)));
    out = vec4<f32>(select(stone, stone * 0.6, up > 0.011), 1.0);
  }
  if (p.x > 1.455 && p.x < 1.51 && up < 0.025 && up >= 0.013) {
    out = vec4<f32>(0.9, 0.86, 0.74, 1.0);
  }
  return out;
}

// Jacob's Ladder: one straight pale line of steps from the town to the fort on Ladder Hill.
fn ladder(p: vec2<f32>) -> vec4<f32> {
  let a = vec2<f32>(1.516, 0.406);
  let b = vec2<f32>(1.571, 0.224);
  let ab = b - a;
  let t = clamp(dot(p - a, ab) / dot(ab, ab), 0.0, 1.0);
  let d = length(p - (a + ab * t));
  let rail = ss(0.0011, 0.0008, abs(d - 0.0011));
  let steps = ss(0.0012, 0.0006, d);
  var c = vec4<f32>(0.0);
  if (steps > 0.0) {
    c = vec4<f32>(0.88, 0.86, 0.8, steps);
  }
  if (rail > 0.0 && d > 0.0009) {
    c = vec4<f32>(0.3, 0.25, 0.22, rail * 0.8);
  }
  // the fort at its top, and its flagstaff
  let fort = p.x > 1.566 && p.x < 1.604 && p.y > 0.208 && p.y < 0.224 && (p.y > 0.212 || fract(p.x * 260.0) > 0.4);
  if (fort) {
    c = vec4<f32>(0.78, 0.74, 0.66, 1.0);
  }
  if (abs(p.x - 1.598) < 0.0006 && p.y > 0.18 && p.y < 0.21) {
    c = vec4<f32>(0.25, 0.2, 0.18, 1.0);
  }
  return c;
}

// The whaler at anchor in the roads, painted as the panorama painted its ships: dark hull, a white band
// of painted ports, three masts with sails furled on their yards.
fn ship(p: vec2<f32>, at: vec2<f32>, k: f32) -> vec4<f32> {
  let q = (p - at) / k;
  var c = vec4<f32>(0.0);
  let hull = abs(q.x) < 0.04 - max(q.y, 0.0) * 0.6 && q.y > -0.006 && q.y < 0.008;
  if (hull) {
    let band = q.y > -0.004 && q.y < -0.0015;
    let port = band && fract(q.x * 160.0) > 0.6;
    c = vec4<f32>(select(vec3<f32>(0.24, 0.19, 0.17), select(vec3<f32>(0.9, 0.88, 0.82), vec3<f32>(0.15), port), band), 1.0);
  }
  var masts = array<vec3<f32>, 3>(vec3(-0.024, 0.07, 0.02), vec3(0.0, 0.082, 0.024), vec3(0.023, 0.068, 0.018));
  for (var i = 0; i < 3; i = i + 1) {
    let m = masts[i];
    if (abs(q.x - m.x) < 0.0009 && q.y < -0.005 && q.y > -m.y) {
      c = vec4<f32>(0.3, 0.24, 0.2, 1.0);
    }
    for (var j = 1; j < 4; j = j + 1) {
      let yy = -m.y * (0.28 + 0.22 * f32(j));
      let w = m.z * (1.15 - 0.2 * f32(j));
      if (abs(q.y - yy) < 0.0022 && abs(q.x - m.x) < w) {
        c = vec4<f32>(0.86, 0.82, 0.72, 1.0);
      }
    }
  }
  // the stays, from the bowsprit to the foremast and down to the stern
  let sa = vec2<f32>(0.056, -0.003);
  let sb = vec2<f32>(0.0, -0.08);
  let st = clamp(dot(q - sa, sb - sa) / dot(sb - sa, sb - sa), 0.0, 1.0);
  let stay = length(q - sa - (sb - sa) * st) < 0.0005;
  if (stay) {
    c = vec4<f32>(0.3, 0.26, 0.24, 0.7);
  }
  return c;
}

// A whaleboat or a fishing boat: a dark crescent.
fn boat(p: vec2<f32>, at: vec2<f32>, k: f32) -> vec4<f32> {
  let q = (p - at) / k;
  let inside = abs(q.x) < 0.02 - q.y * q.y * 900.0 && q.y > -0.003 && q.y < 0.004;
  return vec4<f32>(0.3, 0.24, 0.2, select(0.0, 1.0, inside));
}
