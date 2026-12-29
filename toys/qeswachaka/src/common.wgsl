// The set under the camera: everything in the scene is a piece modelled in plasticine (or a cord, a stone,
// a tuft of cotton wool, crumpled cellophane), each piece a rounded stroke between two points with a radius
// at each end, as a thumb rolls a sausage of clay between its palms. Drawn as an impostor: the piece's
// footprint on the film plane, and in it the rounded surface worked out from how far the pixel lies from
// its axis, lit by the stand's lamps and written to the depth buffer where it really is, so pieces pass in
// front of and behind each other as solid things do.
//
// Plasticine is a hand's work: thumbprints and tool marks are pressed into every surface (`marks`), and a
// figure that is moved between exposures is touched again, so its marks are never quite where they were
// on the last frame (the "boil" of clay animation: `u.boil`, the drawing's seed, only on moved pieces).

struct U {
  eye: vec4<f32>,    // xyz, focal length (px)
  right: vec4<f32>,  // xyz, centre x (px)
  up: vec4<f32>,     // xyz, centre y (px)
  fwd: vec4<f32>,    // xyz, far (m)
  size: vec4<f32>,   // target w, h, drawing seed, pixels a point
  key: vec4<f32>,    // the key lamp's direction (toward it, world), how warm
  misc: vec4<f32>,   // the month's dryness 0..1, the wind's sway on loose things, -, -
};
@group(0) @binding(0) var<uniform> u: U;

fn view(p: vec3<f32>) -> vec3<f32> {
  let v = p - u.eye.xyz;
  return vec3<f32>(dot(v, u.right.xyz), dot(v, u.up.xyz), dot(v, u.fwd.xyz));
}

fn screen(v: vec3<f32>) -> vec2<f32> {
  let z = max(v.z, 0.05);
  return vec2<f32>(u.right.w + v.x / z * u.eye.w, u.up.w - v.y / z * u.eye.w);
}

fn hash3(p: vec3<f32>) -> f32 { return fract(sin(dot(p, vec3<f32>(127.1, 311.7, 74.7))) * 43758.5453); }
fn noise3(p: vec3<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  let a = mix(mix(hash3(i), hash3(i + vec3(1.0, 0.0, 0.0)), w.x), mix(hash3(i + vec3(0.0, 1.0, 0.0)), hash3(i + vec3(1.0, 1.0, 0.0)), w.x), w.y);
  let b = mix(mix(hash3(i + vec3(0.0, 0.0, 1.0)), hash3(i + vec3(1.0, 0.0, 1.0)), w.x), mix(hash3(i + vec3(0.0, 1.0, 1.0)), hash3(i + vec3(1.0, 1.0, 1.0)), w.x), w.y);
  return mix(a, b, w.z);
}

// a thumb's presses in soft clay over a plane `p` (in thumb widths): each an oval dent pressed at its own
// angle, deepest where the thumb's ball was and pushing a little lip up at its end; 0 none to 1 deepest
fn thumb_at(p: vec2<f32>, s: f32) -> f32 {
  let c = floor(p);
  var dep = 0.0;
  for (var j = -1; j <= 1; j = j + 1) {
    for (var i = -1; i <= 1; i = i + 1) {
      let cell = c + vec2<f32>(f32(i), f32(j));
      let ctr = cell + vec2<f32>(hash3(vec3<f32>(cell, s)), hash3(vec3<f32>(cell, s + 3.1)));
      let ang = hash3(vec3<f32>(cell, s + 7.7)) * 6.2832;
      let dir = vec2<f32>(cos(ang), sin(ang));
      let d = p - ctr;
      let a = dot(d, dir);
      let b = dot(d, vec2<f32>(-dir.y, dir.x));
      let e = a * a / 0.2 + b * b / 0.07;
      let k = max(1.0 - e, 0.0);
      // the lip of clay pushed up at the thumb's end
      let lip = smoothstep(0.25, 0.45, a) * max(1.0 - abs(e - 1.1) * 3.0, 0.0) * 0.5;
      dep = max(dep, k * k) - lip * 0.3;
    }
  }
  return dep;
}

// the thumbs' presses as a nudge to the normal (x, y) and how deep (z)
fn thumbs(p: vec2<f32>, s: f32) -> vec3<f32> {
  let e = 0.06;
  let d0 = thumb_at(p, s);
  let dx = thumb_at(p + vec2<f32>(e, 0.0), s) - d0;
  let dy = thumb_at(p + vec2<f32>(0.0, e), s) - d0;
  return vec3<f32>(dx / e, dy / e, d0);
}

