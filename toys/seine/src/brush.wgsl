// A brush stroke, as a sign painter lays one with oil paint on sack cloth: a flat brush's bristles each
// leaving their own lane of paint (a little lighter or darker, a little longer or shorter at the ends), the
// paint running out along the stroke where it is laid dry, the edge never quite straight; or a round liner's
// even line for the contours. Premultiplied out; the sack's weave and the paint's ridges come later (sack.wgsl).
struct U { size: vec2<f32>, boil: f32, _p: f32 };
@group(0) @binding(0) var<uniform> u: U;
struct S {
  @location(0) a: vec2<f32>, @location(1) b: vec2<f32>, @location(2) w: vec2<f32>,
  @location(3) color: vec4<f32>, @location(4) k: vec4<f32>,
};
struct O {
  @builtin(position) pos: vec4<f32>,
  @location(0) q: vec2<f32>, @location(1) len_w: vec4<f32>, @location(2) color: vec4<f32>, @location(3) k: vec4<f32>,
};

fn h1(x: f32) -> f32 { return fract(sin(x * 91.3458) * 47453.5453); }
fn n1(x: f32) -> f32 { let i = floor(x); let f = fract(x); return mix(h1(i), h1(i + 1.0), f * f * (3.0 - 2.0 * f)); }

@vertex fn vs_main(@builtin(vertex_index) vi: u32, s: S) -> O {
  let d = s.b - s.a;
  let len = length(d);
  var dir = vec2<f32>(1.0, 0.0);
  if (len > 1e-3) { dir = d / len; }
  let nrm = vec2<f32>(-dir.y, dir.x);
  let wm = max(s.w.x, s.w.y);
  let reach = wm * 1.15 + 2.0;
  let c = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0))[vi];
  let along = select(-reach, len + reach, c.x > 0.0);
  let p = s.a + dir * along + nrm * reach * c.y;
  var o: O;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.q = vec2<f32>(along, reach * c.y);
  o.len_w = vec4<f32>(len, s.w.x, s.w.y, 0.0);
  o.color = s.color;
  o.k = s.k;
  return o;
}

@fragment fn fs_main(i: O) -> @location(0) vec4<f32> {
  let len = i.len_w.x;
  let t = clamp(i.q.x / max(len, 1e-3), 0.0, 1.0);
  let w = max(mix(i.len_w.y, i.len_w.z, t), 0.4);
  let v = i.q.y / w;
  let seed = i.k.y + u.boil * 17.0;
  var cov = 0.0;
  var tone = 1.0;
  if (i.k.x < 0.5) {
    // the flat brush: lanes of bristles
    let lanes = max(i.k.w, 3.0);
    let lane = floor((v * 0.5 + 0.5) * lanes);
    let hl = h1(lane * 1.37 + seed);
    let rag = 0.10 + 0.08 * n1(i.q.x * 0.21 + seed * 3.0);
    let side = 1.0 - smoothstep(1.0 - rag - 0.06, 1.0 - rag + 0.06, abs(v));
    let start = -w * 0.25 + (hl - 0.5) * w * 0.7;
    let stop = len + w * 0.2 + (h1(lane * 2.11 + seed + 5.0) - 0.5) * w * 0.9;
    let ends = smoothstep(start - 0.8, start + 0.8, i.q.x) * (1.0 - smoothstep(stop - 0.8, stop + 0.8, i.q.x));
    // the paint running out: each lane its own load, broken where the cloth's tooth takes the last of it
    let load = 1.0 - i.k.z * t * (0.55 + hl * 0.9);
    let tooth = n1(i.q.x * 0.9 + lane * 13.0 + seed) * 0.6 + n1(i.q.x * 0.23 + lane * 3.7) * 0.4;
    let dry = smoothstep(-0.05, 0.12, load - tooth * 0.85);
    cov = side * ends * mix(1.0, dry, step(0.001, i.k.z));
    tone = 1.0 + (hl - 0.5) * 0.16 + (n1(i.q.x * 0.35 + lane * 7.0) - 0.5) * 0.07;
  } else if (i.k.x < 1.5) {
    // the liner: an even line, round at its ends
    let x = clamp(i.q.x, 0.0, len);
    let d = length(vec2<f32>(i.q.x - x, i.q.y));
    let ww = w * (0.9 + 0.2 * n1(i.q.x * 0.15 + seed));
    cov = 1.0 - smoothstep(ww - 0.7, ww + 0.7, d);
    tone = 1.0;
  } else {
    // a dab: a short loaded touch, round-ended, its bristles showing a little
    let x = clamp(i.q.x, 0.0, len);
    let d = length(vec2<f32>((i.q.x - x) * 1.2, i.q.y)) / w;
    let rag = 0.85 + 0.15 * n1(atan2(i.q.y, i.q.x - x) * 3.0 + seed);
    cov = 1.0 - smoothstep(rag - 0.08, rag + 0.05, d);
    let lane = floor((v * 0.5 + 0.5) * 5.0);
    tone = 1.0 + (h1(lane + seed) - 0.5) * 0.12;
  }
  let a = clamp(cov, 0.0, 1.0) * i.color.a;
  return vec4<f32>(clamp(i.color.rgb * tone, vec3<f32>(0.0), vec3<f32>(1.0)) * a, a);
}
