// The two slides of a dissolving view (toy-kit field.rs prelude; the constants before this are
// scene.rs `wgsl`): the target is two slides high, Battir by day above, by night below, as a lanternist's
// pair was two plates of one view, the night one printed darker and tinted. This is the photograph:
// what the glass lets through, toned sepia and lightly coloured by hand as Raad sold his views "in black,
// colour and sepia" (SOURCES.md). What moves is laid over it on slipping glasses (glass.rs).
// p0: the pool's level (0..1), the water leaving it, pixels a design unit, the walls (1 standing).
// p1: unused.
// The grid, a cell a plot (0..8): its soil's water, its leaves' standing, its soil slumped, its runoff;
// cells 8..12: what runs down the spine at each terrace.

fn riser(i: f32, uu: f32) -> f32 {
  let x = uu - 0.47;
  let f = i / f32(RISERS);
  return V0 + (V_END - V0) * f * (0.62 + 0.38 * f) - BOW * x * x * 4.0 * (1.0 - 0.05 * i) - 0.012 * x;
}

fn wall_h(i: f32) -> f32 {
  return WALL * (0.75 + 0.55 * i / f32(RISERS));
}

fn fbm(p: vec2<f32>) -> f32 {
  var q = p;
  var a = 0.5;
  var s = 0.0;
  for (var i = 0; i < 4; i = i + 1) {
    s = s + a * noise2(q);
    q = vec2<f32>(q.x * 1.7 - q.y * 1.1, q.x * 1.1 + q.y * 1.7) + 7.3;
    a = a * 0.5;
  }
  return s;
}

// A photograph's tone and the colourist's dye over it: (lum, dye.rgb).
struct Tone { lum: f32, dye: vec3<f32> };

fn tone(l: f32, d: vec3<f32>) -> Tone {
  var t: Tone;
  t.lum = l;
  t.dye = d;
  return t;
}

const SKY_DYE: vec3<f32> = vec3<f32>(0.66, 0.80, 1.0);
const STONE_DYE: vec3<f32> = vec3<f32>(1.0, 0.90, 0.86);
const SOIL_DYE: vec3<f32> = vec3<f32>(1.0, 0.84, 0.64);
const WET_DYE: vec3<f32> = vec3<f32>(0.80, 0.80, 0.62);
const HILL_DYE: vec3<f32> = vec3<f32>(0.86, 0.80, 0.94);

fn ridge(uu: f32, near: f32) -> f32 {
  return HILLS + near * 0.05 + 0.022 * sin(uu * 6.3 + 1.0 + near * 2.0) + 0.011 * sin(uu * 15.1 + near * 5.0)
    + 0.005 * sin(uu * 41.0 + near);
}

fn house_at(q: vec2<f32>, k: f32, aspect: f32) -> Tone {
  var t = tone(-1.0, STONE_DYE);
  for (var i = 0; i < NH; i = i + 1) {
    let r = HOUSES[i];
    let w = r.z - r.x;
    let dome = DOMES[i];
    let cx = (r.x + r.z) * 0.5;
    // a dome: a half disc on the roof, a third of the house wide
    let dr = w * 0.24;
    let dq = vec2<f32>((q.x - cx) / dr, (q.y - r.y) * aspect / dr);
    let in_dome = dome > 0.5 && dq.y < 0.0 && dot(dq, dq) < 1.0;
    let inside = q.x >= r.x && q.x <= r.z && q.y >= r.y && q.y <= r.w;
    if (inside || in_dome) {
      // the sun from the left: the front lit, the right side and the dome's right in shade
      let side = (q.x - r.x) / w;
      var l = 0.86 - 0.08 * noise2(q * vec2<f32>(900.0, 900.0 * aspect));
      if (side > 0.82) { l = 0.50; }
      if (in_dome && !inside) { l = 0.9 - 0.5 * smoothstep(-0.2, 1.0, dq.x); }
      // the roof's parapet line and its shadow under it
      if (inside && (q.y - r.y) * aspect < 0.004) { l = l * 0.72; }
      // windows and a door: dark, small, where the house's own number puts them
      let hi = f32(i);
      let wy = r.y + (r.w - r.y) * 0.32;
      for (var j = 0; j < 3; j = j + 1) {
        let wx = r.x + w * (0.2 + 0.28 * f32(j) + 0.06 * hash2(vec2<f32>(hi, f32(j))));
        if (hash2(vec2<f32>(hi * 3.0, f32(j))) > 0.35 && abs(q.x - wx) < 0.006 && abs(q.y - wy) * aspect < 0.008) {
          l = 0.16;
        }
      }
      let dx = r.x + w * (0.3 + 0.4 * hash2(vec2<f32>(hi, 9.0)));
      if (abs(q.x - dx) < 0.008 && q.y > r.w - (r.w - r.y) * 0.45) { l = 0.12; }
      t = tone(l, STONE_DYE);
    }
  }
  return t;
}

