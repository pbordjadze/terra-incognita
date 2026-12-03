// The cloth, painted once: water-based paint on cotton sheeting, as the whaling panorama was. A pale
// chalky sky dragged in long horizontal strokes with salmon and grey streaks, the island's rusty cliffs
// in upright strokes, green peaks in the haze, the town, the whaler, and the sea in horizontal dabs that
// grow toward the front; then what the tour did to the cloth: stains, the creases of its rolling and a
// sewn seam.
struct BU { v: array<vec4<f32>, 4> };
@group(0) @binding(0) var<uniform> b: BU;

fn sky(p: vec2<f32>) -> vec3<f32> {
  let top = vec3<f32>(0.53, 0.64, 0.77);
  let low = vec3<f32>(0.93, 0.88, 0.8);
  var c = mix(top, low, ss(0.0, HZ, p.y));
  let drag = bristle(p * vec2<f32>(1.0, 1.0), vec2<f32>(1.0, 0.02), 0.35, 0.006);
  c = c * (0.95 + 0.1 * drag);
  // streaks of cloud: salmon low, grey-blue high, in long flat strokes
  let n = fbm(vec2<f32>(p.x * 2.4, p.y * 15.0));
  let streak = ss(0.55, 0.68, n + 0.12 * drag);
  let pink = vec3<f32>(0.94, 0.76, 0.7);
  let grey = vec3<f32>(0.66, 0.7, 0.78);
  c = mix(c, mix(grey, pink, ss(0.12, 0.3, p.y)), streak * 0.75);
  // the trade-wind cloud sitting on the central peaks
  let cap = fbm(vec2<f32>(p.x * 5.0, p.y * 9.0) + 3.0) - 0.9 * abs(p.y - 0.15) * 7.0 - 0.6 * (1.0 - bump(p.x, 1.25, 0.5));
  let puff = ss(0.18, 0.3, cap + 0.06 * drag);
  c = mix(c, mix(vec3<f32>(0.97, 0.95, 0.92), vec3<f32>(0.7, 0.72, 0.78), ss(0.08, 0.2, p.y)), puff);
  return c;
}

fn far(p: vec2<f32>, h: f32) -> vec3<f32> {
  let up = (HZ - p.y) / h;
  let g = mix(vec3<f32>(0.5, 0.6, 0.52), vec3<f32>(0.6, 0.68, 0.68), up);
  let s = bristle(p, vec2<f32>(1.0, -0.5), 0.05, 0.01);
  return mix(g * (0.94 + 0.1 * s), vec3<f32>(0.8, 0.82, 0.83), 0.35);
}

fn back(p: vec2<f32>, h: f32) -> vec3<f32> {
  let up = (HZ - p.y) / max(h, 0.01);
  let scrub = mix(vec3<f32>(0.58, 0.52, 0.38), vec3<f32>(0.42, 0.52, 0.36), up);
  let s = bristle(p, vec2<f32>(1.0, 0.4), 0.02, 0.003);
  var c = scrub * (0.85 + 0.25 * s);
  let t = town(p);
  c = mix(c, t.rgb, t.a);
  return mix(c, vec3<f32>(0.82, 0.8, 0.76), 0.12);
}

fn cliffs(p: vec2<f32>, h: f32) -> vec3<f32> {
  let up = clamp((HZ - p.y) / max(h, 0.01), 0.0, 1.0);
  let slope = (main_h(p.x + 0.004) - main_h(p.x - 0.004)) / 0.008;
  // the lava's beds lying nearly level, cut by upright weathering, in broad strokes
  let beds = bristle(p + vec2<f32>(0.0, p.x * 0.04), vec2<f32>(1.0, 0.04), 0.09, 0.006);
  let fall = bristle(p, vec2<f32>(0.12, 1.0), 0.04, 0.008);
  let patchy = fbm(p * vec2<f32>(7.0, 4.0) + 21.0);
  let rust = mix(vec3<f32>(0.6, 0.36, 0.25), vec3<f32>(0.56, 0.42, 0.3), ss(0.4, 0.7, patchy));
  let dark = mix(vec3<f32>(0.43, 0.29, 0.25), vec3<f32>(0.42, 0.37, 0.34), ss(0.45, 0.75, patchy));
  var c = mix(dark, rust, ss(0.2, 0.8, 0.55 * beds + 0.45 * fall + 0.2 * (up - 0.5)));
  // grey-green scrub along the tops, darker gullies, the faces turned to the light
  let scrub = ss(0.82, 0.95, up + 0.06 * noise2(p * 120.0));
  c = mix(c, vec3<f32>(0.55, 0.52, 0.38), scrub * 0.85);
  let gully = ss(0.7, 0.85, noise2(vec2<f32>(p.x * 110.0, p.y * 9.0))) * ss(0.4, 0.6, noise2(p * 30.0));
  c = c * (1.0 - 0.18 * gully) * (1.0 + 0.16 * clamp(-slope * 0.7, -1.0, 1.0));
  // the surf's white line where the cliffs stand in the sea
  let foam = ss(0.0035, 0.0, HZ - p.y) * ss(0.4, 0.7, noise2(vec2<f32>(p.x * 90.0, p.y * 400.0))) * 0.7;
  c = mix(c, vec3<f32>(0.92, 0.93, 0.9), foam);
  let l = ladder(p);
  c = mix(c, l.rgb, l.a);
  return mix(c, vec3<f32>(0.8, 0.78, 0.76), 0.1);
}

