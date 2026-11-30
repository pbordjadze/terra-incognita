// lines: one texel a sample of a scan line. x: the sample along the line, y: the line.
@group(0) @binding(1) var sheet: texture_2d<f32>;
@group(0) @binding(2) var lin: sampler;
@group(0) @binding(3) var site: texture_2d<f32>;

// the reported and the distance-alone shaking at 16 bits, bilinear by hand (packed values can't be filtered)
fn site_at(k: vec2<f32>) -> vec2<f32> {
  let dim = vec2<f32>(textureDimensions(site));
  let uv = clamp(vec2<f32>((k.x - u.sheet.x) / u.sheet.z, (u.sheet.y - k.y) / u.sheet.w), vec2<f32>(0.0), vec2<f32>(1.0));
  let p = uv * dim - 0.5;
  let i = vec2<i32>(floor(p));
  let f = p - floor(p);
  let hi = vec2<i32>(dim) - vec2<i32>(1);
  var v: array<vec2<f32>, 4>;
  for (var n = 0; n < 4; n++) {
    let t = textureLoad(site, clamp(i + vec2<i32>(n % 2, n / 2), vec2<i32>(0), hi), 0) * 255.0;
    v[n] = vec2<f32>(t.r * 256.0 + t.g, t.b * 256.0 + t.a) / 65535.0;
  }
  return mix(mix(v[0], v[1], f.x), mix(v[2], v[3], f.x), f.y);
}

const TAU: f32 = 6.2831853;
const VP: f32 = 6.0;
const VS: f32 = 3.5;
const VR: f32 = 2.8;
const FS5: f32 = 1.1;
const CODA: f32 = 1.6;
const PGV_TOP: f32 = 7.4;
const M_MIN: f32 = 3.0;
const M_MAX: f32 = 7.5;
const SITE_REF: f32 = 1.32;
const ALERT_PGV: f32 = 0.295;

fn pgv(e: f32) -> f32 { return exp2((e * 3.0 - 1.5) * 3.3219281); }

// quake.rs's sums, for the shader: a tear's magnitude from its length, the median shaking (NGA-West2's PGV,
// BSSA14), the S wave's frequency for a magnitude
fn mag_of_len(l: f32) -> f32 { return clamp(4.38 + 1.49 * log2(max(l, 1e-3)) * 0.30103, M_MIN, M_MAX); }
fn pgv_median(m: f32, rjb: f32) -> f32 {
  let dm = m - 6.2;
  let fe = 5.037 + select(0.2252 * dm, 1.073 * dm - 0.1536 * dm * dm, m <= 6.2);
  let r = sqrt(rjb * rjb + 28.09);
  let fp = (-1.243 + 0.1489 * (m - 4.5)) * log(r) - 0.00344 * (r - 1.0);
  return SITE_REF * exp(fe + fp);
}
fn freq(m: f32) -> f32 { return clamp(FS5 * exp2(-0.25 * (m - 5.0) * 3.3219281), 0.3, 3.0); }
// distance from a place to quake i's tear's trace, `len` km long
fn to_tear(d: vec2<f32>, dir: vec2<f32>, len: f32) -> f32 {
  let along = clamp(dot(d, dir), -0.5 * len, 0.5 * len);
  return length(d - along * dir);
}
fn envelope(ts: f32, rise: f32, dur: f32, coda: f32) -> f32 {
  if (ts <= 0.0) { return 0.0; }
  return smoothstep(0.0, rise, ts) * select(exp(-(ts - dur) / coda), 1.0, ts < dur);
}

fn sheet_at(k: vec2<f32>) -> vec4<f32> {
  let uv = vec2<f32>((k.x - u.sheet.x) / u.sheet.z, (u.sheet.y - k.y) / u.sheet.w);
  let inside = all(uv >= vec2<f32>(0.0)) && all(uv <= vec2<f32>(1.0));
  let s = textureSampleLevel(sheet, lin, clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
  return select(vec4<f32>(0.0, 0.0, s.b, s.a), s, inside);
}

// whether a place is where the alert went: forecast intensity III or more from the magnitude estimated, as
// from a point at the epicentre
fn alerted(k: vec2<f32>) -> bool {
  let i = i32(u.alert.x);
  if (i < 0) { return false; }
  return pgv_median(u.alert.y, length(k - u.evp[i].xy)) >= ALERT_PGV;
}

// smooth value noise (no jumps from cell to cell)
fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  let a = mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), w.x);
  let b = mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), w.x);
  return mix(a, b, w.y);
}