fn wall_stones(q: vec2<f32>, top: f32, aspect: f32, seed: f32, wh: f32) -> f32 {
  // dry stone in three rough courses, each stone its own length, the joints dark
  let y = (q.y - top) / wh;
  let row = floor(y * 3.0);
  let fy = fract(y * 3.0);
  let len = 0.028 + 0.012 * hash2(vec2<f32>(row, seed));
  let x = q.x / len + hash2(vec2<f32>(row * 7.0, seed)) * 3.0;
  let col = floor(x);
  let fx = fract(x);
  let jitter = hash2(vec2<f32>(col, row + seed * 13.0));
  let edge = min(min(fx, 1.0 - fx) * len * 1.0 / (wh / 3.0) * 0.4, min(fy, 1.0 - fy));
  let joint = smoothstep(0.03, 0.14, edge);
  // the face turned from the high sun: in shade, its top course catching the light
  let lit = 0.66 - 0.2 * y + 0.12 * (jitter - 0.5) - 0.1 * noise2(q * vec2<f32>(600.0, 600.0 * aspect));
  return mix(0.14, lit, joint);
}

fn ground(q: vec2<f32>, aspect: f32, k: f32) -> Tone {
  let walls = u.p0.w;
  // the terraces, top to bottom: on a riser's face its wall, under it the terrace's soil
  for (var i = 0; i < RISERS; i = i + 1) {
    let fi = f32(i);
    let top = riser(fi, q.x);
    let bottom = riser(fi + 1.0, q.x);
    if (q.y >= top && q.y < bottom) {
      let d = abs(q.x - SPINE);
      var face = wall_h(fi);
      // a plot's lower wall, unwalled, washes out with its soil
      var slump = 0.0;
      if (i > 0 && i <= TERR && d > PLOT_IN && d < PLOT_OUT) {
        let p = 2.0 * (fi - 1.0) + select(0.0, 1.0, q.x > SPINE);
        slump = fld(vec2<f32>(p + 0.5, 0.5)).z;
      }
      face = wall_h(fi) * (1.0 - 0.75 * slump * smoothstep(0.2, 0.8, noise2(vec2<f32>(q.x * 60.0, fi))));
      if (q.y < top + face) {
        return tone(wall_stones(q, top, aspect, fi, wall_h(fi)), STONE_DYE);
      }
      let s = (q.y - top - face) / max(bottom - top - face, 1e-4);
      // the wall's foot: a little shade on the soil against it
      let foot = 1.0 - 0.18 * (1.0 - smoothstep(0.0, 0.12, s));
      if (i < TERR && d > PLOT_IN && d < PLOT_OUT) {
        let p = 2.0 * fi + select(0.0, 1.0, q.x > SPINE);
        let c = fld(vec2<f32>(p + 0.5, 0.5));
        let m = c.x;
        // ploughed rows along the contour; wet soil goes dark, in streaks where the water ran
        let furrow = 0.5 + 0.5 * sin(s * 31.4);
        var l = mix(0.84, 0.30, smoothstep(0.05, 0.85, m)) - 0.07 * furrow;
        l = l - 0.05 * fbm(q * vec2<f32>(160.0, 160.0 * aspect));
        // the slumped soil runs down over the lower edge
        l = mix(l, 0.62, c.z * smoothstep(0.6, 1.0, s) * 0.8);
        // the branch channel along the back: a stone-lined cut
        let b = top + face + 0.006;
        if (abs(q.y - b) * aspect < 0.0045 && d < PLOT_OUT + 0.01) {
          l = select(0.84, 0.3, abs(q.y - b) * aspect < 0.002);
        }
        return tone(l * foot, mix(SOIL_DYE, WET_DYE, m));
      }
      // the dry terraces: pale soil, stones and dry grass; the spine's cut down the middle
      var l = 0.84 - 0.12 * fbm(q * vec2<f32>(120.0, 120.0 * aspect)) - 0.05 * s;
      let pebble = hash2(floor(q * vec2<f32>(260.0, 260.0 * aspect)));
      if (pebble > 0.93) { l = l - 0.18; }
      if (i < TERR && d < 0.007) {
        l = select(0.84, 0.28, d < 0.0035);
      }
      return tone(l * foot, SOIL_DYE);
    }
  }
  return tone(-1.0, SOIL_DYE);
}

