// Paint on lit glass (glass.rs). Three passes, as the painter worked: `fs_wish` lays out the picture the
// next frame should be (the stream, its banks and weeds; the painter's shapes go over it), `fs_work` moves
// the paint on the glass toward it only where it differs, a fingertip's breadth at a time, dragging old
// paint along the way the change runs and leaving its ghost, and `fs_show` lights the glass from below:
// the lamp through the paint's layers (thick paint dark, thin paint glowing), with the ridges a fingertip
// leaves and the oil's grain.

struct U {
  // the screen (px) and the glass (paint px)
  screen: vec4<f32>,
  // plan x = 0 and y = 0 on the glass (paint px), paint px a metre across, the time (s)
  view: vec4<f32>,
  // the hatch's light (0..1), the main current (1 on), the drawing's number, 1 on the first drawing
  more: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var ta: texture_2d<f32>;
@group(0) @binding(2) var tb: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;

@vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

fn hash(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), w.x), mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), w.x), w.y);
}
fn fbm(p: vec2<f32>) -> f32 {
  return 0.55 * vnoise(p) + 0.3 * vnoise(p * 2.1 + vec2<f32>(3.1, 1.7)) + 0.15 * vnoise(p * 4.3 + vec2<f32>(7.0, 2.0));
}
fn sq(x: f32) -> f32 { return x * x; }
fn lin(c: vec3<f32>) -> vec3<f32> { return c * c; }

// the river's banks and current, as river.rs has them
fn near_edge(y: f32) -> f32 { return 0.25 * sin(y * 0.23 + 0.4) - 0.12 * sin(y * 0.61); }
fn far_edge(y: f32) -> f32 { return 7.0 + 0.45 * sin(y * 0.17 + 1.0) + 0.2 * cos(y * 0.47); }
fn current(x: f32, y: f32) -> f32 {
  let edge = max(min(x - near_edge(y), far_edge(y) - x), 0.0);
  let banks = max(min(edge / 0.6, 1.0), 0.35);
  if (u.more.y < 0.5) { return 0.55 * banks; }
  let main = exp(-sq((x - 3.5 - 0.25 * sin(y * 0.13)) / 1.5));
  return (0.24 + 0.62 * main) * banks;
}

// the weed beds (river.rs BEDS): how much of a bed is here (0..1) and its strands
fn beds(p: vec2<f32>, t: f32) -> vec2<f32> {
  var c = array<vec4<f32>, 7>(
    vec4<f32>(1.55, 6.9, 0.55, 1.5), vec4<f32>(4.15, 11.3, 0.6, 1.7), vec4<f32>(5.25, 15.6, 0.55, 1.8),
    vec4<f32>(2.4, 2.2, 0.45, 1.1), vec4<f32>(5.6, 4.8, 0.5, 1.4), vec4<f32>(2.2, 13.4, 0.5, 1.2),
    vec4<f32>(6.0, 20.5, 0.6, 1.9));
  var m = 0.0;
  var strand = 0.0;
  for (var i = 0; i < 7; i = i + 1) {
    let b = c[i];
    // the strands stream downstream from the root and wave in the current
    let along = (b.y + b.w - p.y) / (2.0 * b.w);
    let wave = sin(p.y * 2.6 + t * 1.7 + f32(i)) * 0.12 * along;
    let dx = (p.x - b.x - wave) / (b.z * (0.55 + 0.6 * sin(clamp(along, 0.0, 1.0) * 3.0)));
    let inside = (1.0 - dx * dx) * smoothstep(0.0, 0.12, along) * smoothstep(1.0, 0.82, along);
    if (inside > 0.0) {
      m = max(m, smoothstep(0.0, 0.35, inside));
      strand = max(strand, vnoise(vec2<f32>(dx * 7.0 + f32(i) * 13.0, p.y * 1.1)) * smoothstep(0.0, 0.3, inside));
    }
  }
  return vec2<f32>(m, strand);
}