struct FO {
  @location(0) color: vec4<f32>,
  @location(1) info: vec4<f32>,
  @builtin(frag_depth) depth: f32,
};

// the surface's pressed marks: broad thumb dents and fine fingerprint ridges on clay, the lay of the strands
// on a cord, the grain of a stone; `q` is a point on the piece in its own units, `s` its seed
fn marks(q: vec3<f32>, mat: f32, s: f32, ring: f32) -> vec2<f32> {
  if (mat < 0.5) {
    // thumbs: soft dents a few centimetres across, and a print's ridges in some of them
    let dent = noise3(q * 1.6 + s) - 0.5;
    let dx = noise3(q * 1.6 + vec3(s + 7.0, 0.0, 3.0)) - 0.5;
    let print = sin(length(q.xy * 9.0 + vec2(s * 3.1, s)) * 9.0) * smoothstep(0.55, 0.8, noise3(q * 0.9 + s * 2.0)) * 0.12;
    return vec2<f32>(dent + print, dx) * 0.55;
  }
  if (mat < 1.5) {
    // a cord: three strands laid in a twist, each made of finer twisted fibres
    let lay = sin(ring * 6.2832 * 3.0) ;
    let fibre = (noise3(q * vec3(14.0, 14.0, 3.0) + s) - 0.5) * 0.6;
    return vec2<f32>(lay * 0.5 + fibre, fibre);
  }
  if (mat < 2.5) {
    let g = noise3(q * 3.0 + s) + 0.5 * noise3(q * 9.0 + s);
    return vec2<f32>(g - 0.75, noise3(q * 3.0 + s + 11.0) - 0.5) * 0.9;
  }
  if (mat > 3.5) {
    // crumpled cellophane: sharp facets that catch the lamp here and there
    let a = floor(q * 2.2 + s);
    return vec2<f32>(hash3(a) - 0.5, hash3(a + 7.0) - 0.5) * 1.4;
  }
  return vec2<f32>(noise3(q * 5.0 + s) - 0.5, noise3(q * 5.0 + s + 4.0) - 0.5) * 0.3;
}


// the stand's lamps on a surface whose normal is `n` (camera frame), its colour `rgb` (sRGB), how far into
// its rim the point is (`h`, 1 facing the lens, 0 at the silhouette)
fn shade(n: vec3<f32>, rgb: vec3<f32>, mat: f32, q: vec3<f32>, h: f32, ring: f32) -> vec3<f32> {
  let key = normalize(vec3<f32>(dot(u.key.xyz, u.right.xyz), dot(u.key.xyz, u.up.xyz), -dot(u.key.xyz, u.fwd.xyz)));
  let fill = normalize(vec3<f32>(-key.x * 0.6, 0.3, 0.8));
  let warm = vec3<f32>(1.0, 0.9, 0.74) * (0.9 + 0.2 * u.key.w);
  let k = max(dot(n, key), 0.0);
  let wrap = clamp((dot(n, key) + 0.35) / 1.35, 0.0, 1.0);
  var base = pow(clamp(rgb, vec3(0.0), vec3(1.0)), vec3(2.2));
  if (mat > 0.5 && mat < 1.5) {
    // the cord's strands catch the light on their crowns and darken in the grooves between
    base = base * (0.72 + 0.38 * (0.5 + 0.5 * sin(ring * 6.2832 * 3.0)));
  }
  var lit = base * (warm * (0.25 * wrap + 0.85 * k) + vec3<f32>(0.42, 0.48, 0.62) * 0.32 * max(dot(n, fill), 0.0) + vec3<f32>(0.2, 0.17, 0.14) * 0.28);
  // plasticine's waxy sheen; stone and cord are dull, cellophane sharp
  let hv = normalize(key + vec3<f32>(0.0, 0.0, 1.0));
  var spec = 0.0;
  if (mat < 0.5) { spec = pow(max(dot(n, hv), 0.0), 18.0) * 0.22; }
  if (mat > 3.5 && mat < 4.5) { spec = pow(max(dot(n, hv), 0.0), 50.0) * 1.2; }
  lit = lit + warm * spec;
  // the rim of a round thing rolls into shadow
  lit = lit * (0.55 + 0.45 * smoothstep(0.0, 0.35, h));
  return pow(lit, vec3(1.0 / 2.2));
}

fn info_of(depth: f32, moved: f32) -> vec4<f32> {
  let dd = depth * 65535.0;
  return vec4<f32>(floor(dd / 256.0) / 255.0, (dd - floor(dd / 256.0) * 256.0) / 255.0, moved, 1.0);
}
