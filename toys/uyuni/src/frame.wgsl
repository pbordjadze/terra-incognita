// The frame buffer's pass: one sample a picture element, as Catmull's subdivision computes one intensity for
// each (no antialiasing at an edge: a stair-step where the mirror meets the crust). The flat is one plane; for
// each picture element the ray from the eye meets it, the surface's normal there is found (the water's,
// tilted by its ripples, or the crust's, by its ridges), and the ray reflected about it reads the
// environment map by its two polar angles, Blinn and Newell's lookup. The paper's correction, the surface's
// position as well as its normal, is what a flat needs: every ray from the eye is its own.

@group(0) @binding(1) var envt: texture_2d<f32>;
@group(0) @binding(2) var crust: texture_2d<f32>;
@group(0) @binding(3) var senv: sampler;
@group(0) @binding(4) var scrust: sampler;

const PI: f32 = 3.14159265;

// sin(x)/x squared: the transfer of the pyramid filter Blinn and Newell weight a pattern with, here applied to
// each sinusoid of the ripples by the picture element's footprint across its crests
fn sinc2(x: f32) -> f32 {
  let a = abs(x);
  if (a < 1e-3) { return 1.0; }
  if (a > PI) { return 0.0; }
  let s = sin(a) / a;
  return s * s;
}

// the environment: the clear sky and the squall's, crossfaded as it rains
fn env(r: vec3<f32>) -> vec3<f32> {
  let az = atan2(r.x, r.z) - u.sun.w;
  let x = az / (2.0 * PI) + 0.5;
  // the map holds the upper half of the sphere, zenith to horizon; each lookup one texel, unfiltered
  let v = clamp(acos(clamp(r.y, 0.0, 1.0)) / (0.5 * PI), 0.0005, 0.9995) * 0.5;
  let a = textureSampleLevel(envt, senv, vec2(x, v), 0.0).rgb;
  let b = textureSampleLevel(envt, senv, vec2(x, v + 0.5), 0.0).rgb;
  return mix(a, b, u.water.y);
}

// the sun as the paper's "traditional light source": a disc and a little glow, dimmed by the squall
fn sun(r: vec3<f32>, sharp: f32) -> vec3<f32> {
  let c = dot(r, u.sun.xyz);
  let disc = smoothstep(0.99993 - 0.0004 * (1.0 - sharp), 0.99997, c);
  let glow = pow(max(c, 0.0), 300.0) * 0.35 + pow(max(c, 0.0), 30.0) * 0.08;
  return vec3(1.0, 0.97, 0.9) * (disc * 2.0 + glow) * (1.0 - u.water.y * 0.85);
}

