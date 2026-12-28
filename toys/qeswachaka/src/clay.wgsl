struct BI {
  @location(0) a: vec4<f32>,   // xyz, radius at a
  @location(1) b: vec4<f32>,   // xyz, radius at b
  @location(2) c: vec4<f32>,   // rgb, material
  @location(3) e: vec4<f32>,   // seed, moved (1) or the set (0), -, -
};

struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) pa: vec2<f32>,
  @location(1) pb: vec2<f32>,
  @location(2) r: vec2<f32>,      // radii at a and b (px)
  @location(3) z: vec2<f32>,      // view depth at a and b (m)
  @location(4) c: vec4<f32>,
  @location(5) e: vec4<f32>,
  @location(6) len: f32,          // world length a to b (m)
};

@vertex fn vs_main(@builtin(vertex_index) vi: u32, i: BI) -> VO {
  var o: VO;
  let va = view(i.a.xyz);
  let vb = view(i.b.xyz);
  o.c = i.c; o.e = i.e;
  o.len = length(i.b.xyz - i.a.xyz);
  // a piece behind the lens isn't drawn
  if (va.z < 0.3 || vb.z < 0.3) {
    o.pos = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    return o;
  }
  let pa = screen(va);
  let pb = screen(vb);
  let ra = i.a.w / va.z * u.eye.w;
  let rb = i.b.w / vb.z * u.eye.w;
  o.pa = pa; o.pb = pb; o.r = vec2<f32>(ra, rb); o.z = vec2<f32>(va.z, vb.z);
  var d = pb - pa;
  let l = length(d);
  if (l < 1e-3) { d = vec2<f32>(1.0, 0.0); } else { d = d / l; }
  let n = vec2<f32>(-d.y, d.x);
  let m = max(ra, rb) + 1.5;
  let corner = array<vec2<f32>, 6>(vec2(0.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0),
                                    vec2(0.0, -1.0), vec2(1.0, 1.0), vec2(0.0, 1.0))[vi];
  let along = mix(-m, l + m, corner.x);
  let p = pa + d * along + n * m * corner.y;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.5, 1.0);
  return o;
}

@fragment fn fs_main(i: VO) -> FO {
  let px = i.pos.xy;
  let ab = i.pb - i.pa;
  let l2 = max(dot(ab, ab), 1e-6);
  let t = clamp(dot(px - i.pa, ab) / l2, 0.0, 1.0);
  let c = i.pa + ab * t;
  let rr = mix(i.r.x, i.r.y, t);
  let off = px - c;
  let d = length(off);
  let mat = i.c.w;
  // cotton wool and a dry tuft fray at their edges: fibres stick out past the round
  var reach = rr;
  if (mat > 2.5 && mat < 3.5) {
    reach = rr * (0.8 + 0.35 * noise3(vec3<f32>(px / max(u.size.w, 1.0) * 0.35, i.e.x)));
  }
  if (d > reach || rr < 0.25) { discard; }
  let h = sqrt(max(reach * reach - d * d, 0.0)) / max(reach, 1e-3);
  let zc = mix(i.z.x, i.z.y, t);
  let hw = h * rr / u.eye.w * zc;
  var o: FO;
  o.depth = clamp((zc - hw) / u.fwd.w, 0.0, 1.0);

  // the surface's normal in the camera's frame: across the piece from its axis, and toward the lens
  var n = normalize(vec3<f32>(off.x / max(reach, 1e-3), -off.y / max(reach, 1e-3), h + 0.02));
  // where on the piece this is, for its marks: along it (m) and around it
  let side = (off.x * -ab.y + off.y * ab.x) / sqrt(l2) / max(reach, 1e-3);
  let around = asin(clamp(side, -1.0, 1.0)) / 3.14159;
  let ring = t * i.len / max(rr / u.eye.w * zc * 2.0, 0.01) * 0.45 + around * 0.5;
  var seed = i.e.x;
  if (i.e.y > 0.5) { seed = seed + u.size.z * 0.37; }
  let q = vec3<f32>(t * i.len * 6.0, around * 2.0, h) * vec3<f32>(1.0, max(rr / u.eye.w * zc, 0.02) * 6.0, 1.0);
  let mk = marks(q, mat, fract(seed * 0.013) * 100.0, ring);
  n = normalize(n + vec3<f32>(mk.x, mk.y, 0.0) * 0.35);

  o.color = vec4<f32>(shade(n, i.c.rgb, mat, q, h, ring), 1.0);
  o.info = info_of(o.depth, i.e.y);
  return o;
}
