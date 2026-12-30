// The puppets, part by part, lit by the studio's lamps: each part a quad the vertex stage spreads over its
// ellipse or rod, and the fragment shades it as the round form it was modelled as: fur (long hair hanging
// down, its ragged lower edge), smooth (horn, muzzle), a soft shadow on the snow, a turned rod (horn's sweep,
// leg, tail), a thread, knitted wool (a player's collar) and cotton wool (breath, kicked snow).
struct U { size: vec2<f32>, ppp: f32, time: f32, light: vec4<f32>, key: vec4<f32>, fill: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct P { @location(0) a: vec2<f32>, @location(1) b: vec2<f32>, @location(2) r: vec2<f32>, @location(3) rk: vec2<f32>,
  @location(4) col: vec4<f32>, @location(5) p: vec4<f32> };
struct O { @builtin(position) pos: vec4<f32>, @location(0) px: vec2<f32>, @location(1) a: vec2<f32>, @location(2) b: vec2<f32>,
  @location(3) r: vec2<f32>, @location(4) rk: vec2<f32>, @location(5) col: vec4<f32>, @location(6) p: vec4<f32> };

fn rot2(v: vec2<f32>, a: f32) -> vec2<f32> {
  let c = cos(a); let s = sin(a);
  return vec2<f32>(c * v.x - s * v.y, s * v.x + c * v.y);
}
fn h1(x: f32) -> f32 { return fract(sin(x * 127.1) * 43758.5453); }
fn h2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn n1(x: f32) -> f32 { let i = floor(x); let f = fract(x); let w = f * f * (3.0 - 2.0 * f); return mix(h1(i), h1(i + 1.0), w); }
fn n2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(h2(i), h2(i + vec2(1.0, 0.0)), w.x), mix(h2(i + vec2(0.0, 1.0)), h2(i + vec2(1.0, 1.0)), w.x), w.y);
}

@vertex fn vs_main(@builtin(vertex_index) vi: u32, s: P) -> O {
  let corner = array<vec2<f32>, 6>(vec2(-1.0,-1.0), vec2(1.0,-1.0), vec2(1.0,1.0), vec2(-1.0,-1.0), vec2(1.0,1.0), vec2(-1.0,1.0))[vi];
  let kind = i32(s.rk.y + 0.5);
  var p: vec2<f32>;
  if (kind == 3 || kind == 4) {
    let reach = max(s.r.x, s.r.y) + 2.0 * u.ppp;
    var d = s.b - s.a;
    let len = length(d);
    var dir = vec2<f32>(1.0, 0.0);
    if (len > 1e-4) { dir = d / len; }
    let nrm = vec2<f32>(-dir.y, dir.x);
    let along = select(s.a - dir * reach, s.b + dir * reach, corner.x > 0.0);
    p = along + nrm * reach * corner.y;
  } else {
    // room for the fringe of hair below and the shadow's softness
    let grow = 1.0 + s.p.x * 0.75 + select(0.0, 0.6, kind == 2) + select(0.0, 0.35, kind == 6);
    p = s.a + rot2(corner * (s.r * grow + vec2<f32>(2.0 * u.ppp)), s.rk.x);
  }
  var o: O;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.px = p; o.a = s.a; o.b = s.b; o.r = s.r; o.rk = s.rk; o.col = s.col; o.p = s.p;
  return o;
}

// lamp and fill on a surface whose normal is `n` (screen frame: x right, y down, z to the reader)
fn lit(n: vec3<f32>, albedo: vec3<f32>, occl: f32) -> vec3<f32> {
  let l = normalize(u.light.xyz);
  let d = max(dot(n, l), 0.0);
  let wrap = clamp((dot(n, l) + 0.35) / 1.35, 0.0, 1.0);
  // the fill from the camera's side, cool, and the snow's light from below
  let f = 0.32 + 0.3 * max(n.z, 0.0) + 0.18 * max(n.y, 0.0);
  let rim = pow(1.0 - max(n.z, 0.0), 3.0) * max(-n.y * 0.5 + 0.5, 0.0) * 0.5;
  return albedo * (u.key.rgb * (0.82 * d + 0.18 * wrap) * occl + u.fill.rgb * f) + u.key.rgb * rim * 0.35 * occl;
}

