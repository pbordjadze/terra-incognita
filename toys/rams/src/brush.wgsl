// A stroke of gouache from a flat brush, laid on paper: opaque, matte, its colour a little uneven where the
// paint wasn't mixed through, its edges ragged where the bristles splay, and, as the brush runs out toward
// the stroke's end, dry: the bristles leave streaks with the paper between them. Each stroke is one
// instance: from `a` to `b` (px), half as wide as `w`, its own seed, how dry it runs (`dry`), how ragged its
// edges are (`rag`), its colour (straight, alpha its cover), and how it was laid (`look`: x 1 for a flat wash,
// y the strength of the fine bristle marks a wash keeps).
//
// A wash is how the film's large areas sit (its sky, its ground, a coat): a loaded brush pulled across in
// one go, the paint opaque and even, keeping only fine low streaks of the bristles along the pull, no dry
// gaps, a clean edge. The broken, dry stroke is for dust and scumble.

struct U { size: vec2<f32>, ppp: f32, _p: f32 };
@group(0) @binding(0) var<uniform> u: U;

struct S {
  @location(0) a: vec2<f32>,
  @location(1) b: vec2<f32>,
  @location(2) wsdr: vec4<f32>,
  @location(3) color: vec4<f32>,
  @location(4) look: vec4<f32>,
};
struct O {
  @builtin(position) pos: vec4<f32>,
  @location(0) q: vec2<f32>,
  @location(1) wsdr: vec4<f32>,
  @location(2) color: vec4<f32>,
  @location(3) len: f32,
  @location(4) look: vec4<f32>,
};

@vertex fn vs_main(@builtin(vertex_index) vi: u32, s: S) -> O {
  let w = max(s.wsdr.x, 0.4);
  let d = s.b - s.a;
  let len = length(d);
  var dir = vec2<f32>(1.0, 0.0);
  if (len > 1e-4) { dir = d / len; }
  let nrm = vec2<f32>(-dir.y, dir.x);
  let corner = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0))[vi];
  let pad = w * 1.3 + 1.5;
  let along = select(-pad, len + pad, corner.x > 0.0);
  let across = corner.y * pad;
  let p = s.a + dir * along + nrm * across;
  var o: O;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.q = vec2<f32>(along, across);
  o.wsdr = s.wsdr;
  o.color = s.color;
  o.len = len;
  o.look = s.look;
  return o;
}

fn h1(x: f32) -> f32 { return fract(sin(x * 127.1 + 311.7) * 43758.5453); }
fn n1(x: f32) -> f32 {
  let i = floor(x);
  let f = fract(x);
  let w = f * f * (3.0 - 2.0 * f);
  return mix(h1(i), h1(i + 1.0), w);
}
fn h2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn n2(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(h2(i), h2(i + vec2(1.0, 0.0)), w.x), mix(h2(i + vec2(0.0, 1.0)), h2(i + vec2(1.0, 1.0)), w.x), w.y);
}

@fragment fn fs_main(i: O) -> @location(0) vec4<f32> {
  let w = max(i.wsdr.x, 0.4);
  let seed = i.wsdr.y;
  let dry = i.wsdr.z;
  let rag = i.wsdr.w;
  let ppp = max(u.ppp, 1.0);
  let len = max(i.len, 1e-3);
  let x = i.q.x;
  let v = i.q.y / w;
  let t = x / len;

  // the brush's width: full where it went down, lifting off toward the end
  let lift = mix(mix(1.0, 0.6, smoothstep(0.72, 1.08, t)), 1.0, clamp(i.look.x, 0.0, 1.0));
  // the edges, ragged where the bristles splay (in px along, so a long stroke is no smoother)
  let wob = (n1(x / (w * 2.2) + seed * 17.0) - 0.5) * 0.35 + (n1(x / max(w * 0.35, 1.5 * ppp) + seed * 5.0) - 0.5) * 0.3 + (n1(x / (1.2 * ppp) + seed * 3.0) - 0.5) * 0.12;
  let edge = lift * (1.0 - rag * (0.18 + wob));
  var inside = edge - abs(v);
  // where the brush landed: a rounded, slightly fat end
  if (x < 0.0) {
    inside = edge * 1.04 - length(vec2<f32>(x / w * 1.25, v));
  }
  if (x > len) {
    inside = edge - length(vec2<f32>((x - len) / w * 1.2, v * (1.0 + 0.4 * (x - len) / w)));
  }
  let cover = clamp(inside * w / (0.8 * ppp) + 0.5, 0.0, 1.0);

  // the bristles: streaks that run the stroke's length
  let bristle = n2(vec2<f32>(i.q.y / (1.1 * ppp) + seed * 31.0, x / (w * 9.0) + seed));
  let clump = n2(vec2<f32>(i.q.y / (3.5 * ppp) + seed * 7.0, x / (w * 4.0)));
  // the paint running out: from (1 - dry) of the way along, gaps open between the bristles
  let out = clamp((t - (1.0 - dry)) / max(dry * 0.6, 0.05), 0.0, 1.0) * step(0.001, dry);
  let streak = smoothstep(out * 1.15 - 0.15, out * 1.15, bristle * 0.7 + clump * 0.3);
  // at the ragged edge the bristles also part a little
  let side = smoothstep(0.55, 1.0, abs(v)) * rag * 0.5;
  let gap = select(streak, 1.0, out <= 0.0) * (1.0 - side * (1.0 - bristle));
  let wash = clamp(i.look.x, 0.0, 1.0);
  let a = cover * mix(gap, 1.0, wash) * i.color.a;

  // the colour: not mixed quite through (lighter and darker runs of pigment along the bristles), a
  // touch more pigment where the brush first pressed down
  // a wash keeps only the bristles' fine marks along the pull, and the brush's gentle fading as it goes
  let fine = n2(vec2<f32>(i.q.y / (0.7 * ppp) + seed * 13.0, x / (w * 14.0) + seed));
  let runs_dry = (clump - 0.5) * 0.1 + (bristle - 0.5) * 0.05;
  let runs_wash = ((fine - 0.5) * 0.7 + (clump - 0.5) * 0.3) * i.look.y + (t - 0.5) * 0.02;
  let runs = mix(runs_dry, runs_wash, wash);
  let press = 1.0 - 0.06 * (1.0 - wash) * (1.0 - smoothstep(0.0, 0.25, t));
  let rgb = clamp(i.color.rgb * (1.0 + runs) * press, vec3<f32>(0.0), vec3<f32>(1.0));
  return vec4<f32>(rgb * a, a);
}
