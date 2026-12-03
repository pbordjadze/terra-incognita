// The puppets under the camera: every piece of shell an ellipsoid, every wire, jaw and antenna a capsule,
// found exactly where the camera's ray meets it, lit by the stage lamps. Two entry points: `fs_shadow`
// darkens the bark where a piece stands between it and the lamp (each pixel once, by the stencil), and
// `fs_main` draws the pieces themselves, nearest first by the depth test.

struct P {
  @location(0) c: vec4<f32>,
  @location(1) m0: vec4<f32>,
  @location(2) m1: vec4<f32>,
  @location(3) m2: vec4<f32>,
  @location(4) quad: vec4<f32>,
  @location(5) shade: vec4<f32>,
  @location(6) mat: vec4<f32>,
  @location(7) look: vec4<f32>,
};
struct PO {
  @builtin(position) pos: vec4<f32>,
  @location(0) @interpolate(flat) c: vec4<f32>,
  @location(1) @interpolate(flat) m0: vec4<f32>,
  @location(2) @interpolate(flat) m1: vec4<f32>,
  @location(3) @interpolate(flat) m2: vec4<f32>,
  @location(4) @interpolate(flat) mat: vec4<f32>,
  @location(5) @interpolate(flat) look: vec4<f32>,
};

fn corner(vi: u32) -> vec2<f32> {
  return array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0))[vi];
}

fn out(p: P, q: vec4<f32>, vi: u32) -> PO {
  let px = q.xy + corner(vi) * q.zw;
  var o: PO;
  o.pos = vec4<f32>(px.x / u.size.x * 2.0 - 1.0, 1.0 - px.y / u.size.y * 2.0, 0.0, 1.0);
  o.c = p.c; o.m0 = p.m0; o.m1 = p.m1; o.m2 = p.m2; o.mat = p.mat; o.look = p.look;
  return o;
}

@vertex fn vs_main(@builtin(vertex_index) vi: u32, p: P) -> PO { return out(p, p.quad, vi); }
@vertex fn vs_shadow(@builtin(vertex_index) vi: u32, p: P) -> PO {
  // a piece that casts no shadow (the thread) gets an empty box
  return out(p, p.shade * (1.0 - p.look.w), vi);
}

// Where the ray (ro, rd) first meets the piece: (t, normal), t < 0 for a miss.
fn hit(i: PO, ro0: vec3<f32>, rd: vec3<f32>) -> vec4<f32> {
  // start the ray just short of the piece, so a thin one's sums keep their precision
  let t0 = max(dot(i.c.xyz - ro0, rd) - 20.0, 0.0);
  let ro = ro0 + rd * t0;
  let found = hit_near(i, ro, rd);
  if (found.x < 0.0) { return found; }
  return vec4<f32>(found.x + t0, found.yzw);
}

fn hit_near(i: PO, ro: vec3<f32>, rd: vec3<f32>) -> vec4<f32> {
  if (i.c.w < 0.5) {
    let q = ro - i.c.xyz;
    let o2 = vec3<f32>(dot(i.m0.xyz, q), dot(i.m1.xyz, q), dot(i.m2.xyz, q));
    let d2 = vec3<f32>(dot(i.m0.xyz, rd), dot(i.m1.xyz, rd), dot(i.m2.xyz, rd));
    let a = dot(d2, d2);
    let b = dot(o2, d2);
    let c = dot(o2, o2) - 1.0;
    let h = b * b - a * c;
    if (h < 0.0) { return vec4<f32>(-1.0); }
    let t = (-b - sqrt(h)) / a;
    let pl = o2 + d2 * t;
    let n = normalize(i.m0.xyz * pl.x + i.m1.xyz * pl.y + i.m2.xyz * pl.z);
    return vec4<f32>(t, n);
  }
  // a capsule (after Inigo Quilez's)
  let pa = i.c.xyz;
  let pb = i.m0.xyz;
  let r = i.m0.w;
  let ba = pb - pa;
  let oa = ro - pa;
  let baba = dot(ba, ba);
  let bard = dot(ba, rd);
  let baoa = dot(ba, oa);
  let rdoa = dot(rd, oa);
  let oaoa = dot(oa, oa);
  let a = baba - bard * bard;
  let b = baba * rdoa - baoa * bard;
  let c = baba * oaoa - baoa * baoa - r * r * baba;
  let h = b * b - a * c;
  var t = -1.0;
  if (h >= 0.0 && abs(a) > 1e-8) {
    let t0 = (-b - sqrt(h)) / a;
    let y = baoa + t0 * bard;
    if (y > 0.0 && y < baba) { t = t0; }
  }
  if (t < 0.0) {
    // the round ends
    for (var e = 0; e < 2; e = e + 1) {
      let cc = select(pb, pa, e == 0);
      let o = ro - cc;
      let bb = dot(rd, o);
      let c2 = dot(o, o) - r * r;
      let h2 = bb * bb - c2;
      if (h2 >= 0.0) {
        let te = -bb - sqrt(h2);
        if (t < 0.0 || te < t) { t = te; }
      }
    }
  }
  if (t < 0.0) { return vec4<f32>(-1.0); }
  let p = ro + rd * t;
  let hh = clamp(dot(p - pa, ba) / max(baba, 1e-8), 0.0, 1.0);
  let n = normalize(p - pa - ba * hh);
  return vec4<f32>(t, n);
}