fn pool(q: vec2<f32>, aspect: f32) -> Tone {
  let level = u.p0.x;
  let rim = 0.012;
  let inner = vec4<f32>(POOL.x + rim, POOL.y + rim * aspect * 0.5, POOL.z - rim, POOL.w - rim * aspect * 0.3);
  if (q.x < POOL.x || q.x > POOL.z || q.y < POOL.y || q.y > POOL.w) { return tone(-1.0, STONE_DYE); }
  if (q.x < inner.x || q.x > inner.z || q.y < inner.y || q.y > inner.w) {
    // the rim's dressed stones, big and square, lit on top
    let b = floor(q.x / 0.022) + floor(q.y * 90.0) * 3.0;
    return tone(0.84 - 0.1 * hash2(vec2<f32>(b, 3.0)) - select(0.0, 0.2, fract(q.x / 0.022) < 0.06), STONE_DYE);
  }
  // inside: the far wall's wet stone above the water, then the water, dark, with the sky in it
  let line = mix(inner.w, inner.y, 0.12 + 0.86 * level);
  if (q.y < line) {
    let wet = smoothstep(line - 0.006, line, q.y);
    return tone(0.48 - 0.18 * wet - 0.06 * noise2(q * 500.0), STONE_DYE);
  }
  let sky = 0.55 - 0.3 * (q.y - line) / max(inner.w - line, 1e-3);
  return tone(sky - 0.05 * noise2(vec2<f32>(q.x * 80.0, q.y * 900.0)), vec3<f32>(0.78, 0.88, 0.92));
}

fn small_buildings(q: vec2<f32>, aspect: f32) -> Tone {
  // the spring house over the spring, beside the pool: a small vaulted room
  let sh = SPRING_HOUSE;
  if (abs(q.x - sh.x) < 0.04 && q.y > sh.y - 0.03 && q.y < sh.y + 0.03) {
    var l = 0.80;
    if (q.x > sh.x + 0.025) { l = 0.52; }
    if (abs(q.x - sh.x + 0.005) < 0.011 && q.y > sh.y) { l = 0.14; }
    return tone(l, STONE_DYE);
  }
  let dq = vec2<f32>((q.x - sh.x) / 0.028, (q.y - sh.y + 0.03) * aspect / 0.028);
  if (dq.y < 0.0 && dot(dq, dq) < 1.0) { return tone(0.88 - 0.45 * smoothstep(-0.3, 1.0, dq.x), STONE_DYE); }
  // the watchtower on the dry terraces: rubble stone, a little narrower at the top, a door
  let tb = riser(TOWER_I, TOWER_U) + wall_h(TOWER_I);
  let base = tb + 0.6 * (riser(TOWER_I + 1.0, TOWER_U) - tb);
  let h = 0.058;
  let half = 0.03 - 0.006 * (base - q.y) / h;
  if (abs(q.x - TOWER_U) < half && q.y < base && q.y > base - h) {
    var l = 0.78 - 0.14 * noise2(q * vec2<f32>(400.0, 400.0 * aspect));
    if (q.x > TOWER_U + half * 0.45) { l = 0.48; }
    if (abs(q.x - TOWER_U + 0.006) < 0.007 && q.y > base - 0.02) { l = 0.1; }
    return tone(l, STONE_DYE);
  }
  return tone(-1.0, STONE_DYE);
}

