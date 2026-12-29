// What lies on the stand (stand.rs): gouache brushed on the board, cuttings of colour magazines (four
// halftone screens: cyan, magenta, yellow and black at their usual angles) and of newspapers (one black
// screen, coarser, on greyer paper), the white core along a torn edge, and the cels' flat paint.
// The photographs the cuttings carry are made here: leaves, wet rock, water, moss, a column of type.

struct U { size: vec2<f32>, ppp: f32, drawing: f32 };
@group(0) @binding(0) var<uniform> u: U;

struct VI {
  @location(0) pos: vec2<f32>,
  @location(1) sheet: vec2<f32>,
  @location(2) col: vec4<f32>,
  @location(3) look: vec4<f32>,
};
struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) sheet: vec2<f32>,
  @location(1) col: vec4<f32>,
  @location(2) @interpolate(flat) look: vec4<f32>,
};

@vertex fn vs_main(v: VI) -> VO {
  var o: VO;
  let c = v.pos / u.size * 2.0 - 1.0;
  o.pos = vec4<f32>(c.x, -c.y, 0.0, 1.0);
  o.sheet = v.sheet;
  o.col = v.col;
  o.look = v.look;
  return o;
}

fn h2(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(q: vec2<f32>) -> f32 {
  let i = floor(q);
  let f = fract(q);
  let s = f * f * (3.0 - 2.0 * f);
  let a = h2(i);
  let b = h2(i + vec2<f32>(1.0, 0.0));
  let c = h2(i + vec2<f32>(0.0, 1.0));
  let d = h2(i + vec2<f32>(1.0, 1.0));
  return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}
fn fbm(q: vec2<f32>) -> f32 {
  return 0.5 * vnoise(q) + 0.28 * vnoise(q * 2.1 + 3.7) + 0.14 * vnoise(q * 4.3 + 9.1) + 0.08 * vnoise(q * 8.7);
}

// The photograph a cutting was cut from, at sheet point q (points), as the colour it printed.
fn photo(q: vec2<f32>, what: i32, near: f32, seed: f32, tint: vec3<f32>) -> vec3<f32> {
  let z = q / (6.0 + 10.0 * near);
  let s = vec2<f32>(seed * 3.1, seed * 1.7);
  if (what == 0) {
    // leaves: crowns of light and dark, a sunlit top to each clump
    let a = fbm(z + s);
    let b = vnoise(z * 3.3 + s);
    let lit = smoothstep(0.35, 0.75, a + 0.35 * (b - 0.5));
    let dark = vec3<f32>(0.06, 0.16, 0.07);
    let mid = vec3<f32>(0.22, 0.42, 0.16);
    let sun = vec3<f32>(0.62, 0.72, 0.3);
    var c = mix(dark, mid, lit);
    c = mix(c, sun, smoothstep(0.62, 0.9, a + 0.2 * b));
    return c * tint;
  }
  if (what == 1) {
    // wet rock: dark basalt in ledges, wet sheen in streaks running down
    let a = fbm(z * vec2<f32>(1.0, 2.6) + s);
    let ledge = smoothstep(0.45, 0.5, fract(z.y * 0.35 + 0.6 * a));
    let streak = smoothstep(0.6, 0.85, vnoise(vec2<f32>(z.x * 2.5, z.y * 0.25) + s));
    var c = mix(vec3<f32>(0.09, 0.08, 0.07), vec3<f32>(0.33, 0.28, 0.22), a);
    c = c * (0.75 + 0.35 * ledge) + streak * 0.12;
    return c * tint;
  }
  if (what == 2) {
    // water: white falling streaks over brown
    let a = vnoise(vec2<f32>(z.x * 3.0, z.y * 0.3) + s);
    let b = fbm(z + s);
    return mix(vec3<f32>(0.55, 0.45, 0.32), vec3<f32>(0.95, 0.93, 0.88), smoothstep(0.3, 0.7, a + 0.3 * b)) * tint;
  }
  if (what == 4) {
    // moss and ferns on the wet wall
    let a = fbm(z * 1.6 + s);
    return mix(vec3<f32>(0.1, 0.2, 0.08), vec3<f32>(0.4, 0.55, 0.18), smoothstep(0.3, 0.8, a)) * tint;
  }
  // a column of type: lines of words, a paragraph's gap now and then
  let line = floor(q.y / 2.6);
  let in_line = smoothstep(0.35, 0.55, fract(q.y / 2.6)) * (1.0 - smoothstep(0.85, 0.98, fract(q.y / 2.6)));
  let word = step(0.22, h2(vec2<f32>(floor(q.x / (2.0 + 2.5 * h2(vec2<f32>(line, seed)))), line + seed)));
  let para = step(0.08, h2(vec2<f32>(floor(line / 7.0), seed + 5.0)));
  let ink = in_line * word * para * (0.55 + 0.25 * vnoise(q * 1.7));
  return vec3<f32>(1.0 - ink);
}

// One halftone screen: the dot at this pixel for an ink of strength v, the screen `cell` points across
// turned `a` radians.
fn screen(q: vec2<f32>, v: f32, cell: f32, a: f32, aa: f32) -> f32 {
  let r = mat2x2<f32>(cos(a), sin(a), -sin(a), cos(a)) * q / cell;
  let d = length(fract(r) - 0.5);
  let rad = sqrt(clamp(v, 0.0, 1.0) / 3.1416) * 1.05;
  return 1.0 - smoothstep(rad - aa / cell, rad + aa / cell, d);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let q = i.sheet / u.ppp;
  // derivatives first, outside any branch (Chrome's compiler refuses them in one)
  let aa = max(length(fwidth(q)), 0.05) * 0.7;
  let kind = i32(i.look.x + 0.5);
  let seed = i.look.y;
  var c = i.col.rgb;
  var a = i.col.a;
  if (kind == 0) {
    // cel paint: flat, a faint unevenness where the brush laid it thicker or thinner on the back
    let m = vnoise(q * vec2<f32>(0.08, 0.35) + seed) - 0.5;
    c = c * (1.0 + 0.035 * m);
  } else if (kind == 1) {
    // gouache: opaque, matte, in strokes along the sheet's x with the brush's ridges
    let stroke = vnoise(vec2<f32>(q.x * 0.025, q.y * 0.32) + seed) - 0.5;
    let ridge = vnoise(vec2<f32>(q.x * 0.12, q.y * 1.9) + seed * 2.0) - 0.5;
    let grain = h2(floor(q * 1.3) + seed) - 0.5;
    c = c * (1.0 + 0.07 * stroke + 0.04 * ridge + 0.02 * grain);
  } else if (kind == 2) {
    // a magazine photograph in four screens on white coated paper; each magazine prints a little
    // differently (its tint, its weight of ink)
    // each cutting from a different magazine: its own cast and weight of ink
    let tint3 = vec3<f32>(h2(vec2<f32>(seed, 3.1)), h2(vec2<f32>(seed, 5.3)), h2(vec2<f32>(seed, 7.7))) - 0.5;
    let p = clamp(photo(q, i32(i.look.z + 0.5), i.look.w, seed, c) * (1.0 + 0.28 * tint3), vec3<f32>(0.0), vec3<f32>(1.0));
    let k = 1.0 - max(p.r, max(p.g, p.b));
    let cmy = (1.0 - p - k) / max(1.0 - k, 0.001);
    let cell = 1.7;
    let dc = screen(q, cmy.r, cell, 0.2618, aa);
    let dm = screen(q, cmy.g, cell, 1.309, aa);
    let dy = screen(q, cmy.b, cell, 0.0, aa);
    let dk = screen(q, k * 0.85, cell, 0.7854, aa);
    var o = vec3<f32>(0.96, 0.95, 0.92);
    o = o * mix(vec3<f32>(1.0), vec3<f32>(0.0, 0.62, 0.92), dc);
    o = o * mix(vec3<f32>(1.0), vec3<f32>(0.9, 0.08, 0.55), dm);
    o = o * mix(vec3<f32>(1.0), vec3<f32>(1.0, 0.92, 0.05), dy);
    o = o * mix(vec3<f32>(1.0), vec3<f32>(0.1, 0.1, 0.12), dk);
    // at the camera's distance the screens mostly melt into the colour they make
    c = mix(o, p, 0.3);
  } else if (kind == 3) {
    // newsprint: greyer, yellowing paper, one coarse black screen at 45 degrees
    let what = i32(i.look.z + 0.5);
    let p = photo(q, what, i.look.w, seed, vec3<f32>(1.0));
    let paper = c * (0.97 + 0.03 * vnoise(q * 0.3 + seed));
    if (what == 3) {
      c = paper * mix(1.0, 0.18, 1.0 - p.r);
    } else {
      let v = 1.0 - dot(p, vec3<f32>(0.3, 0.59, 0.11));
      let d = screen(q, v * 0.95, 1.9, 0.7854, aa);
      c = mix(paper, vec3<f32>(0.12, 0.11, 0.1), d * 0.92);
      c = mix(c, paper * (1.0 - v * 0.8), 0.35);
    }
  } else if (kind == 4) {
    // the white core of torn paper, its fibres catching the light
    let f = vnoise(q * vec2<f32>(2.5, 0.6) + seed) - 0.5;
    c = c * (1.0 + 0.05 * f);
  } else if (kind == 5) {
    // dry brush: paint that skipped over the cel in streaks along the stroke
    let s = vnoise(vec2<f32>(q.x * 0.06, q.y * 0.9) + seed) * 0.7 + vnoise(q * vec2<f32>(0.2, 2.4) + seed * 3.0) * 0.3;
    a = a * smoothstep(0.28, 0.5, s);
  } else if (kind == 6) {
    // airbrush: falling off to nothing at its edge, in a fine speckle of droplets
    let r = i.sheet / max(vec2<f32>(i.look.z, i.look.z * i.look.w), vec2<f32>(1.0));
    let fall = 1.0 - smoothstep(0.15, 1.0, length(r));
    let speck = 0.75 + 0.25 * h2(floor(i.sheet / max(u.ppp * 0.6, 1.0)) + seed);
    a = a * fall * speck;
  } else if (kind == 7) {
    // tissue: the paper's fibres in clouds and streaks, thicker here and thinner there
    let fib = fbm(q * vec2<f32>(0.09, 0.22) + seed) * 0.7 + vnoise(q * vec2<f32>(0.6, 1.8) + seed * 2.0) * 0.3;
    a = a * (0.7 + 0.55 * fib);
    c = c * (0.96 + 0.06 * fib);
  }
  return vec4<f32>(c * a, a);
}
