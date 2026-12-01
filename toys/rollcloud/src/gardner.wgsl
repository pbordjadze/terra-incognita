// The image generator: every pixel of a low, period raster (480 across, as Gardner's 640 x 480 frames
// turned on end), drawn as Grumman's was. Each subframe (a tile of the raster) holds the list of the
// ellipsoids whose image falls on it, nearest first (US 4,677,576: object processors, subframe bit
// maps); for each, the ray meets the quadric surface; Gardner's texturing function at that point of the
// surface modulates its shading and, against thresholds that fall from its middle to its limb, its
// translucence (1984, 1985); what shows through is added behind, rank by rank, as the patent's
// translucence buffer does; behind everything, the sky plane and the ground plane.

struct Frame {
  right: vec4<f32>,
  up: vec4<f32>,
  fwd: vec4<f32>,
  // the camera: x, y (along the rolls, wrapped), z, and the wave's time (s)
  cam: vec4<f32>,
  // the raster: width, height, tan of the half angles
  screen: vec4<f32>,
  // toward the sun (unit), and its elevation's light (0..1)
  sun: vec4<f32>,
  // the ground under the camera (its own frame: x, y), a pixel's angle (rad), ellipsoids
  ground: vec4<f32>,
  // subframes across, down, their size in pixels, and how deep the eye is in cloud (0..1)
  tiles: vec4<f32>,
};

struct Ell {
  c: vec4<f32>,
  m0: vec4<f32>,
  m1: vec4<f32>,
  m2: vec4<f32>,
  tex: vec4<f32>,
  col: vec4<f32>,
  thr: vec4<f32>,
};

@group(0) @binding(0) var<uniform> f: Frame;
@group(0) @binding(1) var<uniform> ells: array<Ell, 192>;
@group(0) @binding(2) var<storage, read> heads: array<vec2<u32>>;
@group(0) @binding(3) var<storage, read> items: array<u32>;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };

@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

const PI: f32 = 3.14159265;
// the cloud's first texture frequency (rad/m), and the arc length per radian round a roll that closes
// three of its waves (their y frequency is 0.87 of it)
const W_CLOUD: f32 = 6.2832 / 1000.0;
const ROUND: f32 = 3.0 / (W_CLOUD * 0.87);
// the texture is drawn out along the roll, which is seen end-on and so foreshortened
const ALONG: f32 = 0.6;
const FOG: vec3<f32> = vec3<f32>(0.93, 0.92, 0.90);

// Gardner's texturing function, as the patent's TEXTURE routine computes it: two sums of sines, one in
// x and one in y, multiplied (the product of sums, "more natural looking patterns than ... a sum of
// products"); each sine's phase shifted by the other sum's previous sine and by a sine in z; the
// frequencies doubling and the weights falling by about 0.707 a term (1984: "frequencies increase by
// a factor of approximately 2 and ... amplitudes decrease by a factor of approximately one half the
// square root of 2"); a term past the raster's sampling limit dropped, which is all its antialiasing.
// p: the point (m), w1: the first frequency (rad/m), wmax: the cutoff, toff: the offset (contrast).
fn texture(p: vec3<f32>, w1: f32, wmax: f32, toff: f32) -> f32 {
  let w0 = w1 / PI;
  var sxi = sin(w0 * p.x);
  // (the y seed at the first term's own frequency, so that a whole number of its waves can close round
  // the roll)
  var syi = sin(w1 * 0.87 * p.y);
  var sx = 0.0;
  var sy = 0.0;
  var csum = 0.0;
  var w = w1;
  var c = 1.0;
  for (var i = 0; i < 7; i = i + 1) {
    // the patent's cutoff: no frequency the raster cannot hold
    if (w > wmax) { break; }
    let wy = w * 0.87;
    let szi = sin(w * 0.61 * p.z + f32(i) * 1.7);
    let ay = wy * p.y + 0.9 * sxi + 0.6 * szi;
    let ax = w * p.x + 0.9 * syi + 0.6 * szi;
    syi = sin(ay);
    sxi = sin(ax);
    sx = sx + c * sxi;
    sy = sy + c * syi;
    csum = csum + c;
    w = w * 2.0;
    c = c * 0.707;
  }
  if (csum <= 0.0) { return 0.5; }
  let t0 = toff * csum;
  return (sx + t0) * (sy + t0) / ((csum + t0) * (csum + t0));
}