// A scatter of round bushes on a grid of cells, one in some cells: (cover, light) where q falls on one,
// lit from the upper left, darkest on the side away and at the foot.
fn bushes(q: vec2<f32>, aspect: f32, cells: f32, keep: f32) -> vec2<f32> {
  let g = q * vec2<f32>(cells, cells * aspect * 0.55);
  let c = floor(g);
  var best = vec2<f32>(0.0, 0.0);
  for (var j = -1; j <= 1; j = j + 1) {
    for (var i = -1; i <= 1; i = i + 1) {
      let n = c + vec2<f32>(f32(i), f32(j));
      if (hash2(n) > keep) { continue; }
      let centre = n + vec2<f32>(hash2(n + 3.1), hash2(n + 5.7)) * 0.6 + 0.2;
      let r = 0.22 + 0.2 * hash2(n + 9.3);
      let d = (g - centre) * vec2<f32>(1.0, 1.6);
      let e = length(d) / r + 0.25 * (noise2(g * 6.0) - 0.5);
      if (e < 1.0) {
        let lit = clamp(0.5 - 0.5 * (d.x + d.y) / r, 0.0, 1.0);
        best = vec2<f32>(1.0, 0.18 + 0.36 * lit * (1.0 - e * 0.5));
      }
    }
  }
  return best;
}

fn floor_of_valley(q: vec2<f32>, aspect: f32) -> Tone {
  // below the last terrace: scrub and small oaks down to the railway on its walled bed, then the wadi's
  // gravel and the bushes along it
  let y = q.y - RAIL - 0.008 * sin(q.x * 3.0 + 0.5);
  let scrub = fbm(q * vec2<f32>(34.0, 34.0 * aspect));
  if (y < -0.004) {
    var l = 0.74 - 0.1 * fbm(q * vec2<f32>(110.0, 110.0 * aspect));
    let b = bushes(q, aspect, 34.0, 0.3 + 0.4 * smoothstep(0.4, 0.7, scrub));
    // each bush's shadow cast down-right on the ground
    let sh = bushes(q - vec2<f32>(0.006, 0.004), aspect, 34.0, 0.3 + 0.4 * smoothstep(0.4, 0.7, scrub));
    l = l * (1.0 - 0.25 * sh.x * (1.0 - b.x));
    l = mix(l, b.y, b.x);
    return tone(l, mix(SOIL_DYE, vec3<f32>(0.62, 0.86, 0.56), b.x));
  }
  if (y < 0.006) {
    // the ballast, the sleepers, the two rails
    var l = 0.70 - 0.16 * hash2(floor(q * vec2<f32>(520.0, 520.0 * aspect)));
    if (fract(q.x * 80.0) < 0.32 && abs(y - 0.001) < 0.0035) { l = 0.32; }
    if (abs(y + 0.0015) < 0.0007 || abs(y - 0.0035) < 0.0007) { l = 0.12; }
    return tone(l, vec3<f32>(0.95, 0.92, 0.85));
  }
  if (y < 0.026) {
    // the bed's retaining wall, dressed stone
    let st = wall_stones(q, RAIL + 0.006, aspect, 31.0, 0.02);
    return tone(st, STONE_DYE);
  }
  // the wadi: pale gravel, its stones, oleander and bramble dark along the bed
  var l = 0.80 - 0.1 * fbm(q * vec2<f32>(70.0, 70.0 * aspect));
  if (hash2(floor(q * vec2<f32>(200.0, 200.0 * aspect))) > 0.9) { l = l - 0.2; }
  let b = bushes(q, aspect, 40.0, 0.45);
  l = mix(l, b.y, b.x);
  return tone(l, mix(vec3<f32>(1.0, 0.94, 0.82), vec3<f32>(0.62, 0.86, 0.56), b.x));
}