// the quakes' summed swing at a place, over PGV_TOP (signed)
fn quake(k: vec2<f32>) -> f32 {
  let sa = site_at(k);
  let soft = u.on.x > 0.5;
  // the ground: how much harder than its distance alone the place shook on November 28
  let ground = select(1.0, clamp(pgv(sa.x) / pgv(sa.y), 0.3, 4.0), soft);
  // the drawing's swing is eased by a 0.6 power (fragment below): the ground's own share is kept whole
  let drawn = pow(ground, 1.0 / 0.6);
  let coda = select(CODA, CODA * clamp(ground, 0.6, 2.5), soft);
  // the wavefronts are never perfect circles: the crust's own small differences, a slow wobble of phase
  let wob = (vnoise(k * 0.2) - 0.5) * 1.2;
  // soft sediments are slow: the shaking arrives a little later where the ground amplified it
  let delay = select(0.0, 1.5 * clamp(log(ground), 0.0, 1.2), soft);
  var sum = 0.0;
  for (var i = 0; i < 8; i++) {
    let e = u.ev[i];
    if (e.x < 0.0) { continue; }
    let d = k - u.evp[i].xy;
    let dir = u.evp[i].zw;
    let r = sqrt(dot(d, d) + e.z * e.z);
    // each place feels the tear as it was when the waves reaching it left
    let ts = e.x - r / VS - delay;
    if (ts > 0.0) {
      let len = VR * min(ts, e.y);
      let m = mag_of_len(len);
      let a = pgv_median(m, to_tear(d, dir, len)) * drawn;
      sum += a * envelope(ts, 0.3, e.y, coda) * sin(TAU * freq(m) * ts + wob);
    }
    let tp = e.x - r / VP;
    if (tp > 0.0 && u.on.y > 0.5) {
      let len = VR * min(tp, e.y);
      let m = mag_of_len(len);
      let a = 0.35 * pgv_median(m, to_tear(d, dir, len)) * drawn;
      sum += a * envelope(tp, 0.1, e.y, 0.7) * sin(TAU * 2.4 * freq(m) * tp);
    }
  }
  return sum / PGV_TOP;
}

// the tears themselves, keyed in like the finger's disc: a bright seam along each fault while it runs, a scar
// fading once it stops
fn tears(k: vec2<f32>) -> f32 {
  var v = 0.0;
  for (var i = 0; i < 8; i++) {
    let e = u.ev[i];
    if (e.x < 0.0 || e.x > e.y + 14.0) { continue; }
    let len = VR * min(e.x, e.y);
    let dd = to_tear(k - u.evp[i].xy, u.evp[i].zw, max(len, 0.3));
    // while it runs, a raised seam; once it stops, a scar that fades over a few seconds
    let fade = select(0.45 * exp(-(e.x - e.y) / 4.0), 1.0, e.x < e.y);
    v = max(v, fade * (1.0 - smoothstep(0.35, 1.5, dd)));
  }
  return v;
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let sp = u.raster.x;
  let x_px = fc.x / u.raster.z * u.screen.x;
  let y_px = (floor(fc.y) + 0.5) * sp;
  let k = u.view.xy + vec2<f32>(x_px - u.screen.x * 0.5, u.screen.y * 0.5 - y_px) * u.view.z;
  let s = sheet_at(k);
  // the input camera's video: the ground's height and the city's lights, one signal
  var v = clamp(0.7 * s.r + 0.3 * pow(s.g, 0.8), 0.0, 1.0);
  // a second camera keyed in: a small white disc where a finger stands
  let ds = length(k - u.spot.xy);
  v = min(v + u.spot.z * 0.55 * (1.0 - smoothstep(0.4, 1.4, ds)) + 0.6 * tears(k), 1.0);
  // the alert: every phone where it went out lights at once (the city's lights, inside its polygon)
  var alert = 0.0;
  if (u.alert.z > 0.0 && alerted(k)) { alert = u.alert.z * pow(s.g, 1.5); }
  let q = quake(k);
  // the waveforms summed into the vertical chain; brightness pulls the line up
  // (a gentle swing drawn larger than its share, so the far places and the small aftershocks still show;
  // past a magnitude 5's strongest, eased again, so a great quake's still fits the tube: up to 6.5 spacings)
  let aq = abs(q);
  var swing = sign(q) * min(pow(min(aq, 1.0), 0.6) + log(max(aq, 1.0)), 2.5);
  if (u.on.z > 0.5) { swing *= 0.5; }
  let d = v * u.raster.w + swing * 2.6 * sp;
  // the beam: video brightness over the black level, and brighter where the line is shaking
  let land = smoothstep(0.0, 0.02, s.r);
  let z = u.view.w * (0.35 + 0.65 * land) + v * 0.95 + min(abs(swing) * 1.6, 1.3) + alert * 0.5;
  let r = d_range();
  let n = clamp((d - r.x) / (r.y - r.x), 0.0, 1.0) * 65535.0;
  let hi = floor(n / 256.0);
  let lo = n - hi * 256.0;
  return vec4<f32>(hi / 255.0, lo / 255.0, clamp(z * 0.5, 0.0, 1.0), 1.0);
}
