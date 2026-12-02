// The stage: the spray-painted rear sheet, the cut pieces laid over it (and their shadows from the lamp),
// and the print (the 35 mm stock's grain and the lamp's flicker, frame by frame).

struct U {
  size: vec2<f32>,
  ppp: f32,
  frame: f32,
  // the lamp: its colour (rgb) and the night's blue (a)
  lamp: vec4<f32>,
  // the floor (px), the soil's darkening, the canopy light's height (fraction), spare
  ground: vec4<f32>,
  // the fungus garden's chamber: middle and half size (px)
  garden: vec4<f32>,
  // the tunnel, as five points (px), and the flicker
  tunnel: array<vec4<f32>, 3>,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

fn hash2(p: vec2<f32>) -> f32 {
  let q = fract(p * vec2<f32>(0.1031, 0.1030));
  let r = q + dot(q, q.yx + 33.33);
  return fract((r.x + r.y) * r.x);
}

fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  let a = hash2(i);
  let b = hash2(i + vec2<f32>(1.0, 0.0));
  let c = hash2(i + vec2<f32>(0.0, 1.0));
  let d = hash2(i + vec2<f32>(1.0, 1.0));
  return mix(mix(a, b, w.x), mix(c, d, w.x), w.y);
}

fn seg_dist(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
  let ab = b - a;
  let h = clamp(dot(p - a, ab) / max(dot(ab, ab), 1e-4), 0.0, 1.0);
  return length(p - a - ab * h);
}

struct Full { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };

@vertex fn vs_full(@builtin(vertex_index) vi: u32) -> Full {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: Full;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
  return o;
}

// The airbrush: soft, and the spray's droplets, fixed on the sheet (it was painted once).
fn spray(px: vec2<f32>) -> f32 {
  let k = 1.0 / max(u.ppp, 1.0);
  let d = hash2(floor(px * k * 1.7)) ;
  let clump = vnoise(px * k * 0.08);
  return (d - 0.5) * 0.10 + (clump - 0.5) * 0.08;
}

// The forest behind, sprayed through masks: trunks and crowns in blue-green, softer the farther.
fn far_forest(p: vec2<f32>, floor_y: f32) -> f32 {
  var m = 0.0;
  let k = 1.0 / max(u.ppp, 1.0);
  let q = p * k;
  // trunks at a few places, their edges sprayed soft
  for (var i = 0; i < 5; i = i + 1) {
    let fi = f32(i);
    let x = (0.13 + fi * 0.21 + 0.05 * sin(fi * 7.1)) * u.size.x * k;
    let w = 9.0 + 7.0 * fract(fi * 0.618);
    let lean = (q.y - floor_y * k) * 0.03 * sin(fi * 3.3);
    let e = abs(q.x - x - lean) - w;
    m = max(m, 1.0 - smoothstep(-2.0, 6.0, e));
  }
  // the crowns: a band of soft lobes high up
  let lobes = 0.5 + 0.5 * sin(q.x * 0.045 + 1.3) * sin(q.x * 0.021 + 0.4);
  let top = u.size.y * k * (0.20 + 0.06 * lobes);
  m = max(m, 1.0 - smoothstep(top - 18.0, top + 10.0, q.y));
  return m;
}