fn ellipse_part(i: O, kind: i32) -> vec4<f32> {
  let local = rot2(i.px - i.a, -i.rk.x);
  let q = local / max(i.r, vec2<f32>(0.5));
  let d = length(q);
  let sd = rot2(q, i.rk.x);          // the same point in the screen's frame
  let minr = max(min(i.r.x, i.r.y), 0.5);
  let seed = i.p.y;
  if (kind == 2) {
    // a shadow on the snow: soft-edged, darker toward its middle
    let a = i.col.a * (1.0 - smoothstep(0.35, 1.25, d));
    return vec4<f32>(i.col.rgb * a, a);
  }
  var edge = 1.0;
  if (kind == 0) {
    // long guard hair: the edge ragged in strands a few pixels wide, longest where it hangs, below
    let down = max(sd.y / max(d, 1e-3), 0.0);
    let ang = atan2(q.y, q.x);
    let per = (i.r.x + i.r.y) * 0.5 / (2.2 * u.ppp);
    let strand = n1(ang * per + seed * 17.0) - 0.5;
    let fine = n1(ang * per * 2.7 + seed * 5.0) - 0.5;
    edge = 1.0 + i.p.x * (0.25 + 0.9 * down * down) * (strand + 0.55 * fine + 0.35 * down);
  } else if (kind == 6) {
    let ang = atan2(q.y, q.x);
    edge = 1.0 + 0.22 * (n1(ang * 3.0 + seed * 9.0) - 0.5) + 0.12 * (n1(ang * 7.0 + seed * 3.0) - 0.5);
  } else if (kind == 5) {
    edge = 1.0 + 0.04 * (n1(atan2(q.y, q.x) * 18.0) - 0.5);
  }
  let soft = select(1.0, 6.0, kind == 6);
  let cover = clamp((edge - d) * minr / (soft * u.ppp) + 0.5, 0.0, 1.0);
  if (cover <= 0.0) { discard; }
  let dd = min(d / max(edge, 0.2), 0.999);
  let nz = sqrt(1.0 - dd * dd);
  var n = normalize(vec3<f32>(sd / max(edge, 0.2), nz));
  var albedo = i.col.rgb;
  var occl = 1.0;
  if (kind == 0) {
    // streaks of hair, combed down the screen, and the tips darker
    let st = n2(vec2<f32>(i.px.x / (1.6 * u.ppp), i.px.y / (12.0 * u.ppp)) + vec2<f32>(seed * 31.0, 0.0));
    let st2 = n2(vec2<f32>(i.px.x / (0.9 * u.ppp), i.px.y / (5.0 * u.ppp)) + vec2<f32>(seed * 7.0, 3.0));
    let k = clamp(i.p.x * 2.6, 0.25, 1.0);
    albedo = albedo * (1.0 - 0.5 * k + k * (0.75 * st + 0.3 * st2));
    n = normalize(n + vec3<f32>((st - 0.5) * 0.5, 0.0, 0.0));
    occl = 0.75 + 0.25 * st;
  } else if (kind == 5) {
    // knitted wool: rows of stitches, and the eight-petalled rose in white every few stitches
    let g = local / (1.6 * u.ppp);
    let row = floor(g.y);
    let stitch = abs(fract(g.x + 0.5 * (row % 2.0)) - 0.5);
    let cell = (local + vec2<f32>(seed * 50.0, 0.0)) / (9.0 * u.ppp);
    let c = fract(cell) - 0.5;
    let ac = abs(c);
    let rose = max(1.0 - step(0.08, min(ac.x, ac.y)), 1.0 - step(0.09, abs(ac.x - ac.y))) * step(length(c), 0.42);
    albedo = mix(albedo, vec3<f32>(0.93, 0.9, 0.84), rose * 0.9) * (0.85 + 0.3 * stitch);
  } else if (kind == 6) {
    let fluff = n2(i.px / (3.0 * u.ppp) + vec2<f32>(seed * 13.0, 0.0));
    albedo = albedo * (0.85 + 0.2 * fluff);
  }
  var rgb = lit(n, albedo, occl);
  var a = cover * i.col.a;
  if (kind == 6) { a = a * smoothstep(1.15, 0.2, d); }
  return vec4<f32>(rgb * a, a);
}

fn rod_part(i: O, kind: i32) -> vec4<f32> {
  let ab = i.b - i.a;
  let h = clamp(dot(i.px - i.a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
  let off = i.px - i.a - ab * h;
  let dist = length(off);
  let rad = mix(i.r.x, i.r.y, h);
  if (kind == 4) {
    // a puppet's thread catching the lamp
    let w = max(rad, 0.35 * u.ppp);
    // it rises out of the lamp's light into the studio's dark above
    let a = i.col.a * clamp(1.0 - dist / w, 0.0, 1.0) * (0.6 + 0.4 * n1(i.px.y / (20.0 * u.ppp) + u.time * 0.5)) * (1.0 - smoothstep(0.0, 0.3, h));
    return vec4<f32>(i.col.rgb * a, a);
  }
  let cover = clamp(rad - dist + 0.5, 0.0, 1.0);
  if (cover <= 0.0) { discard; }
  var side = vec2<f32>(-ab.y, ab.x);
  side = side / max(length(side), 1e-4);
  let x = clamp(dot(off, side) / max(rad, 0.5), -0.999, 0.999);
  let n = normalize(vec3<f32>(side * x, sqrt(1.0 - x * x)));
  var albedo = i.col.rgb;
  if (i.p.z > 0.5) {
    // a horn: pale at its base, dark toward the tip, ridged across
    albedo = mix(albedo, vec3<f32>(0.08, 0.07, 0.06), smoothstep(0.45, 1.0, h + i.p.w));
    albedo = albedo * (0.9 + 0.12 * sin(h * 40.0));
  }
  if (i.p.x > 0.0) {
    // fur on a rod (a tail, a leg's hair)
    albedo = albedo * (0.7 + 0.5 * n2(vec2<f32>(i.px.x / (1.5 * u.ppp), i.px.y / (6.0 * u.ppp)) + vec2<f32>(i.p.y * 9.0)));
  }
  let rgb = lit(n, albedo, 1.0);
  let a = cover * i.col.a;
  return vec4<f32>(rgb * a, a);
}

@fragment fn fs_main(i: O) -> @location(0) vec4<f32> {
  let kind = i32(i.rk.y + 0.5);
  if (kind == 3 || kind == 4) { return rod_part(i, kind); }
  return ellipse_part(i, kind);
}