fn haze_colour(d: vec3<f32>) -> vec3<f32> {
  let h = normalize(vec3<f32>(d.xy, 0.0) + vec3<f32>(1e-5, 0.0, 0.0));
  let sh = normalize(vec3<f32>(f.sun.xy, 0.0));
  let toward = pow(max(dot(h, sh), 0.0), 3.0);
  return mix(vec3<f32>(0.70, 0.66, 0.70), vec3<f32>(0.96, 0.76, 0.56), toward);
}

// The period's sky: no scattering model, one smooth ramp from the horizon's haze to the zenith's blue;
// a flat sun disc; and Gardner's sky plane over it (1984, Fig. 7).
fn sky(d: vec3<f32>) -> vec3<f32> {
  let e = max(d.z, 0.0);
  let horizon = haze_colour(d);
  let zenith = vec3<f32>(0.36, 0.47, 0.70);
  var col = mix(horizon, zenith, pow(e, 0.5));
  let s = max(dot(d, f.sun.xyz), 0.0);
  // the sun: a disc of one colour, a little more than its true half a degree, as a raster would draw it
  if (s > 0.99985) { return vec3<f32>(1.0, 0.95, 0.80); }
  // Gardner's sky plane: a level far overhead, textured, its dark regions let through (1984, Fig. 7)
  if (d.z > 0.02) {
    let t = (6500.0 - f.cam.z) / d.z;
    let p = t * d.xy + f.cam.xy;
    let foot = t * f.ground.z / max(d.z, 0.05);
    let tx = texture(vec3<f32>(p.x * 0.6, p.y, 0.0), 6.2832 / 14000.0, PI / foot, 1.2);
    let a = clamp((tx - 0.40) / 0.08, 0.0, 1.0) * exp(-t / 60000.0);
    let lit = mix(vec3<f32>(0.80, 0.74, 0.80), vec3<f32>(1.0, 0.82, 0.66), sq(s));
    col = mix(col, lit, a * 0.6);
  }
  return col;
}