fn day_scene(q: vec2<f32>, aspect: f32, k: f32) -> Tone {
  let p = pool(q, aspect);
  if (p.lum >= 0.0) { return p; }
  let b = small_buildings(q, aspect);
  if (b.lum >= 0.0) { return b; }
  if (q.y >= riser(0.0, q.x)) {
    let g = ground(q, aspect, k);
    if (g.lum >= 0.0) { return g; }
    return floor_of_valley(q, aspect);
  }
  let h = house_at(q, k, aspect);
  if (h.lum >= 0.0) { return h; }
  // the slope the village stands on, the near ridge, the far ridge, the sky (blank and pale, as blue
  // light printed on the plates of the day)
  let far = ridge(q.x, 0.0);
  let near = ridge(q.x + 0.3, 1.0);
  if (q.y > near) {
    return tone(0.70 - 0.14 * fbm(q * vec2<f32>(110.0, 110.0 * aspect)), SOIL_DYE);
  }
  if (q.y > far) {
    return tone(0.80 - 0.05 * fbm(q * vec2<f32>(40.0, 40.0 * aspect)) - 0.04 * (q.y - far) / 0.05, HILL_DYE);
  }
  return tone(0.93 - 0.08 * (1.0 - q.y / far), SKY_DYE);
}

// Sepia: the toned plate's warm black through to its clear glass.
fn sepia(l: f32) -> vec3<f32> {
  let x = clamp(l, 0.0, 1.0);
  let lo = vec3<f32>(0.13, 0.08, 0.05);
  let mid = vec3<f32>(0.60, 0.44, 0.29);
  let hi = vec3<f32>(0.99, 0.95, 0.86);
  return select(mix(mid, hi, (x - 0.5) * 2.0), mix(lo, mid, x * 2.0), x < 0.5);
}

// The photograph the dyes go over: Raad's view camera across the valley, printed on glass. The air between
// lens and village pales and flattens what is far; the print's tones are never quite even (the light over
// the hillside, the emulsion's own unevenness); its toe and shoulder roll off the blacks and whites.
fn photograph(l: f32, q: vec2<f32>, aspect: f32) -> f32 {
  if (l < 0.0) { return l; }
  let far = 1.0 - smoothstep(0.12, 0.75, q.y);
  var x = mix(l, 0.80, 0.42 * far);
  x = x + 0.07 * (fbm(q * vec2<f32>(5.0, 5.0 * aspect)) - 0.5) + 0.03 * (noise2(q * vec2<f32>(60.0, 60.0 * aspect)) - 0.5);
  // the toe and shoulder
  return 0.04 + 0.92 * smoothstep(-0.1, 1.08, x);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let half = u.size.y * 0.5;
  let night = px.y >= half;
  let q = vec2<f32>(px.x / u.size.x, (px.y - select(0.0, half, night)) / half);
  let aspect = half / u.size.x;
  let k = u.p0.z;
  var t = day_scene(q, aspect, k);
  t.lum = photograph(t.lum, q, aspect);
  if (!night) {
    // the colourist's dyes, thin washes over the print: they take on the light parts, vanish in the dark
    // laid by brush, a little off the print's lines and a little uneven, as a colourist's washes are:
    // each wash is the dye of the print a hair up and to the left, its strength wandering
    let off = vec2<f32>(-0.0045, -0.0028) + 0.002 * vec2<f32>(noise2(q * 9.0), noise2(q * 9.0 + 7.0));
    let wash = day_scene(q + off, aspect, k).dye;
    let c = sepia(t.lum);
    let brush = 0.82 + 0.3 * fbm(q * vec2<f32>(14.0, 14.0 * aspect));
    let dyed = c * mix(vec3<f32>(1.0), wash, clamp(brush, 0.0, 1.0) * smoothstep(0.12, 0.6, t.lum));
    return vec4<f32>(dyed, 1.0);
  }
  // the night plate: the same view printed down and washed blue; the sky deep, a glow at the horizon
  var l = t.lum * 0.34 + 0.015;
  if (q.y < ridge(q.x, 0.0) && q.y < riser(0.0, q.x)) {
    l = 0.10 + 0.08 * q.y / HILLS;
  }
  let c = mix(vec3<f32>(0.02, 0.03, 0.08), vec3<f32>(0.46, 0.58, 0.86), clamp(l * 1.6, 0.0, 1.0));
  return vec4<f32>(c, 1.0);
}
