// Paint on lit glass (glass.rs). Three passes, as the painter worked: `fs_wish` lays out the picture the
// next frame should be (the stream, its banks and weeds; the painter's shapes go over it), `fs_work` moves
// the paint on the glass toward it only where it differs, a fingertip's breadth at a time, dragging old
// paint along the way the change runs and leaving its ghost, and `fs_show` lights the glass from below:
// the lamp through the paint's layers (thick paint dark, thin paint glowing), with the ridges a fingertip
// leaves and the oil's grain.

struct U {
  // the screen (px) and the glass (paint px)
  screen: vec4<f32>,
  // the plan's middle across and the angler's y = 0 on the glass (paint px), paint px a metre there, the time (s)
  view: vec4<f32>,
  // the hatch's light (0..1), the main current (1 on), the drawing's number, 1 on the first drawing
  more: vec4<f32>,
  // where the water's lines meet (paint px), how far off that is (m), the plan's middle across (m), paint px a point
  depth: vec4<f32>,
  // how far dusk has fallen (0..1)
  eve: vec4<f32>,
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
fn bend(y: f32) -> f32 { let k = clamp((-1.5 - y) / 5.5, 0.0, 1.0); return 11.0 * k * k * (3.0 - 2.0 * k); }
fn near_edge(y: f32) -> f32 { return 0.25 * sin(y * 0.23 + 0.4) - 0.12 * sin(y * 0.61) + bend(y); }
fn far_edge(y: f32) -> f32 { return 7.0 + 0.45 * sin(y * 0.17 + 1.0) + 0.2 * cos(y * 0.47) + bend(y) * 1.3; }
fn current(x: f32, y: f32) -> f32 {
  let edge = max(min(x - near_edge(y), far_edge(y) - x), 0.0);
  let banks = max(min(edge / 0.6, 1.0), 0.35);
  if (u.more.y < 0.5) { return 0.55 * banks; }
  let main = exp(-sq((x - 3.5 - 0.25 * sin(y * 0.13) - bend(y) * 1.15) / 1.5));
  return (0.3 + 0.62 * main) * banks;
}

// the weed beds (river.rs BEDS): how much of a bed is here (0..1) and its strands
fn beds(p: vec2<f32>, t: f32) -> vec2<f32> {
  var c = array<vec4<f32>, 7>(
    vec4<f32>(0.95, 8.0, 0.5, 1.5), vec4<f32>(4.15, 11.3, 0.6, 1.7), vec4<f32>(5.25, 15.6, 0.55, 1.8),
    vec4<f32>(2.4, 2.2, 0.45, 1.1), vec4<f32>(5.6, 4.8, 0.5, 1.4), vec4<f32>(2.2, 13.4, 0.5, 1.2),
    vec4<f32>(6.0, 20.5, 0.6, 1.9));
  var m = 0.0;
  var strand = 0.0;
  for (var i = 0; i < 7; i = i + 1) {
    let b = c[i];
    // the strands stream downstream from the root and wave in the current
    let along = (b.y + b.w - p.y) / (2.0 * b.w);
    let wave = sin(p.y * 2.6 + t * 1.7 + f32(i)) * 0.12 * along;
    let rag = 0.75 + 0.5 * vnoise(vec2<f32>(p.y * 3.0 + f32(i) * 5.0, t * 0.3));
    let dx = (p.x - b.x - wave) / (b.z * rag * (0.55 + 0.6 * sin(clamp(along, 0.0, 1.0) * 3.0)));
    let inside = (1.0 - dx * dx) * smoothstep(0.0, 0.12, along) * smoothstep(1.0, 0.82, along);
    if (inside > 0.0) {
      m = max(m, smoothstep(0.0, 0.35, inside));
      strand = max(strand, vnoise(vec2<f32>(dx * 7.0 + f32(i) * 13.0, p.y * 1.1)) * smoothstep(0.0, 0.3, inside));
    }
  }
  return vec2<f32>(m, strand);
}

fn wish_water(p: vec2<f32>, q: vec2<f32>, bed: vec3<f32>, t: f32, light: f32) -> vec3<f32> {
  // the gravel bed (laid with the ground) through gin-clear water, the weed beds waving over it
  var c = bed;
  let w = beds(p, t);
  let weed = mix(vec3<f32>(0.17, 0.25, 0.14), vec3<f32>(0.36, 0.42, 0.20), w.y);
  c = mix(c, weed, w.x * 0.85);
  // the sky lies on the water, more of it the farther up the stream you look
  let far = smoothstep(2.0, 21.0, p.y);
  let sky = mix(vec3<f32>(0.62, 0.72, 0.74), vec3<f32>(1.0, 0.84, 0.55), far * light);
  var refl = 0.12 + 0.62 * far;
  // the current's seams: streaks of brighter, wrinkled water moving down at the stream's speed
  let v = current(p.x, p.y);
  let run = p.y + t * v;
  let seam = smoothstep(0.62, 0.9, vnoise(vec2<f32>(p.x * 2.6 + 0.4 * sin(run * 0.7), run * 0.55)));
  refl = refl + seam * (0.18 + 0.4 * v) * (1.0 - w.x);
  let glare = exp(-sq((q.x - u.screen.z * 0.56) / (u.screen.z * 0.16))) * smoothstep(14.0, 34.0, p.y);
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

@fragment fn fs_wish(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let q = fc.xy;
  let t = u.view.w;
  let light = u.more.x;
  // the ground, laid in dabs once (ground.rs), back from the paint's squares to the painter's colours
  let ground = sqrt(max(textureSampleLevel(ta, samp, q / u.screen.zw, 0.0).rgb, vec3<f32>(0.0)));
  let f = max((q.y - u.depth.x) / (u.view.y - u.depth.x), 1e-4);
  let p = vec2<f32>(u.depth.z + (q.x - u.view.x) / (u.view.z * f), u.depth.y * (1.0 / f - 1.0));
  // the willows' line and the sky above it are the ground's alone (ground.rs `hedge`)
  let top = u.screen.w * 0.115;
  let x = q.x / max(u.depth.w, 1e-3);
  let hedge = top + u.screen.w * 0.02 * (0.5 + 0.5 * sin(x * 0.03) * cos(x * 0.011 + 1.0));
  var c = ground * (0.85 + 0.2 * light);
  if (q.y > hedge + u.screen.w * 0.03 && p.x > near_edge(p.y) && p.x < far_edge(p.y)) {
    c = wish_water(p, q, ground, t, light);
  }
  // dusk: the painter works the whole glass down toward the evening's blues, the sky last to go, a band
  // of afterglow left over the willows
  let dk = u.eve.x;
  let up = clamp(q.y / max(hedge, 1.0), 0.0, 1.0);
  let sky_dusk = mix(vec3<f32>(0.30, 0.32, 0.48), vec3<f32>(0.92, 0.56, 0.32), sq(up)) * (0.6 + 0.4 * c);
  let land_dusk = c * vec3<f32>(0.52, 0.54, 0.68) + vec3<f32>(0.015, 0.02, 0.05);
  let is_sky = select(0.0, smoothstep(0.42, 0.66, dot(c, vec3<f32>(0.33))), q.y < hedge);
  c = mix(c, mix(land_dusk, sky_dusk, is_sky), dk);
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
  // the fingers' strokes: along the current on the water (toward where its lines meet), swirling on the banks
  let q = uv * size;
  let f = max((q.y - u.depth.x) / (u.view.y - u.depth.x), 1e-4);
  let pl = vec2<f32>(u.depth.z + (q.x - u.view.x) / (u.view.z * f), u.depth.y * (1.0 / f - 1.0));
  let wet = pl.x > near_edge(pl.y) && pl.x < far_edge(pl.y) && q.y > size.y * 0.13;
  var dir = normalize(vec2<f32>(u.view.x - q.x, u.depth.x - q.y) + vec2<f32>(0.0, -1e-3));
  if (!wet) {
    let a = fbm(pl * 0.35) * 6.0;
    dir = vec2<f32>(cos(a), sin(a));
  }
  let side = vec2<f32>(-dir.y, dir.x);
  let st = vnoise(vec2<f32>(dot(px, side) * 0.55, dot(px, dir) * 0.045));
  let thick = 1.0 + (0.05 + 0.12 * p.a) * ridge * (0.4 + 0.6 * edge) + 0.07 * grain + 0.16 * (st - 0.5);
  // the lamp under the glass: a warm pool, brightest a little above the middle
  let c = uv - vec2<f32>(0.5, 0.42);
  let pool = 0.86 + 0.22 * exp(-dot(c * vec2<f32>(1.6, 1.0), c * vec2<f32>(1.6, 1.0)) * 3.0);
  let lamp = vec3<f32>(1.0, 0.95, 0.86) * pool;
  return vec4<f32>(lamp * exp(-p.rgb * thick), 1.0);
}
