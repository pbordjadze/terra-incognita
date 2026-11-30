// The black-and-white positive and its stencils, drawn at half size into three targets at once:
// print (r: the grey the orthochromatic stock gives, g: depth in metres), and the six stencils' coverage
// (mask0: carmine, green, blue, yellow; mask1: amber, gold). Orthochromatic stock saw blue and green but not
// red, so the traps' red insides print dark, the sky white, the yellow pitchers darkish.

struct U {
  size: vec4<f32>,
  cam: vec4<f32>,
  eye: vec4<f32>,
  right: vec4<f32>,
  up: vec4<f32>,
  fwd: vec4<f32>,
  film: vec4<f32>,
  reg: array<vec4<f32>, 3>,
  dens: vec4<f32>,
  dens2: vec4<f32>,
  misc: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;

struct Out {
  @location(0) print: vec4<f32>,
  @location(1) mask0: vec4<f32>,
  @location(2) mask1: vec4<f32>,
};

@vertex fn vs_full(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

fn h21(p: vec2<f32>) -> f32 {
  var q = fract(p * vec2<f32>(123.34, 456.21));
  q = q + dot(q, q + 45.32);
  return fract(q.x * q.y);
}

fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  let a = h21(i);
  let b = h21(i + vec2<f32>(1.0, 0.0));
  let c = h21(i + vec2<f32>(0.0, 1.0));
  let d = h21(i + vec2<f32>(1.0, 1.0));
  return mix(mix(a, b, w.x), mix(c, d, w.x), w.y);
}

fn fbm(p: vec2<f32>) -> f32 {
  return 0.5 * vnoise(p) + 0.3 * vnoise(p * 2.03 + 7.1) + 0.2 * vnoise(p * 4.1 + 3.7);
}

// The savanna beyond the plants: the sky, the longleaf pines and the far wiregrass above the horizon,
// the sand with its sphagnum and fallen needles below.
@fragment fn fs_bg(@builtin(position) fc: vec4<f32>) -> Out {
  let px = fc.xy * (u.size.x / u.size.z);
  let ray = normalize(u.fwd.xyz + u.right.xyz * ((px.x - u.cam.y) / u.cam.x)
    + u.up.xyz * ((u.cam.z - px.y) / u.cam.x));
  var o: Out;
  o.mask0 = vec4<f32>(0.0);
  o.mask1 = vec4<f32>(0.0);
  let t = u.eye.w;
  if (ray.y > -0.002) {
    // above the horizon: how high (radians, roughly)
    let el = ray.y;
    let az = atan2(ray.x, ray.z);
    var lum = 0.95 - 0.06 * el;
    var depth = 30.0;
    var sky = 1.0;
    // the longleaf pines, far: straight trunks, their crowns high in tufts
    for (var k = 0; k < 3; k = k + 1) {
      let kf = f32(k);
      let dist = 900.0 + 700.0 * kf;
      let x = az * dist / 160.0 + kf * 3.17;
      let cell = floor(x);
      let fx = fract(x) - 0.5 - (h21(vec2<f32>(cell, kf)) - 0.5) * 0.6;
      let present = step(0.35, h21(vec2<f32>(cell, kf + 9.0)));
      let trunk_w = (0.05 - 0.01 * kf) * (0.7 + 0.6 * h21(vec2<f32>(cell, kf + 3.0)));
      let crown = 0.12 + 0.08 * h21(vec2<f32>(cell, kf + 5.0)) - 0.02 * kf;
      let soft = 0.04;
      let tr = (1.0 - smoothstep(trunk_w, trunk_w + soft, abs(fx))) * present * step(el, crown + 0.02);
      let cn = fbm(vec2<f32>(az * dist / 25.0, el * dist / 25.0) + kf * 11.0);
      let cr = smoothstep(0.42, 0.6, cn) * present * smoothstep(crown - 0.05, crown, el)
        * (1.0 - smoothstep(crown + 0.08, crown + 0.14, el)) * (1.0 - smoothstep(0.25, 0.5, abs(fx)));
      let g = 0.42 + 0.12 * kf;
      let a = max(tr, cr);
      lum = mix(lum, g, a);
      sky = sky * (1.0 - a);
      o.mask0.y = max(o.mask0.y, cr * 0.9);
      if (a > 0.5) { depth = dist / 100.0; }
    }
    // the far wiregrass and saw palmetto, a pale band at the horizon
    let band = 0.035 + 0.02 * fbm(vec2<f32>(az * 30.0, 1.0));
    let grass = 1.0 - smoothstep(band - 0.012, band, el);
    let streak = vnoise(vec2<f32>(az * 900.0, el * 40.0));
    lum = mix(lum, 0.62 + 0.18 * streak, grass);
    sky = sky * (1.0 - grass);
    o.mask0.y = max(o.mask0.y, grass);
    o.mask0.z = sky;
    o.print = vec4<f32>(lum, depth, 0.0, 1.0);
    return o;
  }
  // the ground: where the ray meets the sand
  let k = -u.eye.y / ray.y;
  let g = u.eye.xyz + ray * k;
  let depth_cm = dot(g - u.eye.xyz, u.fwd.xyz);
  let q = g.xz;
  var lum = 0.6 + 0.08 * fbm(q * 0.9);
  // sphagnum and dark peat in patches, thicker about the rosettes
  let moss = smoothstep(0.45, 0.62, fbm(q * 0.35 + 4.0));
  let near_hero = 1.0 - smoothstep(2.0, 5.5, length(q - vec2<f32>(0.4, 2.6)));
  let m = max(moss, near_hero * 0.8);
  let tufts = vnoise(q * 9.0);
  lum = mix(lum, 0.33 + 0.12 * tufts, m);
  // the sand's grains catching the sun
  // (white quartz sand: fine grains, and coarser ones a few millimetres across that catch the light)
  lum = lum + 0.07 * (h21(floor(q * 40.0)) - 0.5) * (1.0 - m);
  let coarse = h21(floor(q * 7.0) + 0.5);
  let cf = fract(q * 7.0) - 0.5;
  lum = lum + (1.0 - m) * step(0.93, coarse) * (1.0 - smoothstep(0.12, 0.25, length(cf))) * (0.28 * h21(floor(q * 7.0) + 9.0) - 0.08);
  // fallen needles, criss-crossing
  // each 3 cm cell may hold one needle, lying at its own angle, so they never line up
  for (var j = 0; j < 3; j = j + 1) {
    let qq = q / 3.0 + vec2<f32>(f32(j) * 0.37, f32(j) * 0.71);
    let cell = floor(qq);
    let f = fract(qq) - 0.5;
    let a = h21(cell + 7.1 * f32(j)) * 6.2832;
    let dir = vec2<f32>(cos(a), sin(a));
    let along = dot(f, dir);
    let across = dot(f, vec2<f32>(-dir.y, dir.x));
    let len = 0.25 + 0.2 * h21(cell + 3.3);
    let on = step(0.55, h21(cell + 13.0 * f32(j) + 1.0))
      * (1.0 - smoothstep(0.006, 0.016, abs(across)))
      * (1.0 - smoothstep(len - 0.04, len, abs(along)));
    lum = mix(lum, 0.3, on * 0.6);
  }
  // the far ground fades into the haze toward the grass
  let haze = smoothstep(60.0, 400.0, depth_cm);
  lum = mix(lum, 0.7, haze);
  o.print = vec4<f32>(lum, depth_cm / 100.0, 0.0, 1.0);
  return o;
}

struct VIn {
  @location(0) pos: vec3<f32>,
  @location(1) lum: f32,
  @location(2) alt: f32,
  @location(3) uv: vec2<f32>,
  @location(4) mat: f32,
  @location(5) dye: f32,
  @location(6) face: f32,
};

struct VOut {
  @builtin(position) clip: vec4<f32>,
  @location(0) lum: f32,
  @location(1) alt: f32,
  @location(2) uv: vec2<f32>,
  @location(3) @interpolate(flat) mat: f32,
  @location(4) @interpolate(flat) dye: f32,
  @location(5) face: f32,
  @location(6) depth: f32,
};

@vertex fn vs_mesh(v: VIn) -> VOut {
  var o: VOut;
  let x = v.pos.x / u.size.x * 2.0 - 1.0;
  let y = 1.0 - v.pos.y / u.size.y * 2.0;
  o.clip = vec4<f32>(x, y, clamp(v.pos.z / 400.0, 0.0, 1.0), 1.0);
  o.lum = v.lum;
  o.alt = v.alt;
  o.uv = v.uv;
  o.mat = v.mat;
  o.dye = v.dye;
  o.face = v.face;
  o.depth = v.pos.z;
  return o;
}

fn dye_masks(d: i32, o: ptr<function, Out>) {
  if (d == 1) { (*o).mask0.x = 1.0; }
  if (d == 2) { (*o).mask0.y = 1.0; }
  if (d == 3) { (*o).mask0.z = 1.0; }
  if (d == 4) { (*o).mask0.w = 1.0; }
  if (d == 5) { (*o).mask1.x = 1.0; }
  if (d == 6) { (*o).mask1.y = 1.0; }
}

@fragment fn fs_mesh(v: VOut) -> Out {
  var o: Out;
  o.mask0 = vec4<f32>(0.0);
  o.mask1 = vec4<f32>(0.0);
  var lum = v.lum;
  var d = i32(v.dye + 0.5);
  let m = i32(v.mat + 0.5);
  if (m == 1) {
    // a lobe: the inner face red with its digestive glands, the rim band green; the outer face green
    let s = v.uv.x;
    let rho = v.uv.y;
    if (v.face > 0.0) {
      let g = vec2<f32>(s * 26.0, rho * 13.0);
      let gl = h21(floor(g));
      let dotm = 1.0 - smoothstep(0.18, 0.32, length(fract(g) - 0.5));
      lum = lum * (1.0 - 0.28 * dotm * step(0.35, gl));
      // deepest at the midrib, paler toward the margin; the midrib itself a dark seam
      lum = lum * (0.62 + 0.5 * rho) * (1.0 - 0.35 * (1.0 - smoothstep(0.0, 0.05, rho)));
      if (rho > 0.87) {
        // the margin: a pale band, its outer edge a fine dark lip
        lum = v.lum * 1.55 * (1.0 - 0.4 * smoothstep(0.96, 1.0, rho));
        if (d == 10) { d = 2; }
      } else if (d == 10) {
        d = 1;
      }
    } else {
      lum = v.alt * (0.92 + 0.08 * sin(rho * 40.0 + s * 3.0));
      if (d == 10) { d = 2; }
    }
  } else if (m == 2) {
    // a body: a dull shine
    let r2 = dot(v.uv, v.uv);
    let hl = exp(-dot(v.uv - vec2<f32>(0.25, -0.45), v.uv - vec2<f32>(0.25, -0.45)) * 6.0);
    lum = lum * (1.0 - 0.3 * r2) + 0.35 * hl;
  } else if (m == 4) {
    // a petal: white, veined
    let r = length(v.uv);
    lum = lum - 0.08 * smoothstep(0.6, 1.0, r) - 0.05 * (0.5 + 0.5 * sin(atan2(v.uv.y, v.uv.x) * 9.0));
  }
  o.print = vec4<f32>(clamp(lum, 0.0, 1.0), v.depth / 100.0, 0.0, 1.0);
  dye_masks(d, &o);
  return o;
}
