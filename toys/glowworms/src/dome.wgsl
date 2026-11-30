// The dome: what the eye in the boat sees of the projector's work (dome.rs).
//
// `vs_spot`/`fs_spot`: every splat the projector worked out (projector.rs: a hole's spot, a droplet, a comet),
// a gaussian ellipse added into a float target; the same for the halos on a quarter-size one.
// `vs_main`/`fs_main`: the composite. Each pixel's ray from the eye meets the rock or the stream (the vault and
// its lumps exactly as cave.rs has them). On the rock: the spots and the little light the rock round each
// returns; nothing else, the dome black. On the stream: the reflected spots seen through the interference
// plates and the plates' own rings (water.rs). Nearest, the boat's bow.

struct S { size: vec4<f32> };   // target w, h, scale (target px a screen px), _
@group(0) @binding(0) var<uniform> s: S;

struct SI { @location(0) c: vec2<f32>, @location(1) cov: vec4<f32>, @location(2) rgb: vec4<f32> };
struct SO {
  @builtin(position) pos: vec4<f32>,
  @location(0) o: vec2<f32>,
  @location(1) inv: vec3<f32>,
  @location(2) rgb: vec3<f32>,
};

@vertex fn vs_spot(@builtin(vertex_index) vi: u32, i: SI) -> SO {
  let corner = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0))[vi];
  let ext = vec2<f32>(sqrt(max(i.cov.x, 1e-4)), sqrt(max(i.cov.z, 1e-4))) * 3.3;
  let p = (i.c + corner * ext) * s.size.z;
  var o: SO;
  o.pos = vec4<f32>(p.x / s.size.x * 2.0 - 1.0, 1.0 - p.y / s.size.y * 2.0, 0.0, 1.0);
  o.o = corner * ext;
  let det = max(i.cov.x * i.cov.z - i.cov.y * i.cov.y, 1e-6);
  o.inv = vec3<f32>(i.cov.z, -i.cov.y, i.cov.x) / det;
  o.rgb = i.rgb.xyz;
  return o;
}

@fragment fn fs_spot(i: SO) -> @location(0) vec4<f32> {
  let q = i.inv.x * i.o.x * i.o.x + 2.0 * i.inv.y * i.o.x * i.o.y + i.inv.z * i.o.y * i.o.y;
  if (q > 10.9) { discard; }
  return vec4<f32>(i.rgb * exp(-0.5 * q), 0.0);
}

// ---- the composite ----

