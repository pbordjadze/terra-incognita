// A stroke of hot wax from a soft brush, as the figures are painted on top in liquid wax (a frame at a
// time, fast, because the wax sets in moments): the segment a..b thickened by r, its bristles leaving
// streaks along it, its edge ragged where the wax set before the hairs left it, the wax piling at its
// edges (`ridge`), loaded at the start and drier at the end, where a dry brush skips over the board's
// tooth (`grain`). Written premultiplied, its alpha the wax's thickness. Drawn as an eraser, the same
// stroke is a scrape: the wax it covers lifted back to the ground.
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
  let rag = 1.0 + 0.30 * (noise2(vec2(alongpx / max(r * 0.6, 0.5), seed)) - 0.5) * (1.0 + grain)
    + 0.10 * (noise2(vec2(alongpx / max(r * 0.15, 0.5), seed + 3.0)) - 0.5);
  let d = length(q) / (r * rag);
  if (d > 1.0) { discard; }
  // (hot wax on a hot plate spreads as it lands: the edge feathers out, it isn't cut)
  let edge = smoothstep(1.0, 0.68, d);
  // bristle streaks along the stroke
  let br = noise2(vec2(across * (3.0 + 4.0 * grain) + seed * 13.0, alongpx / (r * 6.0) + seed));
  let streak = mix(1.0, 0.40 + 0.85 * br, 0.6 * grain);
  // a dry brush skips: the board's tooth left bare in flecks, more toward the stroke's end and edges
  let tooth = noise2(i.p / clamp(r * 0.22, 1.1, 2.6 * u.scale * 1.5) + vec2(seed * 7.0, 0.0));
  let dry = grain * (0.25 + 0.5 * h + 0.4 * smoothstep(0.4, 1.0, d));
  let skip = smoothstep(dry * 0.62 - 0.08, dry * 0.62 + 0.08, tooth);
  // the wax piles up at the stroke's edges as the brush pushes it
  let pile = 1.0 + ridge * smoothstep(0.55, 0.92, d);
  // loaded at the start, drier toward the end
  let load = mix(1.12, 0.78, h * step(r * 1.5, len));
  // (a scrape, its colour marked below zero, can lift at most all the wax there is)
  let most = select(1.5, 1.0, i.color.r < 0.0);
  let dens = clamp(i.color.a * edge * streak * pile * load * skip, 0.0, most);
  return vec4(max(i.color.rgb, vec3(0.0)) * dens, dens);
}