fn hash2(p: vec2<f32>) -> f32 {
  return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

// The ground plane: flat-shaded polygons, as the period's image generators drew terrain, over the Gulf
// country: grass and scrub flats inland, already patched with saltpan round Burketown; toward the Gulf,
// to the northeast, the bare grey-green
// saltpans and mudflats cut by tidal channels; then the Gulf itself.
fn ground(d: vec3<f32>) -> vec3<f32> {
  let t = f.cam.z / max(-d.z, 1e-5);
  let p = t * d.xy;
  let g = p + f.ground.xy;
  // north (the render frame's x is northeast, y northwest): the coast runs east-west, a vertex every 6 km
  // (the coast runs along y, northwest, so that it never meets the rolls' wrap along y; a vertex every
  // 6 km)
  let east = g.y;
  let e6 = east / 6000.0;
  let k = floor(e6);
  let coast = 15000.0 + mix(hash2(vec2<f32>(k, 3.0)), hash2(vec2<f32>(k + 1.0, 3.0)), e6 - k) * 3000.0;
  let north = g.x;
  let n = north - floor(north / 200000.0) * 200000.0;
  let light = 0.80 + 0.2 * f.sun.z * 4.0;
  var col: vec3<f32>;
  let foot = t * f.ground.z / max(-d.z, 0.03);
  let tex = texture(vec3<f32>(g.x, g.y, 0.0), 6.2832 / 6000.0, PI / foot, 1.4);
  // a triangle of a grid 1.8 km a side far off and 450 m near (the image generator's two levels of
  // detail), the diagonal turned by chance; one colour a triangle
  var cell_m = 1800.0;
  if (t < 5000.0) { cell_m = 450.0; }
  let q = g / cell_m;
  let cell = floor(q);
  let fr = q - cell;
  var side = 0.0;
  if (hash2(cell) > 0.5) {
    if (fr.x > fr.y) { side = 1.0; }
  } else {
    if (fr.x + fr.y > 1.0) { side = 1.0; }
  }
  let h = hash2(cell * 1.37 + vec2<f32>(side * 7.1, side * 3.3));
  if (n > coast && n < coast + 120000.0) {
    // the Gulf: shallow, brown-grey at dawn
    col = vec3<f32>(0.46, 0.50, 0.56) * (0.85 + 0.3 * tex);
  } else if (n > coast - 8000.0 && n < coast + 120000.0 - 1.0) {
    // the saltpans and mudflats: pale grey-green and grey, cut by the tidal channels' winding creeks
    var base = vec3<f32>(0.70, 0.71, 0.62);
    if (h < 0.35) { base = vec3<f32>(0.60, 0.63, 0.56); }
    else if (h < 0.5) { base = vec3<f32>(0.78, 0.76, 0.68); }
    col = base * light;
    let w = east / 2600.0 + 0.35 * sin(north / 1700.0) + 0.2 * sin(north / 610.0 + east / 3900.0);
    let creek = abs(fract(w) - 0.5);
    let width = 0.012 + 0.03 * clamp((n - (coast - 8000.0)) / 8000.0, 0.0, 1.0);
    if (creek < width) { col = vec3<f32>(0.40, 0.45, 0.50) * light; }
    col = mix(col, col * (0.8 + 0.4 * tex), 0.3);
  } else {
    var base = vec3<f32>(0.62, 0.52, 0.36);
    if (h < 0.12) { base = vec3<f32>(0.70, 0.71, 0.62); }
    else if (h < 0.22) { base = vec3<f32>(0.47, 0.45, 0.33); }
    else if (h < 0.42) { base = vec3<f32>(0.68, 0.58, 0.40); }
    else if (h < 0.55) { base = vec3<f32>(0.70, 0.66, 0.58); }
    else if (h < 0.64) { base = vec3<f32>(0.56, 0.53, 0.46); }
    col = base * light * 0.85;
    // the flats' own creeks, fewer and narrower than the tidal ones
    let w2 = east / 3700.0 + 0.4 * sin(north / 2300.0) + 0.25 * sin(north / 830.0 + east / 5100.0);
    if (abs(fract(w2) - 0.5) < 0.006 + 0.004 * h) { col = vec3<f32>(0.36, 0.40, 0.42) * light; }
    // Gardner's ground texture, weighted in
    col = mix(col, col * (0.5 + 1.2 * tex), 0.35);
  }
  let haze = 1.0 - exp(-t / 34000.0);
  return mix(col, haze_colour(d), haze);
}

struct Hit { col: vec3<f32>, op: f32 };

fn shade(e: Ell, d: vec3<f32>) -> Hit {
  var h: Hit;
  h.op = 0.0;
  h.col = vec3<f32>(0.0);
  let o = -e.c.xyz;
  let qo = vec3<f32>(dot(e.m0.xyz, o), dot(e.m1.xyz, o), dot(e.m2.xyz, o));
  let qd = vec3<f32>(dot(e.m0.xyz, d), dot(e.m1.xyz, d), dot(e.m2.xyz, d));
  let a = dot(qd, qd);
  let b = dot(qo, qd);
  let c = dot(qo, qo) - 1.0;
  let disc = b * b - a * c;
  if (disc <= 0.0) { return h; }
  let sq = sqrt(disc);
  let t1 = (-b + sq) / a;
  if (t1 <= 0.5) { return h; }
  let t = max((-b - sq) / a, 0.5);
  // Gardner's limb function: 1 at the middle of the image of the ellipsoid, 0 on its limb curve (the
  // ray's nearest approach to the middle, in the ellipsoid's own unit sphere)
  let g = clamp(1.0 - (c + 1.0 - b * b / a), 0.0, 1.0);
  // an ellipsoid the eye is inside is only a veil, so that in cloud the others' edges and the ground
  // still show through the white
  var veil = 1.0;
  if (c < 0.0 && e.c.w < 0.5) { veil = 0.3; }
  let q = qo + t * qd;
  let n = normalize(e.m0.xyz * q.x + e.m1.xyz * q.y + e.m2.xyz * q.z);
  let p = t * d;
  // the period's lighting: the sky's light from above (Lambert on the up axis), the ground's dim light
  // from below, and the low sun's gold on what faces it
  // the cloud's underside, facing the ground, goes dark: the Morning Glory's shelf
  let up = smoothstep(-0.65, 0.3, n.z);
  let sky_light = mix(vec3<f32>(0.30, 0.30, 0.38), vec3<f32>(1.0, 0.92, 0.78), up);
  // the sun's light wrapped a little round the limb, as a cloud's own scattering would carry it
  let wrap = max(dot(n, f.sun.xyz) * 0.6 + 0.4, 0.0);
  var col = e.col.rgb * (sky_light + vec3<f32>(0.70, 0.46, 0.20) * wrap * up);
  var op = 1.0;
  if (e.c.w < 0.5) {
    // the point in the roll's own turning frame: along the roll, round it (an arc that closes on a
    // whole number of the texture's first waves, turned backward by the spin: up the front, over the
    // top, down the back), and out from its axis
    let rx = p.x - e.tex.x;
    let rz = p.z - e.tex.y;
    let ang = atan2(rz, rx) + e.tex.z;
    let tp = vec3<f32>((p.y + f.cam.y) * ALONG, ang * ROUND, length(vec2<f32>(rx, rz)));
    let foot = t * f.ground.z;
    // five terms at most: broad mottles to an ellipsoid, as his clouds had, never fine fluff
    let tx0 = texture(tp, W_CLOUD, min(PI / foot, W_CLOUD * 16.5), 1.1);
    // near the axis the arc round it crowds its waves into streaks: there the texture fades to its
    // middle value
    let tx = mix(0.32, tx0, smoothstep(120.0, 380.0, tp.z));
    // texture modulating shading: a weighted average of the shading and the texture's value
    col = mix(col, col * (0.45 + 1.4 * tx), e.col.w);
    // and translucence: clear where the texture is under a threshold falling from T1 in the middle
    // to T2 at the limb, over a range D (Gardner 1985); the limb itself always clear, so no ellipsoid
    // shows an edge
    op = clamp((tx - e.thr.x - (e.thr.y - e.thr.x) * (1.0 - g)) / e.thr.z, 0.0, 1.0);
    op = op * smoothstep(0.0, 0.1, g) * veil;
  }
  op = op * e.thr.w;
  let haze = 1.0 - exp(-t / 26000.0);
  h.col = mix(col, haze_colour(d), haze);
  // in cloud, the period's whiteout: everything goes to one flat white, the glider less so
  var fog = f.tiles.w;
  if (e.c.w >= 0.5) { fog = fog * 0.45; }
  h.col = mix(h.col, FOG, fog);
  h.op = op;
  return h;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * f.screen.xy;
  let ndc = vec2<f32>(i.uv.x * 2.0 - 1.0, 1.0 - i.uv.y * 2.0);
  let d = normalize(f.fwd.xyz + f.right.xyz * ndc.x * f.screen.z + f.up.xyz * ndc.y * f.screen.w);
  let tile = vec2<u32>(clamp(px / f.tiles.z, vec2<f32>(0.0), f.tiles.xy - vec2<f32>(1.0)));
  let head = heads[tile.y * u32(f.tiles.x) + tile.x];
  var acc = vec3<f32>(0.0);
  var tr = 1.0;
  let n = min(head.y, 96u);
  for (var k = 0u; k < n; k = k + 1u) {
    let e = ells[min(items[head.x + k], 191u)];
    let h = shade(e, d);
    if (h.op > 0.0) {
      acc = acc + tr * h.op * h.col;
      tr = tr * (1.0 - h.op);
      if (tr < 0.01) { break; }
    }
  }
  var bg: vec3<f32>;
  if (d.z < -0.0005) { bg = ground(d); } else { bg = sky(d); }
  bg = mix(bg, FOG, f.tiles.w);
  return vec4<f32>(acc + tr * bg, 1.0);
}

// a square, written as a product: WGSL's pow is undefined below 0, and NaN there on a phone (ci/regressions.py)
fn sq(x: f32) -> f32 {
  return x * x;
}