fn wish_water(p: vec2<f32>, q: vec2<f32>, t: f32, light: f32) -> vec3<f32> {
  // the gravel bed through gin-clear water, olive and gold, darker in the deeper middle
  let depth = smoothstep(0.0, 2.5, min(p.x - near_edge(p.y), far_edge(p.y) - p.x));
  let gravel = fbm(p * vec2<f32>(2.2, 1.6));
  var c = mix(vec3<f32>(0.62, 0.55, 0.30), vec3<f32>(0.28, 0.33, 0.18), depth * 0.8 + 0.2 * gravel);
  c = c * (0.75 + 0.35 * vnoise(p * 6.0));
  let w = beds(p, t);
  let weed = mix(vec3<f32>(0.20, 0.34, 0.12), vec3<f32>(0.40, 0.52, 0.18), w.y);
  c = mix(c, weed, w.x * 0.92);
  // the sky lies on the water, more of it the farther up the stream you look
  let far = smoothstep(2.0, 21.0, p.y);
  let sky = mix(vec3<f32>(0.70, 0.78, 0.80), vec3<f32>(1.0, 0.86, 0.58), far * light);
  var refl = 0.12 + 0.62 * far;
  // the current's seams: streaks of brighter, wrinkled water moving down at the stream's speed
  let v = current(p.x, p.y);
  let run = p.y + t * v;
  let seam = smoothstep(0.62, 0.9, vnoise(vec2<f32>(p.x * 2.6 + 0.4 * sin(run * 0.7), run * 0.55)));
  refl = refl + seam * (0.18 + 0.4 * v) * (1.0 - w.x);
  let glare = exp(-sq((q.x - u.screen.z * 0.55) / (u.screen.z * 0.22))) * smoothstep(11.0, 22.0, p.y);
  c = mix(c, sky, clamp(refl, 0.0, 0.9));
  c = c + vec3<f32>(1.0, 0.85, 0.55) * glare * 0.5 * light * (0.6 + 0.4 * seam);
  // crowfoot in flower on the beds: white with gold hearts, floating
  let fl = hash(floor(p * vec2<f32>(9.0, 6.0)));
  if (w.x > 0.6 && fl > 0.93) {
    let fq = fract(p * vec2<f32>(9.0, 6.0)) - 0.5;
    let r = length(fq * vec2<f32>(1.0, 1.4));
    c = mix(c, vec3<f32>(0.98, 0.97, 0.9), smoothstep(0.32, 0.2, r));
  }
  // the banks' shade along their edges
  let edge = min(p.x - near_edge(p.y), far_edge(p.y) - p.x);
  c = c * (0.6 + 0.4 * smoothstep(0.0, 0.7, edge));
  return c;
}

fn wish_bank(p: vec2<f32>, near: bool, light: f32) -> vec3<f32> {
  let g = fbm(p * vec2<f32>(1.3, 0.9));
  var c = mix(vec3<f32>(0.42, 0.52, 0.20), vec3<f32>(0.62, 0.62, 0.28), g);
  // the mown path along the near bank, and the sedge at the water's edge
  var edge = 0.0;
  if (near) {
    edge = near_edge(p.y) - p.x;
    let path = smoothstep(0.5, 0.2, abs(p.x + 2.2 + 0.3 * sin(p.y * 0.2)));
    c = mix(c, vec3<f32>(0.70, 0.68, 0.40), path * 0.6);
  } else {
    edge = p.x - far_edge(p.y);
    c = mix(c, vec3<f32>(0.24, 0.32, 0.14), smoothstep(0.0, 1.6, edge));
  }
  let sedge = smoothstep(0.7, 0.0, edge) * (0.6 + 0.4 * vnoise(vec2<f32>(p.y * 9.0, p.x * 2.0)));
  c = mix(c, vec3<f32>(0.20, 0.27, 0.10), sedge * 0.8);
  // buttercups in the meadow
  let cell = floor(p * 3.0);
  if (hash(cell + 3.0) > 0.94 && near) {
    let fq = fract(p * 3.0) - 0.5;
    c = mix(c, vec3<f32>(0.98, 0.84, 0.20), smoothstep(0.16, 0.08, length(fq)));
  }
  return c * (0.85 + 0.2 * light);
}

@fragment fn fs_wish(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let q = fc.xy;
  let t = u.view.w;
  let light = u.more.x;
  let p = vec2<f32>((q.x - u.view.x) / u.view.z, (u.view.y - q.y) / (u.view.z * 0.82));
  var c = vec3<f32>(0.0);
  if (p.x > near_edge(p.y) && p.x < far_edge(p.y)) {
    c = wish_water(p, q, t, light);
  } else {
    c = wish_bank(p, p.x < 3.0, light);
  }
  // far up the stream the water meadows, the willows and the evening sky (painted, not projected)
  let top = u.screen.w * 0.115;
  let hedge = top + u.screen.w * 0.02 * (0.5 + 0.5 * sin(q.x * 0.03) * cos(q.x * 0.011 + 1.0));
  if (q.y < hedge + u.screen.w * 0.03) {
    let k = smoothstep(hedge + u.screen.w * 0.03, hedge, q.y);
    let willow = vec3<f32>(0.22, 0.28, 0.18) * (0.8 + 0.3 * fbm(q * 0.05));
    c = mix(c, willow, k);
  }
  if (q.y < hedge) {
    let h = q.y / max(hedge, 1.0);
    var sky = mix(vec3<f32>(0.98, 0.84, 0.56), vec3<f32>(0.72, 0.80, 0.86), smoothstep(0.9, 0.0, h));
    let sun = exp(-sq(length(vec2<f32>(q.x - u.screen.z * 0.55, q.y - hedge * 0.8)) / (u.screen.z * 0.1)));
    sky = sky + vec3<f32>(1.0, 0.9, 0.6) * sun * light;
    c = mix(c, sky, smoothstep(hedge, hedge - 3.0, q.y));
  }
  return vec4<f32>(lin(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0))), 1.0);
}

