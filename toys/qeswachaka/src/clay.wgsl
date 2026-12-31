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

// A piece the animator handled since the last exposure is never put back quite as it was: it sits a few
// millimetres of the model off, a little fatter or thinner where it was pressed (the boil). Taken from a
// smooth field of the place and the drawing, so the two ends of joined pieces (a cable's links) move together.
fn boil(p: vec3<f32>, r: f32) -> vec4<f32> {
  let d = u.size.z;
  let k = vec3<f32>(d * 1.37, d * 2.11, d * 0.73);
  let q = p * 1.7 + k;
  let j = vec3<f32>(noise3(q), noise3(q + 17.0), noise3(q + 31.0)) - 0.5;
  let grow = 1.0 + 0.16 * (noise3(q + 47.0) - 0.5);
  return vec4<f32>(p + j * min(r * 0.4, 0.045), r * grow);
}

@vertex fn vs_main(@builtin(vertex_index) vi: u32, i: BI) -> VO {
  var o: VO;
  var a = i.a;
  var b = i.b;
  if (i.e.y > 0.5) {
    a = boil(i.a.xyz, i.a.w);
    b = boil(i.b.xyz, i.b.w);
  }
  let va = view(a.xyz);
  let vb = view(b.xyz);
  o.c = i.c; o.e = i.e;
  o.len = length(b.xyz - a.xyz);
  // a piece behind the lens isn't drawn
  if (va.z < 0.3 || vb.z < 0.3) {
    o.pos = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    return o;
  }
  let pa = screen(va);
  let pb = screen(vb);
  let ra = a.w / va.z * u.eye.w;
  let rb = b.w / vb.z * u.eye.w;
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
  let seed = i.e.x;
  // the drawing, for a piece handled since the last exposure (0 for the set, which isn't touched)
  let fresh = select(0.0, u.size.z + 1.0, i.e.y > 0.5);
  var reach = rr;
  if (mat > 2.5 && mat < 3.5) {
    reach = rr * (0.62 + 0.6 * noise3(vec3<f32>(px / max(u.size.w, 1.0) * vec2<f32>(0.5, 0.2), i.e.x + fresh * 0.21)));
  }
  let ang = atan2(off.y, off.x);
  if (mat < 0.5) {
    // modelled by hand, a lump is never quite round: its outline wanders, and a handled piece's wanders
    // partly anew each time it is touched
    let here = vec3<f32>(cos(ang) * 1.6, sin(ang) * 1.6, t * i.len * 2.5 + fract(seed * 0.013) * 40.0);
    let lump = mix(noise3(here), noise3(here + vec3<f32>(0.0, 0.0, fresh * 3.7)), select(0.0, 0.55, fresh > 0.0));
    reach = rr * (0.9 + 0.2 * lump);
  }
  if (mat > 1.5 && mat < 2.5) {
    // a stone's outline is broken: straight runs between chipped corners
    let sides = 7.0;
    let f = (ang / 6.2832 + 0.5) * sides + t * i.len * 1.3;
    let c0 = hash3(vec3<f32>(floor(f), seed, 1.0));
    let c1 = hash3(vec3<f32>(floor(f) + 1.0, seed, 1.0));
    reach = rr * (0.84 + 0.16 * mix(c0, c1, fract(f)));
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
  let q = vec3<f32>(t * i.len * 6.0, around * 2.0, h) * vec3<f32>(1.0, max(rr / u.eye.w * zc, 0.02) * 6.0, 1.0);
  let mk = marks(q, mat, fract(seed * 0.013) * 100.0 + fresh * 0.37 * step(mat, 0.5), ring);
  n = normalize(n + vec3<f32>(mk.x, mk.y, 0.0) * 0.35);
  var rgb = i.c.rgb;
  if (mat < 0.5) {
    // thumbprints a couple of centimetres across on the model: a sixth of a metre of the world on the big
    // lumps, smaller on a puppet's limbs, as a modeller works them with a fingertip; pressed, so the lamp
    // lights their far wall and leaves the near one dark, and the print's skin shows in them up close
    let rw = max(rr / u.eye.w * zc, 0.02);
    let scale = clamp(2.2 / rw, 6.0, 26.0);
    let wq = vec2<f32>(t * i.len, around * 3.14159 * rw) * scale;
    let px_w = scale * zc / u.eye.w;
    let th = thumbs(wq, fract(seed * 0.013) * 100.0, fresh, px_w);
    n = normalize(n + vec3<f32>(th.x, -th.y, 0.0) * 0.3 + vec3<f32>(th.w * 0.12, 0.0, 0.0));
    rgb = rgb * (1.0 - 0.05 * th.z);
  }
  let vz = zc - hw;
  let w = world_at(px, vz);
  o.color = vec4<f32>(shade(n, rgb, mat, q, h, ring, w), 1.0);
  o.info = info_of(o.depth, i.e.y);
  return o;
}
