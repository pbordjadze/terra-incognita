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
const FS: f32 = 1.1;
const FP: f32 = 2.6;
const CODA: f32 = 1.6;
const PGV_TOP: f32 = 7.4;

fn pgv(e: f32) -> f32 { return exp2((e * 3.0 - 1.5) * 3.3219281); }

fn sheet_at(k: vec2<f32>) -> vec4<f32> {
  let uv = vec2<f32>((k.x - u.sheet.x) / u.sheet.z, (u.sheet.y - k.y) / u.sheet.w);
  let inside = all(uv >= vec2<f32>(0.0)) && all(uv <= vec2<f32>(1.0));
  let s = textureSampleLevel(sheet, lin, clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
  return select(vec4<f32>(0.0, 0.0, s.b, s.a), s, inside);
}

// whether a place is inside the alert's polygon (even-odd)
fn alerted(k: vec2<f32>) -> bool {
  var inside = false;
  for (var i = 0; i < 8; i++) {
    let a4 = u.poly[i / 2];
    let b4 = u.poly[((i + 1) % 8) / 2];
    let a = select(a4.xy, a4.zw, (i % 2) == 1);
    let b = select(b4.xy, b4.zw, ((i + 1) % 8 % 2) == 1);
    if ((a.y > k.y) != (b.y > k.y)) {
      let x = a.x + (k.y - a.y) / (b.y - a.y) * (b.x - a.x);
      if (k.x < x) { inside = !inside; }
    }
  }
  return inside;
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

// the quakes' summed swing at a place, over the strongest reported (signed)
fn quake(k: vec2<f32>, s: vec4<f32>) -> f32 {
  let sa = site_at(k);
  let seen = pgv(sa.x);
  let alone = pgv(sa.y);
  let soft = u.on.x > 0.5;
  // the drawing's swing: distance's share eased (the 0.6 power below), the ground's own share kept whole
  let here = select(alone, alone * pow(seen / alone, 1.0 / 0.6), soft) / PGV_TOP;
  let coda = select(CODA, CODA * clamp(seen / alone, 0.6, 2.5), soft);
  // the wavefronts are never perfect circles: the crust's own small differences, a slow wobble of phase
  let wob = (vnoise(k * 0.2) - 0.5) * 1.2;
  let delay = select(0.0, 1.5 * clamp(log(seen / alone), 0.0, 1.2), soft);
  var sum = 0.0;
  for (var i = 0; i < 4; i++) {
    let e = u.ev[i];
    if (e.x < 0.0) { continue; }
    let d = k - u.evp[i].xy;
    let r = sqrt(dot(d, d) + e.z * e.z);
    // soft sediments are slow: the shaking arrives a little later where the ground amplified it
    let ts = e.x - r / VS - delay;
    var w = 0.0;
    if (ts > 0.0) {
      w += smoothstep(0.0, 0.3, ts) * exp(-ts / coda) * sin(TAU * FS * ts + wob);
    }
    let tp = e.x - r / VP;
    if (tp > 0.0 && u.on.y > 0.5) {
      w += 0.35 * smoothstep(0.0, 0.1, tp) * exp(-tp / 0.7) * sin(TAU * FP * tp);
    }
    sum += w * e.y;
  }
  return sum * here;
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
  v = min(v + u.spot.z * 0.55 * (1.0 - smoothstep(0.4, 1.4, ds)), 1.0);
  // the alert: every phone where it went out lights at once (the city's lights, inside its polygon)
  var alert = 0.0;
  if (u.spot.w > 0.0 && alerted(k)) { alert = u.spot.w * pow(s.g, 1.5); }
  let q = quake(k, s);
  // the waveforms summed into the vertical chain; brightness pulls the line up
  // (a gentle swing drawn larger than its share, so the far places and the small aftershocks still show)
  let swing = sign(q) * pow(min(abs(q), 1.0), 0.6);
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