struct U {
  screen: vec4<f32>,   // w, h, focal, exposure
  at: vec4<f32>,       // the eye, and the time
  r: vec4<f32>,        // its right, up, forward; r.w = cx, u.w = cy, f.w = the dome's floor of light
  u: vec4<f32>,
  f: vec4<f32>,
  rings: array<vec4<f32>, 12>,   // x, z, t0, amp (water.rs)
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var spots: texture_2d<f32>;
@group(0) @binding(2) var halos: texture_2d<f32>;
@group(0) @binding(3) var lin: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

fn smooth01(a: f32, b: f32, x: f32) -> f32 { return smoothstep(a, b, x); }

fn vault(z: f32) -> vec2<f32> {
  let w = 4.4 + 0.9 * sin(z * 0.23 + 0.7) + 0.45 * sin(z * 0.61 + 2.0);
  let h = (3.3 + 0.6 * sin(z * 0.17 + 1.3) + 0.3 * sin(z * 0.53))
    * (1.0 - 0.9 * smooth01(16.0, 30.0, z))
    * (1.0 - 0.45 * (1.0 - smooth01(-7.0, -1.5, z)));
  return vec2<f32>(w, max(h, 0.15));
}

fn lumps(p: vec3<f32>) -> f32 {
  return sin(p.x * 2.3 + p.z * 0.7) * sin(p.z * 1.9 - p.y * 1.3) * 0.5
    + sin(p.x * 5.1 - p.z * 4.3 + p.y * 3.0) * 0.25;
}

fn inside(p: vec3<f32>) -> f32 {
  let wh = vault(p.z);
  let x = p.x / wh.x;
  let y = p.y / wh.y;
  return x * x + y * y - 1.0 + lumps(p) * 0.07;
}

// the ray's distance to the rock (a negative answer: it came down to the water at -answer)
fn march(o: vec3<f32>, d: vec3<f32>) -> f32 {
  var t = 0.0;
  var prev = 0.0;
  for (var i = 0; i < 40; i = i + 1) {
    let p = o + d * t;
    if (p.y < 0.0 && d.y < 0.0) { return -(o.y / -d.y); }
    let v = inside(p);
    if (v > 0.0) {
      var a = prev; var b = t;
      for (var k = 0; k < 5; k = k + 1) {
        let m = 0.5 * (a + b);
        if (inside(o + d * m) > 0.0) { b = m; } else { a = m; }
      }
      return b;
    }
    prev = t;
    let wh = vault(p.z);
    t = t + clamp(-v * 0.4 * min(wh.x, wh.y), 0.03, 1.5);
    if (t > 60.0) { break; }
  }
  return t;
}

fn hash3(p: vec3<f32>) -> f32 { return fract(sin(dot(p, vec3<f32>(127.1, 311.7, 74.7))) * 43758.5453); }
fn vnoise(p: vec3<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  let a = mix(mix(hash3(i), hash3(i + vec3(1.0, 0.0, 0.0)), w.x), mix(hash3(i + vec3(0.0, 1.0, 0.0)), hash3(i + vec3(1.0, 1.0, 0.0)), w.x), w.y);
  let b = mix(mix(hash3(i + vec3(0.0, 0.0, 1.0)), hash3(i + vec3(1.0, 0.0, 1.0)), w.x), mix(hash3(i + vec3(0.0, 1.0, 1.0)), hash3(i + vec3(1.0, 1.0, 1.0)), w.x), w.y);
  return mix(a, b, w.z);
}

// limestone: pale and dark mottling, and the flutes water ran down
fn rock(p: vec3<f32>) -> f32 {
  let m = vnoise(p * 3.1) * 0.6 + vnoise(p * 9.7) * 0.3 + vnoise(p * 27.0) * 0.1;
  let flute = 0.5 + 0.5 * sin(p.x * 11.0 + p.z * 3.0 + sin(p.z * 2.3 + p.x) * 3.0);
  return 0.18 + 0.7 * m * (0.75 + 0.25 * flute);
}

const TAU: f32 = 6.2831853;
const SPEED: f32 = 0.32;
const WAVELENGTH: f32 = 0.09;
const LIFE: f32 = 6.0;

// a ring's front and its strength at distance d (water.rs `envelope`)
fn envelope(r: vec4<f32>, d: f32) -> vec2<f32> {
  let age = u.at.w - r.z;
  if (age <= 0.0 || r.w <= 0.0) { return vec2<f32>(0.0, 0.0); }
  let front = age * SPEED;
  let width = 0.12 + age * 0.12;
  let behind = front - d;
  if (behind < 0.0 || behind > width) { return vec2<f32>(front, 0.0); }
  let k = behind / width;
  return vec2<f32>(front, r.w * (k * (1.0 - k) * 4.0) * exp(-age / (LIFE * 0.4)) / (1.0 + d * 3.0));
}

// the water's slope (xz), the interference plates' transmission at a point on it, and the plates' own light:
// each set a thin bright ring per wavelength, and where two sets cross their product (the moiré)
fn ripples(w: vec3<f32>) -> vec4<f32> {
  var sl = vec2<f32>(0.0, 0.0);
  var tr = 1.0;
  var sum = 0.0;
  var sq = 0.0;
  let k = TAU / WAVELENGTH;
  for (var i = 0; i < 12; i = i + 1) {
    let r = u.rings[i];
    let dv = w.xz - r.xy;
    let d = max(length(dv), 1e-3);
    let fe = envelope(r, d);
    if (fe.y <= 0.0) { continue; }
    let ph = k * (d - fe.x);
    sl = sl + dv / d * (fe.y * cos(ph) * 0.05);
    let s = min(fe.y * 6.0, 1.0);
    let clear = clamp(sin(ph) * 3.0, -1.0, 1.0) * 0.5 + 0.5;
    tr = tr * (1.0 - 0.6 * s * (1.0 - clear));
    let line = s * pow(0.5 + 0.5 * sin(ph), 24.0);
    sum = sum + line;
    sq = sq + line * line;
  }
  return vec4<f32>(sl, tr, sum * 0.35 + (sum * sum - sq) * 2.0);
}

// the boat, seen from its stern seat: its bow ahead and below, in the boat's own frame (it rolls and bobs with
// the eye). Where the ray meets the gunwales' plane inside the hull's outline: the distance there, and how
// near that point is to the rim (0 at the rim); -1 where the ray misses the boat.
fn boat(ray: vec3<f32>) -> vec2<f32> {
  let right = u.r.xyz;
  let fwd = normalize(vec3<f32>(u.f.x, 0.0, u.f.z));
  var up = normalize(cross(fwd, right));
  if (up.y < 0.0) { up = -up; }
  let dn = dot(ray, up);
  if (dn >= -1e-3) { return vec2<f32>(-1.0, 0.0); }
  let t = -0.5 / dn;
  let x = t * dot(ray, right);
  let z = t * dot(ray, fwd);
  if (z < -1.0 || z > 2.3) { return vec2<f32>(-1.0, 0.0); }
  // the hull's plan: wide amidships, drawn in to a point at the stem
  let k = clamp(z / 2.3, 0.0, 1.0);
  let half = 0.55 * (1.0 - k * k) * (1.0 - 0.35 * k);
  let edge = half - abs(x);
  if (edge < 0.0) { return vec2<f32>(-1.0, 0.0); }
  // a thwart (the seat ahead) catches the light too
  return vec2<f32>(t, min(edge, abs(z - 1.1) * 1.5 + 0.004));
}

fn tone(x: vec3<f32>) -> vec3<f32> {
  let c = vec3<f32>(1.0) - exp(-x * u.screen.w);
  return pow(c, vec3<f32>(1.0 / 2.2));
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * u.screen.xy;
  let cx = u.r.w; let cy = u.u.w;
  let ray = normalize(u.f.xyz + u.r.xyz * ((px.x - cx) / u.screen.z) - u.u.xyz * ((px.y - cy) / u.screen.z));
  let eye = u.at.xyz;
  let lit = textureSampleLevel(spots, lin, i.uv, 0.0).rgb;
  let halo = textureSampleLevel(halos, lin, i.uv, 0.0).rgb;
  let glow = vec3<f32>(0.05, 0.62, 0.78);
  var c = vec3<f32>(0.0);
  let t = march(eye, ray);
  if (t >= 0.0) {
    // the dome is black but for the projector's light: the spots, and the little each returns round it
    c = lit + halo * rock(eye + ray * t) * 0.3;
  } else {
    // the stream: the reflected spots (projector.rs moved them by the ripples' tilt) seen through the
    // interference plates, and the plates' own thin rings of light, moiré where two sets cross
    let w = eye + ray * (-t);
    let rp = ripples(w);
    let fres = 0.02 + 0.98 * pow(1.0 - abs(ray.y), 5.0);
    c = lit * rp.z + glow * (0.02 + u.f.w * 60.0) * rp.w * (0.4 + fres);
  }
  let b = boat(ray);
  if (b.x > 0.0 && (t < 0.0 || b.x < t)) {
    // the boat's dark inside, its wet rim catching the colony's light
    c = glow * (0.004 + u.f.w * 10.0) * exp(-b.y * b.y / 0.0002);
  }
  let dither = (fract(sin(dot(px, vec2<f32>(12.9898, 78.233))) * 43758.5453) - 0.5) / 255.0;
  return vec4<f32>(tone(c) + vec3<f32>(dither), 1.0);
}