@fragment fn fs_sheet(i: Full) -> @location(0) vec4<f32> {
  let p = i.pos.xy;
  let floor_y = u.ground.x;
  let y = p.y / u.size.y;
  // the canopy's light, high, falling to the understory's green
  let light_h = u.ground.z;
  let top = vec3<f32>(0.93, 0.91, 0.74);
  let mid = vec3<f32>(0.70, 0.80, 0.62);
  let low = vec3<f32>(0.50, 0.64, 0.52);
  var c = mix(top, mid, smoothstep(0.0, light_h + 0.25, y));
  c = mix(c, low, smoothstep(light_h + 0.25, 0.8, y));
  // a shaft of light from the gap, sprayed
  let shaft = exp(-sq(abs((p.x / u.size.x) - 0.55 + (y - 0.1) * 0.35)) * 30.0) * (1.0 - smoothstep(0.1, 0.75, y));
  c = c + vec3<f32>(0.10, 0.10, 0.04) * shaft;
  let ff = far_forest(p, floor_y);
  c = mix(c, vec3<f32>(0.52, 0.66, 0.60), ff * 0.5 * smoothstep(0.05, 0.4, y));
  // the soil, below the floor, and the colony's dark galleries cut into it
  if (p.y > floor_y) {
    let dy = (p.y - floor_y) / max(u.size.y - floor_y, 1.0);
    var soil = mix(vec3<f32>(0.70, 0.50, 0.30), vec3<f32>(0.52, 0.34, 0.20), dy);
    // strata, sprayed through a torn edge
    soil = soil * (0.94 + 0.06 * sin(p.y / u.ppp * 0.35 + vnoise(p / u.ppp * 0.05) * 4.0));
    // the gallery down to the garden and the chamber, sprayed dark through a cut mask
    let t0 = u.tunnel[0].xy;
    let t1 = u.tunnel[0].zw;
    let t2 = u.tunnel[1].xy;
    let t3 = u.tunnel[1].zw;
    let t4 = u.tunnel[2].xy;
    var dt = min(seg_dist(p, t0, t1), seg_dist(p, t1, t2));
    dt = min(dt, min(seg_dist(p, t2, t3), seg_dist(p, t3, t4)));
    let gw = 9.0 * u.ppp;
    let gq = (p - u.garden.xy) / max(u.garden.zw, vec2<f32>(1.0));
    let ge = (length(gq) - 1.0) * min(u.garden.z, u.garden.w);
    let hollow = min(dt - gw, ge);
    let dark = 1.0 - smoothstep(-1.5 * u.ppp, 2.5 * u.ppp, hollow);
    let rim = (1.0 - smoothstep(0.0, 5.0 * u.ppp, abs(hollow))) * 0.25;
    soil = soil * (1.0 - rim);
    c = mix(soil, vec3<f32>(0.25, 0.15, 0.10), dark);
  }
  c = c + vec3<f32>(spray(p));
  c = c * u.lamp.rgb;
  // by night the rear sheet is another one: sprayed indigo, the far forest darker on it, a moon in the gap
  let nt = u.lamp.a;
  if (nt > 0.001) {
    var n = mix(vec3<f32>(0.20, 0.25, 0.44), vec3<f32>(0.12, 0.16, 0.28), smoothstep(0.0, 0.75, y));
    n = mix(n, vec3<f32>(0.09, 0.12, 0.21), ff * 0.6 * smoothstep(0.05, 0.4, y));
    let mc = vec2<f32>(0.26 * u.size.x, 0.085 * u.size.y);
    let md = length(p - mc) / (u.size.x * 0.075);
    n = mix(n, vec3<f32>(0.95, 0.92, 0.78), 1.0 - smoothstep(0.92, 1.0, md));
    n = n + vec3<f32>(0.10, 0.10, 0.08) * exp(-md * md * 0.35) * (1.0 - smoothstep(0.92, 1.0, md) * 0.0);
    if (p.y > floor_y) {
      n = c * vec3<f32>(0.62, 0.62, 0.80);
    }
    n = n + vec3<f32>(spray(p) * 0.6);
    c = mix(c, n, nt);
  }
  return vec4<f32>(c, 1.0);
}

struct Inst {
  @location(0) pos: vec2<f32>,
  @location(1) ax: vec2<f32>,
  @location(2) ay: vec2<f32>,
  @location(3) pivot: vec2<f32>,
  @location(4) uv: vec4<f32>,
  @location(5) size: vec2<f32>,
  @location(6) ks: vec2<f32>,
  @location(7) color: vec4<f32>,
};