fn sea(p: vec2<f32>) -> vec3<f32> {
  let t = clamp((p.y - HZ) / (1.0 - HZ), 0.0, 1.0);
  let horizon = vec3<f32>(0.66, 0.7, 0.79);
  let mid = vec3<f32>(0.35, 0.52, 0.63);
  let near = vec3<f32>(0.17, 0.35, 0.48);
  var c = mix(mix(horizon, mid, ss(0.0, 0.3, t)), near, ss(0.3, 1.0, t));
  // the waves in horizontal dabs, as wide as the sea is near
  // rows of strokes, each row's dabs as long as the sea there is near: every dab a tapering stroke of a
  // loaded brush, its bristles showing along it
  let rows = 25.0 / (t + 0.25);
  // broad swells first, wet into wet
  c = c * (0.93 + 0.12 * noise2(vec2<f32>(p.x * 4.0, rows * 0.35)));
  for (var layer = 0; layer < 2; layer = layer + 1) {
    let lr = rows + 0.5 * f32(layer);
    let ri = floor(lr);
    let rt = 25.0 / (ri + 0.5) - 0.25;
    let len = 0.016 + 0.1 * clamp(rt, 0.0, 1.0);
    let wave = 0.18 * sin(p.x / len * 0.7 + ri * 1.7);
    let qx = p.x / len + hash2(vec2<f32>(ri, 4.0 + f32(layer))) * 50.0;
    let cell = floor(qx);
    let h = hash22(vec2<f32>(cell, ri + 9.0 * f32(layer)));
    let u = fract(qx) - 0.3 * h.x;
    let span = 0.35 + 0.6 * h.y;
    let along = clamp(u / span, 0.0, 1.0);
    let taper = sqrt(max(along * (1.0 - along) * 4.0, 0.0)) * step(u, span) * step(0.0, u);
    let across = fract(lr) - 0.5 + wave + (along - 0.5) * 0.3 * (h.x - 0.5);
    let half = (0.08 + 0.12 * h.y) * taper;
    let hairs = 0.7 + 0.3 * noise2(vec2<f32>(qx * 2.0, across * 50.0 + ri));
    let dab = (1.0 - ss(half * 0.4, half + 0.003, abs(across))) * hairs * step(0.01, half);
    let kind = hash2(vec2<f32>(cell, ri + 31.0 + f32(layer)));
    if (kind > 0.62) {
      c = mix(c, vec3<f32>(0.8, 0.86, 0.9), dab * (0.35 + 0.25 * t));
    } else if (kind < 0.22) {
      c = mix(c, c * 0.7, dab * 0.5);
    }
  }
  // calm water in the cliffs' lee near shore, glassy
  c = mix(c, vec3<f32>(0.6, 0.66, 0.74), ss(0.03, 0.0, t) * 0.4);
  return c;
}

fn paint(p: vec2<f32>) -> vec3<f32> {
  let up = HZ - p.y;
  var c: vec3<f32>;
  if (up < 0.0) {
    c = sea(p);
    let s = ship(p, vec2<f32>(1.33, 0.456), 1.0);
    c = mix(c, s.rgb, s.a);
    let b1 = boat(p, vec2<f32>(1.62, 0.488), 1.0);
    let b2 = boat(p, vec2<f32>(0.84, 0.466), 0.7);
    c = mix(mix(c, b1.rgb, b1.a), b2.rgb, b2.a);
  } else {
    let wob = (noise2(p * vec2<f32>(260.0, 90.0)) - 0.5) * 0.004;
    let hm = main_h(p.x) + wob;
    let hb = back_h(p.x) + wob;
    let hf = far_h(p.x) + wob;
    if (up < hm) {
      c = cliffs(p, hm);
    } else if (up < hb) {
      c = back(p, hb);
    } else if (up < hf) {
      c = far(p, hf);
    } else {
      c = sky(p);
    }
    let s = ship(p, vec2<f32>(1.33, 0.456), 1.0);
    c = mix(c, s.rgb, s.a);
  }
  return c;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let p = i.uv * vec2<f32>(b.v[0].z, 1.0);
  var c = paint(p);
  // the distemper's chalk: pale, matte, a little uneven in its density
  c = mix(c, vec3<f32>(0.9, 0.88, 0.82), 0.05 + 0.05 * fbm(p * 18.0));
  // what years of touring did: brown stains, the creases where it was rolled, a sewn seam
  let stain = fbm(p * vec2<f32>(3.0, 5.0) + 11.0);
  c = c * (1.0 - 0.09 * ss(0.5, 0.75, stain) * vec3<f32>(0.6, 0.9, 1.3));
  let ck = p.x / 0.19;
  let xk = (floor(ck) + 0.5 + 0.3 * (hash2(vec2<f32>(floor(ck), 2.0)) - 0.5)) * 0.19 + 0.004 * sin(p.y * 9.0 + floor(ck));
  let dx = (p.x - xk) * 2400.0;
  // a crease shows only in short broken runs, where the paint cracked along it
  let along = ss(0.55, 0.75, noise2(vec2<f32>(floor(ck) * 7.0, p.y * 30.0))) * ss(0.3, 0.6, noise2(vec2<f32>(floor(ck) * 3.0, p.y * 4.0)));
  c = c * (1.0 - 0.05 * along * exp(-dx * dx * 0.3) + 0.03 * along * exp(-(dx - 2.0) * (dx - 2.0) * 0.3));
  let seam = abs(p.y - 0.665) * 2600.0;
  c = c * (1.0 - 0.06 * exp(-seam * seam * 0.4) * (0.6 + 0.4 * step(0.5, fract(p.x * 420.0))));
  return vec4<f32>(c, 1.0);
}
