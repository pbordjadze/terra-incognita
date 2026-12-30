// The set's ground: the gorge's walls and the hills above them, plasticine pressed over a frame and
// smoothed by hand, so it is one surface with the thumbs' dents in it rather than separate lumps. The same
// lamps as the pieces (common.wgsl); the dents are pressed in where the set is, so they stay put.

struct GI {
  @location(0) p: vec4<f32>,   // world xyz, material
  @location(1) n: vec4<f32>,   // world normal, seed
  @location(2) c: vec4<f32>,   // rgb, -
};

struct GO {
  @builtin(position) pos: vec4<f32>,
  @location(0) w: vec3<f32>,
  @location(1) n: vec3<f32>,
  @location(2) c: vec3<f32>,
  @location(3) m: vec2<f32>,
  @location(4) z: f32,
};

@vertex fn vs_ground(i: GI) -> GO {
  var o: GO;
  let v = view(i.p.xyz);
  let z = v.z;
  // clip coordinates linear in the camera's frame, so a triangle reaching behind the lens is cut at the
  // near plane rather than thrown across the picture (the depth written is the fragment's own)
  let cx = (u.right.w / u.size.x * 2.0 - 1.0) * z + v.x * u.eye.w * 2.0 / u.size.x;
  let cy = (1.0 - u.up.w / u.size.y * 2.0) * z + v.y * u.eye.w * 2.0 / u.size.y;
  o.pos = vec4<f32>(cx, cy, z - 0.1, z);
  o.w = i.p.xyz;
  o.n = i.n.xyz;
  o.c = i.c.rgb;
  o.m = vec2<f32>(i.p.w, i.n.w);
  o.z = z;
  return o;
}

@fragment fn fs_ground(i: GO) -> FO {
  var o: FO;
  o.depth = clamp(i.z / u.fwd.w, 0.0, 1.0);
  let wn = normalize(i.n);
  var n = normalize(vec3<f32>(dot(wn, u.right.xyz), dot(wn, u.up.xyz), -dot(wn, u.fwd.xyz)));
  let mat = i.m.x;
  let mk = marks(i.w * 0.8, mat, i.m.y, 0.0);
  n = normalize(n + vec3<f32>(mk.x, mk.y, 0.0) * 0.45);
  // the thumbs that smoothed the clay over the frame: their presses on the plane the surface mostly faces
  var pl = i.w.xz;
  if (abs(wn.x) > 0.6) { pl = i.w.zy; } else if (abs(wn.z) > 0.6) { pl = i.w.xy; }
  let near = clamp(1.0 - i.z / 45.0, 0.0, 1.0);
  let th = thumbs(pl * 1.4, i.m.y, 0.0, 1.4 * i.z / u.eye.w) * near;
  n = normalize(n + vec3<f32>(th.x, th.y, 0.0) * 0.5 + vec3<f32>(th.w * 0.1, 0.0, 0.0));
  // the clay's colours are mixed by hand and never quite even: streaks of the tones it was kneaded from
  let streak = noise3(i.w * vec3<f32>(0.25, 0.9, 0.25)) - 0.5;
  let c = i.c * (1.0 + 0.16 * streak) * (1.0 - 0.06 * th.z);
  o.color = vec4<f32>(shade(n, c, mat, i.w, 1.0, 0.0, i.w), 1.0);
  o.info = info_of(o.depth, 0.0);
  return o;
}