// the gradient of the water's height at p (rise per metre, x and z), with each wave's share filtered by the
// footprint (fd along the view on the ground, fl across it; ed the view's direction on the ground)
fn ripples(p: vec2<f32>, fd: f32, fl: f32, ed: vec2<f32>) -> vec2<f32> {
  let t = u.view.w;
  let el = vec2(-ed.y, ed.x);
  var g = vec2(0.0);
  // the wind's waves: a Fourier synthesis, as the paper made its "wavy or bumpy" patterns, gusting in patches
  let drift = p - u.wind.xy * u.wind.z * t;
  let gust = u.water.w * smoothstep(0.25, 0.85, noise2(drift / 7.0) * 0.7 + noise2(drift / 2.3) * 0.3);
  if (gust > 0.002) {
    for (var i = 0; i < 16; i++) {
      let w = u.waves[i];
      let k = w.xy;
      let kl = length(k);
      let att = sinc2(0.5 * (abs(dot(k, ed)) * fd + abs(dot(k, el)) * fl));
      let ph = dot(k, p) - w.z * t;
      g += -w.w * gust * att * sin(ph) * (k / kl);
    }
  }
  // the rain: the whole surface pocked by drops too many and too small to draw one by one, a fresh pattern
  // a few times a second, fading with distance as the filter averages it away
  let rain = u.wind.w;
  if (rain > 0.01) {
    let q = p * 7.0 + vec2(floor(t * 9.0) * 3.7, 0.0);
    let a = vec2(noise2(q), noise2(q + vec2(19.1, 7.3))) - 0.5;
    g += a * rain * 0.22 / (1.0 + fd * 6.0);
  }
  // the rings: each a few wave trains, the short ones running ahead of the long (capillary waves outrun)
  for (var i = 0; i < 32; i++) {
    let r = u.rings[i];
    if (r.w == 0.0) { continue; }
    let d = p - r.xy;
    let rho = length(d) + 1e-4;
    let base = select(4, 0, r.w < 0.0);
    let reach = u.comps[base].z * r.z + 0.6;
    if (rho > reach) { continue; }
    let life = select(6.0, 1.6, r.w < 0.0);
    let fade = exp(-r.z / life) * inverseSqrt(1.0 + rho / 0.12);
    let n = d / rho;
    let across = abs(dot(n, ed)) * fd + abs(dot(n, el)) * fl;
    var s = 0.0;
    for (var j = 0; j < 4; j++) {
      let c = u.comps[base + j];
      let front = c.z * r.z;
      let sig = 0.025 + 0.3 * front;
      let e = exp(-((rho - front) * (rho - front)) / (sig * sig));
      s += c.w * e * sin(c.x * rho - c.y * r.z) * sinc2(0.5 * c.x * across);
    }
    // the first moment: the splash where the foot or drop went in, a short steep dimple
    let k0 = 2.0 * PI / select(0.16, 0.05, r.w < 0.0);
    s += 1.6 * exp(-r.z / 0.3) * exp(-(rho * rho) / (0.0144 + 0.05 * r.z)) * sin(k0 * rho) * sinc2(0.5 * k0 * across);
    g += abs(r.w) * fade * s * n;
  }
  return g;
}

// the crust: its height (m), the sinking sheets beneath, the ridge's tent (1 at its crest, 0 at its foot) and
// how far it has grown, filtered to the footprint. A ridge is a tent: planar flanks rising straight from the
// floor to a sharp crest; how far it has grown sets its height
fn crust_at(p: vec2<f32>, lod: f32) -> vec4<f32> {
  let c = textureSampleLevel(crust, scrust, p / u.film2.z, lod);
  let grown = clamp(c.r * 1.6, 0.0, 1.0);
  return vec4(grown * c.b * u.film2.y, c.g, c.b, grown);
}

// a footprint pressed into dry crust: 0 outside, 1 in the print
fn prints(p: vec2<f32>) -> f32 {
  var m = 0.0;
  for (var i = 0; i < 12; i++) {
    let q = u.prints[i];
    if (q.w < 0.0) { continue; }
    let d = p - q.xy;
    let c = cos(q.z); let s = sin(q.z);
    let l = vec2(c * d.x - s * d.y, s * d.x + c * d.y);
    // a boot: a long oval with a waist
    let w = 0.055 - 0.012 * smoothstep(0.02, 0.0, abs(l.y + 0.02));
    let inside = step(length(vec2(l.x / w, l.y / 0.14)), 1.0);
    m = max(m, inside * (1.0 - smoothstep(30.0, 60.0, q.w)));
  }
  return m;
}

