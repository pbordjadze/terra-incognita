// A stroke of hot wax from a soft brush, as the figures are painted on top in liquid wax (a frame at a
// time): the segment a..b thickened by r, its bristles leaving streaks along it, the wax piling at its
// edges (`ridge`), loaded at the start and drier at the end. Written premultiplied, its alpha the wax's
// thickness.
struct D { size: vec2<f32>, scale: f32, _p: f32 };
@group(0) @binding(0) var<uniform> u: D;
struct S { @location(0) a: vec2<f32>, @location(1) b: vec2<f32>, @location(2) rsgk: vec4<f32>, @location(3) color: vec4<f32> };
struct O { @builtin(position) pos: vec4<f32>, @location(0) p: vec2<f32>, @location(1) a: vec2<f32>, @location(2) b: vec2<f32>, @location(3) rsgk: vec4<f32>, @location(4) color: vec4<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32, s: S) -> O {
  let a = s.a * u.scale; let b = s.b * u.scale; let r = max(s.rsgk.x * u.scale, 0.6);
  let reach = r * 1.3 + 1.5;
  var d = b - a;
  let len = length(d);
  var dir = vec2<f32>(1.0, 0.0);
  if (len > 1e-4) { dir = d / len; }
  let nrm = vec2<f32>(-dir.y, dir.x);
  let corner = array<vec2<f32>, 6>(vec2(-1.0,-1.0), vec2(1.0,-1.0), vec2(1.0,1.0), vec2(-1.0,-1.0), vec2(1.0,1.0), vec2(-1.0,1.0))[vi];
  let along = select(a - dir * reach, b + dir * reach, corner.x > 0.0);
  let p = along + nrm * reach * corner.y;
  var o: O;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.p = p; o.a = a; o.b = b; o.rsgk = vec4(r, s.rsgk.yzw); o.color = s.color;
  return o;
}
@fragment fn fs_main(i: O) -> @location(0) vec4<f32> {
  let ab = i.b - i.a;
  let l2 = max(dot(ab, ab), 1e-6);
  let h = clamp(dot(i.p - i.a, ab) / l2, 0.0, 1.0);
  let len = sqrt(l2);
  var dir = vec2<f32>(1.0, 0.0);
  if (len > 1e-3) { dir = ab / len; }
  let nrm = vec2(-dir.y, dir.x);
  let r = i.rsgk.x;
  let seed = i.rsgk.y;
  let ridge = i.rsgk.z;
  let grain = i.rsgk.w;
  let q = i.p - i.a - ab * h;
  let across = dot(i.p - i.a, nrm) / r;
  let alongpx = dot(i.p - i.a, dir);
  // a ragged edge: the brush's hairs don't all end together
  let rag = 1.0 + 0.16 * (noise2(vec2(alongpx / max(r * 0.7, 0.5), seed)) - 0.5) * (1.0 + grain);
  let d = length(q) / (r * rag);
  if (d > 1.0) { discard; }
  let edge = smoothstep(1.0, 0.82, d);
  // bristle streaks along the stroke
  let br = noise2(vec2(across * (3.0 + 4.0 * grain) + seed * 13.0, alongpx / (r * 6.0) + seed));
  let streak = mix(1.0, 0.45 + 0.75 * br, 0.55 * grain);
  // the wax piles up at the stroke's edges as the brush pushes it
  let pile = 1.0 + ridge * smoothstep(0.55, 0.92, d);
  // loaded at the start, drier toward the end
  let load = mix(1.12, 0.78, h * step(r * 1.5, len));
  let dens = clamp(i.color.a * edge * streak * pile * load, 0.0, 1.5);
  return vec4(i.color.rgb * dens, dens);
}