struct FO { @location(0) color: vec4<f32>, @builtin(frag_depth) depth: f32 };

@fragment fn fs_main(i: PO) -> FO {
  let ro = ray_o(i.pos.xy);
  let rd = view_dir();
  let hn = hit(i, ro, rd);
  if (hn.x < 0.0) { discard; }
  let n = hn.yzw;
  let p = ro + rd * hn.x;
  let kind = i.look.y;
  let seed = i.look.z;
  // the surface: a shell's fine pits and its polish worn in patches; wire's draw marks; wax's drips
  let lp = (p - i.c.xyz) * 9.0 + vec3<f32>(seed * 3.7, seed * 1.3, 0.0);
  let pit = noise3(lp * 2.2);
  let patch_ = noise3(lp * 0.35);
  var alb = i.mat.rgb * (0.82 + 0.36 * patch_);
  var spec = i.look.x * (0.55 + 0.6 * pit);
  if (kind > 0.5 && kind < 1.5) { spec = spec * (0.7 + 0.6 * noise3(vec3<f32>(dot(p, vec3<f32>(1.0)) * 40.0, seed, 0.0))); }
  if (kind > 2.5 && kind < 3.5) { alb = alb * (0.8 + 0.3 * noise3(lp * 0.4)); spec = i.look.x; }
  let l = normalize(u.light.xyz);
  let v = -rd;
  let hv = normalize(l + v);
  let key = max(dot(n, l), 0.0);
  let fill = 0.16 + 0.12 * n.z;
  let gl = pow(max(dot(n, hv), 0.0), i.mat.w) * spec * 2.2;
  let sheen = pow(max(dot(n, hv), 0.0), i.mat.w * 0.15) * spec * 0.12;
  let fres = pow(1.0 - max(dot(n, v), 0.0), 4.0) * spec * 0.35;
  let lamp = vec3<f32>(1.0, 0.9, 0.76);
  let lit = pool(p);
  let col = (alb * (key * 1.2 * lamp + fill * vec3<f32>(0.55, 0.62, 0.8)) + (gl + sheen) * lamp + fres * vec3<f32>(0.6, 0.66, 0.8)) * lit;
  var o: FO;
  o.color = vec4<f32>(col, 1.0);
  o.depth = clamp(hn.x / 600.0, 0.0, 1.0);
  return o;
}

@fragment fn fs_shadow(i: PO) -> @location(0) vec4<f32> {
  let ro = ray_o(i.pos.xy);
  let hb = hit_branch(ro);
  if (hb.w < 0.5) { discard; }
  let p = vec3<f32>(ro.x, hb.y, hb.z);
  let zc = branch_zc(ro.x);
  let n = normalize(vec3<f32>(0.0, p.y, p.z - zc));
  let l = normalize(u.light.xyz);
  if (dot(n, l) <= 0.0) { discard; }
  let s = hit(i, p + n * 0.02, l);
  if (s.x < 0.0) { discard; }
  // the lamps are big: the shadow is softer the farther the piece above the bark
  let a = 0.62 * clamp(1.15 - s.x * 0.06, 0.25, 1.0);
  return vec4<f32>(0.0, 0.0, 0.0, a);
}