struct V {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) color: vec4<f32>,
  @location(2) ks: vec2<f32>,
  @location(3) tile: vec4<f32>,
  @location(4) local: vec2<f32>,
};

@vertex fn vs_piece(@builtin(vertex_index) vi: u32, s: Inst) -> V {
  let c = array<vec2<f32>, 6>(vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0))[vi];
  let l = c * s.size;
  let q = s.pos + s.ax * (l.x - s.pivot.x) + s.ay * (l.y - s.pivot.y);
  var o: V;
  o.pos = vec4<f32>(q.x / u.size.x * 2.0 - 1.0, 1.0 - q.y / u.size.y * 2.0, 0.0, 1.0);
  o.uv = s.uv.xy + c * s.uv.zw;
  o.color = s.color;
  o.ks = s.ks;
  o.tile = s.uv;
  o.local = l;
  return o;
}

fn in_tile(uv: vec2<f32>, t: vec4<f32>) -> vec2<f32> {
  return clamp(uv, t.xy, t.xy + t.zw);
}

@fragment fn fs_piece(i: V) -> @location(0) vec4<f32> {
  let texel = 1.0 / 2048.0;
  if (i.ks.x > 0.5) {
    // a shadow: the blurred paper, softer for a piece lifted higher
    let r = i.ks.y * texel;
    var a = textureSampleLevel(atlas, samp, in_tile(i.uv, i.tile), 0.0).g * 0.4;
    a = a + textureSampleLevel(atlas, samp, in_tile(i.uv + vec2<f32>(r, 0.0), i.tile), 0.0).g * 0.15;
    a = a + textureSampleLevel(atlas, samp, in_tile(i.uv - vec2<f32>(r, 0.0), i.tile), 0.0).g * 0.15;
    a = a + textureSampleLevel(atlas, samp, in_tile(i.uv + vec2<f32>(0.0, r), i.tile), 0.0).g * 0.15;
    a = a + textureSampleLevel(atlas, samp, in_tile(i.uv - vec2<f32>(0.0, r), i.tile), 0.0).g * 0.15;
    let s = a * i.color.a;
    return vec4<f32>(0.0, 0.0, 0.0, s);
  }
  let t = textureSampleLevel(atlas, samp, in_tile(i.uv, i.tile), 0.0);
  let m = t.r;
  // the paper's own fibre, and the pale core a scissor cut leaves along the edge
  let fibre = 0.88 + 0.22 * t.b;
  let rim = clamp((t.r - t.g) * 1.6, 0.0, 1.0);
  var c = i.color.rgb * fibre;
  c = mix(c, vec3<f32>(0.97, 0.93, 0.82), rim * 0.10);
  c = c * u.lamp.rgb;
  let a = m * i.color.a;
  return vec4<f32>(c * a, a);
}

// The print: grain of the stock, a little different each frame, the lamp's flicker and the lens's fall-off.
@fragment fn fs_print(i: Full) -> @location(0) vec4<f32> {
  let p = i.pos.xy;
  let k = 1.0 / max(u.ppp, 1.0);
  let r = hash2(floor(p * k * 1.4) + vec2<f32>(u.frame * 17.0, u.frame * 5.0));
  let d = (i.uv - 0.5) * vec2<f32>(1.0, u.size.y / u.size.x) ;
  let vig = smoothstep(0.35, 1.25, length(d * vec2<f32>(1.6, 0.85))) * 0.42;
  let flick = u.tunnel[2].z;
  let n = 0.045;
  let dark = vig + flick + n * max(0.5 - r, 0.0);
  let light = n * 0.5 * max(r - 0.5, 0.0);
  return vec4<f32>(vec3<f32>(light * 0.9, light * 0.85, light * 0.7), clamp(dark, 0.0, 0.9));
}

// a square, written as a product: WGSL's pow is undefined below 0, and NaN there on a phone (ci/regressions.py)
fn sq(x: f32) -> f32 {
  return x * x;
}
