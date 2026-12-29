// One stroke of a stiff brush loaded with acrylic, laid on the canvas: a quadratic curve a..b..c (pixels), `w`
// its half width. Its bristles leave their own streaks, each carrying its own load of paint, so a stroke dries
// out unevenly toward its end (`dry`), and its edge is ragged where the bristles splay. The colour is straight
// RGB and an opacity; the pass blends premultiplied, over what was painted before (the canvas is never wiped).
// The same brush as Hatchlings' (toys/hatchlings/src/brush.wgsl), copied so each toy keeps its own.
struct U { size: vec2<f32>, ppp: f32, _p: f32 };
@group(0) @binding(0) var<uniform> u: U;

struct S {
  @location(0) a: vec2<f32>,
  @location(1) b: vec2<f32>,
  @location(2) c: vec2<f32>,
  @location(3) wsd: vec4<f32>,
  @location(4) color: vec4<f32>,
};
struct O {
  @builtin(position) pos: vec4<f32>,
  @location(0) g: vec4<f32>,
  @location(1) k: vec4<f32>,
  @location(2) color: vec4<f32>,
};

const SEG: u32 = 6u;

fn bez(a: vec2<f32>, b: vec2<f32>, c: vec2<f32>, t: f32) -> vec2<f32> {
  return mix(mix(a, b, t), mix(b, c, t), t);
}

@vertex fn vs_main(@builtin(vertex_index) vi: u32, s: S) -> O {
  let seg = vi / 6u;
  let corner = array<vec2<f32>, 6>(vec2(0.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(0.0, -1.0), vec2(1.0, 1.0), vec2(0.0, 1.0))[vi % 6u];
  let t = (f32(seg) + corner.x) / f32(SEG);
  let w = s.wsd.x;
  var d = 2.0 * ((1.0 - t) * (s.b - s.a) + t * (s.c - s.b));
  if (dot(d, d) < 1e-6) { d = s.c - s.a; }
  if (dot(d, d) < 1e-6) { d = vec2<f32>(1.0, 0.0); }
  let tan = normalize(d);
  let nrm = vec2<f32>(-tan.y, tan.x);
  let len = 0.5 * (length(s.c - s.a) + length(s.b - s.a) + length(s.c - s.b));
  // the ends reach out a half width further, for the round of the brush's tip
  var ext = 0.0;
  if (seg == 0u && corner.x < 0.5) { ext = -w - 1.0; }
  if (seg == SEG - 1u && corner.x > 0.5) { ext = w + 1.0; }
  let p = bez(s.a, s.b, s.c, t) + tan * ext + nrm * corner.y * (w * 1.15 + 1.5);
  var o: O;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.g = vec4<f32>(t * len + ext, corner.y * (w * 1.15 + 1.5), len, w);
  o.k = vec4<f32>(s.wsd.y, s.wsd.z, s.wsd.w, 0.0);
  o.color = s.color;
  return o;
}

fn h1(x: f32) -> f32 { return fract(sin(x * 127.1) * 43758.5453); }
fn h2(x: f32, y: f32) -> f32 { return fract(sin(x * 127.1 + y * 311.7) * 43758.5453); }
fn vnoise(x: f32, seed: f32) -> f32 {
  let i = floor(x);
  let f = fract(x);
  let s = f * f * (3.0 - 2.0 * f);
  return mix(h2(i, seed), h2(i + 1.0, seed), s);
}

@fragment fn fs_main(i: O) -> @location(0) vec4<f32> {
  let along = i.g.x;
  let across = i.g.y;
  let len = max(i.g.z, 1.0);
  let w = max(i.g.w, 0.5);
  let seed = i.k.x;
  let dry = i.k.y;
  let px = max(i.k.z, 0.6) * u.ppp;
  let t = clamp(along / len, 0.0, 1.0);
  // the brush pressed down at the start, lifting off at the end
  let half = w * (0.85 + 0.15 * sin(3.14159 * min(t * 1.6, 1.0))) * (1.0 - 0.4 * smoothstep(0.75, 1.0, t));
  // splayed bristles: the edge wanders along the stroke
  let rag = (vnoise(along / max(w * 1.2, 3.0), seed) - 0.5) * 0.3 * half;
  // the bristles, wandering a little across as the brush is dragged
  let n = clamp(2.0 * w / px, 3.0, 40.0);
  let wander = (vnoise(along / max(w * 3.0, 8.0), seed + 9.0) - 0.5) * 1.2;
  let q = clamp(across / max(half, 0.5) * 0.5 + 0.5, 0.0, 1.0) * n + wander;
  let bi = floor(q);
  let bf = fract(q);
  let hb = h2(bi, seed * 3.7);
  // each bristle meets the cel a little before or after the others, and leaves it at its own place
  let start = -half * (0.2 + 0.5 * hb);
  var dist = abs(across) - (half + rag);
  dist = max(dist, start - along);
  if (along > len) { dist = max(dist, (along - len) * 1.5 - half * hb); }
  let body = clamp(0.5 - dist / max(u.ppp * 0.6, 0.8), 0.0, 1.0);
  // paint carried by this bristle (neighbours share some: bristles clump)
  let load = mix(hb, vnoise(q * 0.3, seed + 5.0), 0.45);
  // it runs dry toward the end, bristle by bristle, so the tail breaks into streaks
  let reach = 1.0 - dry * (1.0 - load) * 1.5;
  let wet = 1.0 - smoothstep(reach - 0.06, reach + 0.04, t);
  // and where it is thin, it drags in broken streaks over the cel's tooth
  let tooth = vnoise(along / (5.0 * u.ppp) + bi * 7.31, seed + 2.0);
  let thin = clamp((t - reach + 0.35) / 0.35, 0.0, 1.0) * dry;
  let skip = smoothstep(thin * 0.9 - 0.1, thin * 0.9 + 0.1, tooth);
  let groove = 1.0 - (0.06 + 0.12 * h2(bi, seed + 1.0)) * pow(abs(bf - 0.5) * 2.0, 3.0);
  // paint not quite mixed on the brush: each bristle a little lighter or darker; lighter as it thins
  let ridge = 0.88 + 0.24 * load + 0.08 * t;
  let a = i.color.a * body * wet * skip * (0.85 + 0.15 * load);
  let rgb = clamp(i.color.rgb * groove * ridge, vec3<f32>(0.0), vec3<f32>(1.0));
  return vec4<f32>(rgb * a, a);
}
