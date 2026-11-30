// The glass under the camera (glass.rs): one board of wet oil paint, kept from phase to phase. Three passes:
// `smear` wipes the last phase and drags its wet paint along the water's way (so its traces stay, smeared),
// `brush` lays this phase's strokes over it (bristles, the load running out, the wet paint beneath picked up
// into the stroke), and `shot` photographs it: the paint's relief lit from the rostrum lamps, at the film's
// exposure. The paint's alpha is its thickness, which the strokes heap up and the wipes scrape away.

struct U {
  size: vec2<f32>,      // the board, px
  grid: vec2<f32>,      // the flow grid, cells
  phase: f32,           // the phase painted now (its seed)
  frame: f32,           // the film's frame shown now (24 a second)
  ppp: f32,             // board px per point
  flick: f32,           // the exposure's flicker
  board: vec4<f32>,     // the bare board's colour
  shot: vec4<f32>,      // the shot's board size (px), weave (px)
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var paint: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;
@group(0) @binding(3) var flow: texture_2d<f32>;

fn hash(p: vec2<f32>) -> f32 {
  var q = fract(p * vec2<f32>(123.34, 456.21));
  q += dot(q, q + 45.32);
  return fract(q.x * q.y);
}
fn h1(x: f32) -> f32 { return fract(sin(x * 12.9898) * 43758.5453); }
fn vnoise(x: f32) -> f32 {
  let i = floor(x);
  let f = fract(x);
  let s = f * f * (3.0 - 2.0 * f);
  return mix(h1(i), h1(i + 1.0), s);
}
fn vnoise2(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let s = f * f * (3.0 - 2.0 * f);
  let a = hash(i);
  let b = hash(i + vec2(1.0, 0.0));
  let c = hash(i + vec2(0.0, 1.0));
  let d = hash(i + vec2(1.0, 1.0));
  return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_full(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

// The flow grid, bilinear by hand (its texels are 32-bit floats, which not every GPU filters): where the
// wet paint here came from over one phase (board px), and how hard this phase's wipe is.
fn flow_at(uv: vec2<f32>) -> vec4<f32> {
  let g = clamp(uv * u.grid - 0.5, vec2(0.0), u.grid - 1.0);
  let i = vec2<i32>(floor(g));
  let f = g - floor(g);
  let m = vec2<i32>(u.grid) - 1;
  let a = textureLoad(flow, min(i, m), 0);
  let b = textureLoad(flow, min(i + vec2(1, 0), m), 0);
  let c = textureLoad(flow, min(i + vec2(0, 1), m), 0);
  let d = textureLoad(flow, min(i + vec2(1, 1), m), 0);
  return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

// The wipe and the drag: the last phase's paint, taken from where the water brought it, and scraped back
// toward the board in streaks along the scrape, leaving a stain of what was there.
@fragment fn fs_smear(i: VO) -> @location(0) vec4<f32> {
  let fl = flow_at(i.uv);
  let d = fl.xy / u.size;
  // paint can't come from off the board: there the water brings nothing, and what is here stays
  let here = textureSampleLevel(paint, samp, i.uv, 0.0);
  let ua = i.uv - d;
  let ub = i.uv - d * 2.2;
  let ina = all(ua >= vec2(0.0)) && all(ua <= vec2(1.0));
  let inb = all(ub >= vec2(0.0)) && all(ub <= vec2(1.0));
  let a = select(here, textureSampleLevel(paint, samp, ua, 0.0), ina);
  let b = select(a, textureSampleLevel(paint, samp, ub, 0.0), inb);
  var col = mix(a.rgb, b.rgb, 0.3);
  var h = mix(a.a, b.a, 0.3);
  // wet into wet: the paint beside it runs together a little where it is thick
  let side = vec2<f32>(1.5 * u.ppp) / u.size;
  let n1 = textureSampleLevel(paint, samp, clamp(ua + side, vec2(0.0), vec2(1.0)), 0.0);
  let n2 = textureSampleLevel(paint, samp, clamp(ua - side, vec2(0.0), vec2(1.0)), 0.0);
  col = mix(col, (n1.rgb + n2.rgb) * 0.5, 0.25 * smoothstep(0.2, 1.0, h));
  // the rag's streaks run along the drag (or across the board where nothing moves)
  let dir = select(vec2<f32>(1.0, 0.0), normalize(fl.xy), length(fl.xy) > 0.05);
  let px = i.uv * u.size;
  let across = dot(px, vec2<f32>(-dir.y, dir.x)) / u.ppp;
  let along = dot(px, dir) / u.ppp;
  let streak = vnoise(across * 0.9 + u.phase * 7.3) * 0.6 + vnoise2(vec2(across * 0.25, along * 0.04) + u.phase) * 0.6;
  let wipe = clamp(fl.z * (0.55 + 0.8 * streak), 0.0, 1.0);
  let stain = mix(u.board.rgb, col, 0.42);
  col = mix(col, stain, wipe);
  h = clamp(h * (1.0 - 0.85 * wipe) * 0.93, 0.0, 3.0);
  return vec4<f32>(col, h);
}

// ---- the brush ----
struct S {
  @location(0) ab: vec4<f32>,     // the segment's ends, px
  @location(1) ws: vec4<f32>,     // half-width at a and b, the stroke's length run at a and b (px)
  @location(2) color: vec4<f32>,  // the paint, and how loaded the brush is
  @location(3) p: vec4<f32>,      // seed, the stroke's whole length (px), pickup, kind
};
struct BO {
  @builtin(position) pos: vec4<f32>,
  @location(0) q: vec2<f32>,              // along (px from a), across (px)
  @location(1) @interpolate(flat) ws: vec4<f32>,
  @location(2) @interpolate(flat) color: vec4<f32>,
  @location(3) @interpolate(flat) p: vec4<f32>,
  @location(4) @interpolate(flat) len: f32,
  @location(5) uv: vec2<f32>,
  @location(6) @interpolate(flat) dir: vec2<f32>, // the stroke's way on the board
};
@vertex fn vs_brush(@builtin(vertex_index) vi: u32, s: S) -> BO {
  let a = s.ab.xy;
  let b = s.ab.zw;
  let d = b - a;
  let len = length(d);
  var dir = vec2<f32>(1.0, 0.0);
  if (len > 1e-4) { dir = d / len; }
  let nrm = vec2<f32>(-dir.y, dir.x);
  let reach = max(s.ws.x, s.ws.y) * 1.25 + 1.0;
  let corner = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0))[vi];
  let along = select(-reach, len + reach, corner.x > 0.0);
  let p = a + dir * along + nrm * reach * corner.y;
  var o: BO;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.q = vec2<f32>(along, reach * corner.y);
  o.ws = s.ws;
  o.color = s.color;
  o.p = s.p;
  o.len = len;
  o.uv = p / u.size;
  o.dir = dir;
  return o;
}

@fragment fn fs_brush(i: BO) -> @location(0) vec4<f32> {
  let len = i.len;
  let t = clamp(i.q.x / max(len, 1e-3), 0.0, 1.0);
  let w = max(mix(i.ws.x, i.ws.y, t), 0.4);
  let seed = i.p.x;
  let total = max(i.p.y, 1.0);
  let kind = i.p.w;
  // how far along the whole stroke (px), and the shape's distance (round ends past the segment)
  let s = mix(i.ws.z, i.ws.w, t) + min(i.q.x, 0.0) + max(i.q.x - len, 0.0);
  let past = max(-i.q.x, 0.0) + max(i.q.x - len, 0.0);
  let r = length(vec2<f32>(past, i.q.y)) / w;
  let v = i.q.y / w;
  let prog = clamp(s / total, 0.0, 1.0);
  // a ragged edge, as a loaded brush leaves
  let edge = 1.0 - 0.22 * vnoise(s * 0.35 / u.ppp + seed * 31.0);
  var cov = 1.0 - smoothstep(edge - 0.18, edge, r);
  // the bristles: streaks of more and less paint across the stroke
  let nb = clamp(w / u.ppp * 1.6, 3.0, 30.0);
  let bx = (v * 0.5 + 0.5) * nb;
  let streak = mix(vnoise(bx * 2.1 + seed * 13.0), vnoise(bx * 5.3 + seed * 3.0), 0.35);
  let bristle = h1(floor(bx) + seed * 7.0);
  var col = i.color.rgb;
  if (kind < 0.5) {
    // a brush: the load runs out toward the end, the bristles dropping out one by one (dry brush), and
    // at the very end they part and fray
    let left = i.color.a * (1.25 - prog * 0.9);
    cov *= smoothstep(bristle * 0.95 - 0.06, bristle * 0.95 + 0.06, left);
    let tail = (s - total * 0.82) / max(total * 0.18, 1.0);
    cov *= 1.0 - smoothstep(bristle * 0.8 + 0.1, bristle * 0.8 + 0.3, tail);
    // the grooves the bristles leave: less paint between them
    cov *= 0.72 + 0.28 * smoothstep(0.15, 0.75, streak);
    col *= 0.93 + 0.14 * streak + 0.06 * (bristle - 0.5);
  } else if (kind < 1.5) {
    // a knife (spatula): flat, hard-edged, thick, its scrape lines faint
    cov = 1.0 - smoothstep(0.9, 1.0, r);
    col *= 0.95 + 0.08 * vnoise(bx * 4.0 + seed);
  } else if (kind > 2.5) {
    // a smear: a dry brush pulled through the wet paint, carrying what was behind it along its way
    cov *= 0.55 + 0.45 * smoothstep(0.1, 0.7, streak);
    cov *= 1.0 - smoothstep(0.75, 1.0, prog) * (0.5 + 0.5 * bristle);
    let back = i.uv - i.dir * (w * 2.2 * i.color.a + 2.0 * u.ppp) / u.size;
    let carried = textureSampleLevel(paint, samp, back, 0.0).rgb;
    col = mix(carried, i.color.rgb, clamp(i.p.z, 0.0, 1.0)) * (0.94 + 0.12 * streak);
    return vec4<f32>(col, clamp(cov * 0.8, 0.0, 1.0));
  } else {
    // a dab: a round push of the brush's tip
    cov = (1.0 - smoothstep(edge - 0.3, edge, length(vec2<f32>(i.q.x - len * 0.5, i.q.y)) / w)) * (0.8 + 0.2 * streak);
  }
  // wet into wet: what was on the board here is dragged into the stroke, more as the stroke goes on
  let under = textureSampleLevel(paint, samp, i.uv, 0.0).rgb;
  col = mix(col, under, clamp(i.p.z * (0.35 + 0.65 * prog) * (0.6 + 0.6 * streak), 0.0, 0.9));
  return vec4<f32>(col, clamp(cov, 0.0, 1.0));
}

// ---- the shot ----
@fragment fn fs_shot(i: VO) -> @location(0) vec4<f32> {
  // the gate weave: the film sits a little differently in the gate each frame
  let weave = (vec2<f32>(h1(u.frame * 1.31), h1(u.frame * 2.17 + 4.0)) - 0.5) * u.shot.z;
  let uv = i.uv + weave / u.size;
  let px = 1.0 / u.size;
  let c = textureSampleLevel(paint, samp, uv, 0.0);
  let hl = textureSampleLevel(paint, samp, uv - vec2(px.x, 0.0), 0.0).a;
  let hr = textureSampleLevel(paint, samp, uv + vec2(px.x, 0.0), 0.0).a;
  let hu = textureSampleLevel(paint, samp, uv - vec2(0.0, px.y), 0.0).a;
  let hd = textureSampleLevel(paint, samp, uv + vec2(0.0, px.y), 0.0).a;
  // the paint's relief, lit by the rostrum's lamps from the upper left: impasto catching the light,
  // heavy where the race is laid on thick, faint in the sky and on the still water
  let race = smoothstep(0.6, 5.0, length(flow_at(uv).xy) / u.ppp);
  let k = (0.35 + 1.5 * race) / u.ppp;
  let n = normalize(vec3<f32>((hl - hr) * k, (hu - hd) * k, 1.0));
  let l = normalize(vec3<f32>(-0.55, -0.65, 0.75));
  let diff = dot(n, l) / l.z;
  let hv = normalize(l + vec3<f32>(0.0, 0.0, 1.0));
  let spec = pow(max(dot(n, hv), 0.0), 40.0) * smoothstep(0.2, 1.2, c.a) * (0.3 + 0.7 * race);
  // where the paint is thin the board's grain shows through
  let grain = vnoise2(i.uv * u.size / (2.2 * u.ppp)) - 0.5;
  var col = c.rgb * (0.88 + 0.12 * diff) + vec3<f32>(spec * 0.22);
  col += grain * 0.05 * (1.0 - smoothstep(0.0, 0.8, c.a));
  // the lens falls off toward the corners; the exposure flickers a little frame to frame
  let e = i.uv - 0.5;
  col *= (1.0 - 0.28 * dot(e, e)) * (1.0 + u.flick);
  return vec4<f32>(clamp(col, vec3(0.0), vec3(1.0)), 1.0);
}