fn dens(c: vec3<f32>) -> vec3<f32> { return -log(clamp(c, vec3<f32>(0.004), vec3<f32>(1.0))); }

@fragment fn fs_work(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let size = u.screen.zw;
  let uv = fc.xy / size;
  let want = dens(textureSampleLevel(tb, samp, uv, 0.0).rgb);
  let old = textureSampleLevel(ta, samp, uv, 0.0);
  if (u.more.w > 0.5) { return vec4<f32>(want, 0.0); }
  // a fingertip's breadth: how much the picture wants changing round here, and which way
  let r = max(2.5, size.x / 140.0);
  var diff = length(want - old.rgb);
  var push = vec2<f32>(0.0);
  for (var i = 0; i < 8; i = i + 1) {
    let a = f32(i) * 0.7854 + u.more.z * 0.37;
    let o = vec2<f32>(cos(a), sin(a)) * r;
    let w2 = dens(textureSampleLevel(tb, samp, uv + o / size, 0.0).rgb);
    let o2 = textureSampleLevel(ta, samp, uv + o / size, 0.0).rgb;
    let d = length(w2 - o2);
    diff = max(diff, d * 0.8);
    push = push + o * d;
  }
  let worked = smoothstep(0.06, 0.45, diff);
  // the finger drags the old paint along the way the change runs: a smear, then the new paint over it
  let dir = push / max(length(push), 1e-4);
  let smear = textureSampleLevel(ta, samp, uv - dir * r * 0.9 / size, 0.0).rgb;
  let moved = mix(smear, want, 0.6);
  var d = mix(old.rgb, moved, worked);
  // and the glass is never quite left alone: the picture slowly settles everywhere
  d = mix(d, want, 0.04);
  return vec4<f32>(d, max(old.a * 0.86, worked));
}

@fragment fn fs_show(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let uv = fc.xy / u.screen.xy;
  let size = u.screen.zw;
  let e = 1.0 / size;
  let p = textureSampleLevel(ta, samp, uv, 0.0);
  let lx = dot(textureSampleLevel(ta, samp, uv + vec2<f32>(e.x, 0.0), 0.0).rgb - textureSampleLevel(ta, samp, uv - vec2<f32>(e.x, 0.0), 0.0).rgb, vec3<f32>(0.33));
  let ly = dot(textureSampleLevel(ta, samp, uv + vec2<f32>(0.0, e.y), 0.0).rgb - textureSampleLevel(ta, samp, uv - vec2<f32>(0.0, e.y), 0.0).rgb, vec3<f32>(0.33));
  let g = vec2<f32>(lx, ly);
  let n = g / max(length(g), 1e-4);
  // a fingertip's ridges run along the paint's edges, strongest where it was just worked
  let px = fc.xy / max(u.screen.x / 400.0, 0.5);
  let ridge = sin(dot(px, n) * 1.9 + fbm(px * 0.06) * 7.0);
  let grain = fbm(px * 0.45) - 0.5;
  let edge = smoothstep(0.0, 0.25, length(g));
  let thick = 1.0 + (0.05 + 0.12 * p.a) * ridge * (0.4 + 0.6 * edge) + 0.10 * grain;
  // the lamp under the glass: a warm pool, brightest a little above the middle
  let c = uv - vec2<f32>(0.5, 0.42);
  let pool = 0.86 + 0.22 * exp(-dot(c * vec2<f32>(1.6, 1.0), c * vec2<f32>(1.6, 1.0)) * 3.0);
  let lamp = vec3<f32>(1.0, 0.95, 0.86) * pool;
  return vec4<f32>(lamp * exp(-p.rgb * thick), 1.0);
}