fn ray(px: vec2<f32>) -> vec3<f32> {
  let ndc = vec2(px.x / u.fb.x * 2.0 - 1.0, 1.0 - px.y / u.fb.y * 2.0);
  let yaw = u.cam.z; let pitch = u.view.z;
  let f = vec3(sin(yaw) * cos(pitch), sin(pitch), cos(yaw) * cos(pitch));
  let r = vec3(cos(yaw), 0.0, -sin(yaw));
  let up = cross(f, r);
  return normalize(f + r * ndc.x * u.view.x * u.view.y + up * ndc.y * u.view.x);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  // one sample at the picture element's centre
  let px = floor(i.pos.xy) + 0.5;
  let d = ray(px);
  if (d.y >= -0.0005) {
    return vec4(env(d) + sun(d, 1.0), 1.0);
  }
  let eye = vec3(u.cam.x, u.cam.w, u.cam.y);
  let t = eye.y / -d.y;
  let hit = eye + d * t;
  let p = hit.xz;
  // the footprint of one picture element on the ground
  let alpha = 2.0 * u.view.x / u.fb.y;
  let fl = alpha * t;
  let fd = fl / max(-d.y, 0.02);
  let ed = normalize(d.xz);
  let texel = u.film2.z / 256.0;
  let lod = log2(max(sqrt(fl * fd), texel) / texel);
  let c = crust_at(p, lod);
  // the facet a picture element lies on: inside a ridge's foot (a hard edge, one sample decides), a flank
  // faces straight away from the ridge's middle at the ridge's one slope, so a flank is one plane and one fill
  let e = texel;
  let gx = crust_at(p + vec2(e, 0.0), lod).z - crust_at(p - vec2(e, 0.0), lod).z;
  let gz = crust_at(p + vec2(0.0, e), lod).z - crust_at(p - vec2(0.0, e), lod).z;
  let on_ridge = step(0.12, c.z) * step(0.05, c.w);
  let slope = c.w * u.film2.y / 0.1;
  let dir = vec2(gx, gz) / max(length(vec2(gx, gz)), 1e-6);
  let ground_n = normalize(vec3(-dir.x * slope * on_ridge, 1.0, -dir.y * slope * on_ridge));
  let L = u.sun.xyz;
  let fresh = c.w * on_ridge;
  // the salt: whiter on the new ridges, a little grey in the old crust between, darker in a print
  let pr = prints(p);
  var salt = mix(vec3(0.84, 0.83, 0.81), vec3(0.98, 0.97, 0.95), step(0.25, fresh));
  salt *= 1.0 - 0.16 * pr;
  // the lit and shaded faces each take one level, as the frame buffer's few intensities a face would hold
  let lam = floor(max(dot(ground_n, L), 0.0) * 6.0 + 0.5) / 6.0;
  let sky_light = mix(vec3(0.56, 0.59, 0.66), vec3(0.42, 0.43, 0.46), u.water.y);
  // the paper's model: i = s (L.N) + g (L'.N)^n, with L' halfway between the light and the eye, n = 60
  let half = normalize(L - d);
  let dry = salt * (lam * vec3(1.05, 1.0, 0.92) * (1.0 - u.water.y * 0.6) + sky_light)
          + vec3(0.18) * step(0.5, pow(max(dot(ground_n, half), 0.0), 60.0)) * (1.0 - u.water.y);
  // the water stands wherever its level is above the crust: no blending at the shore, a stair-step
  let depth = u.water.x - c.x;
  let wet = step(0.0, depth);
  var col = dry;
  if (wet > 0.5) {
    let g = ripples(p, fd, fl, ed);
    let n = normalize(vec3(-g.x, 1.0, -g.y));
    var r = reflect(d, n);
    r.y = abs(r.y) + 0.001;
    r = normalize(r);
    // Fresnel's term by the flat's own normal, laid in bands as the sky is, so the water's level of
    // reflection steps down the screen instead of shading
    let cos_i = clamp(-d.y, 0.0, 1.0);
    // how much the water reflects: Fresnel's rise toward grazing, over a floor so the mirror holds near the
    // feet (an invented compromise: see SOURCES.md)
    let fres = 0.02 + 0.98 * pow(1.0 - cos_i, 5.0);
    let kr = floor((0.62 + 0.38 * fres) * 12.0 + 0.5) / 12.0 * u.water.z;
    // the salt under the water, darker along the sinking sheets the convection is laying out
    let under = salt * (sky_light + max(L.y, 0.0) * 0.7) * (1.0 - 0.16 * step(0.3, c.y) * step(0.003, depth)) * 0.82;
    // the paper's highlight off the water, so a ripple shows even where nothing is mirrored
    let glint = vec3(0.35) * pow(max(dot(n, normalize(L - d)), 0.0), 60.0) * (1.0 - u.water.z);
    col = mix(under, env(r) + sun(r, 0.0) * 1.5, kr) + glint + under * 0.9 * length(g) * (1.0 - u.water.z);
  }
  return vec4(clamp(col, vec3(0.0), vec3(1.0)), 1.0);
}
