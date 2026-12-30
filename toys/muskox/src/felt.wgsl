// The puppets, part by part, under the studio's lamps: each part a quad the vertex stage spreads over its
// ellipse or rod, and the fragment shades it as what the part was made of. Fur fabric glued over a modelled
// form (kind 0: the pile in clumps that move with the part, a ragged hanging edge of tufts, the glued seam
// at its rim), horn and muzzle (1), a soft shadow on the snow (2), a turned rod (3: horn, leg, tail), a
// thread or a wool string to the keyboard above (4), knitted wool (5: a player's collar), cotton wool (6:
// breath, kicked snow), felt (7: matte, its fibres, a blanket-stitched seam), and a glass bead (8: an eye).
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

// clumps of pile: the nearest clump's centre distance, the next's, and the clump's own number
fn clumps(p: vec2<f32>) -> vec3<f32> {
  let i = floor(p);
  var d1 = 9.0; var d2 = 9.0; var id = 0.0;
  for (var y = -1; y <= 1; y = y + 1) {
    for (var x = -1; x <= 1; x = x + 1) {
      let c = i + vec2<f32>(f32(x), f32(y));
      let o = vec2<f32>(h2(c), h2(c + vec2<f32>(5.3, 1.7)));
      let d = length(p - c - o);
      if (d < d1) { d2 = d1; d1 = d; id = h2(c + vec2<f32>(2.1, 8.4)); } else if (d < d2) { d2 = d; }
    }
  }
  return vec3<f32>(d1, d2, id);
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
    // room for the tufts below, the felt's fuzz and the shadow's softness
    let grow = 1.0 + s.p.x * 0.6 + select(0.0, 0.6, kind == 2) + select(0.0, 0.35, kind == 6) + select(0.0, 0.08, kind == 7);
    p = s.a + rot2(corner * (s.r * grow + vec2<f32>(2.0 * u.ppp)), s.rk.x);
  }
  var o: O;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.px = p; o.a = s.a; o.b = s.b; o.r = s.r; o.rk = s.rk; o.col = s.col; o.p = s.p;
  return o;
}

// lamp and fill on a surface whose normal is `n` (screen frame: x right, y down, z to the reader); `soft`
// wraps the light round, as felt and pile take it
fn lit(n: vec3<f32>, albedo: vec3<f32>, occl: f32, soft: f32) -> vec3<f32> {
  let l = normalize(u.light.xyz);
  let d = max(dot(n, l), 0.0);
  let wrap = clamp((dot(n, l) + 0.5) / 1.5, 0.0, 1.0);
  let f = 0.32 + 0.3 * max(n.z, 0.0) + 0.18 * max(n.y, 0.0);
  let rim = pow(1.0 - max(n.z, 0.0), 3.0) * max(-n.y * 0.5 + 0.5, 0.0) * 0.5;
  let key = mix(d, wrap, soft);
  return albedo * (u.key.rgb * key * occl + u.fill.rgb * f) + u.key.rgb * rim * 0.25 * occl;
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
  // the pile's clumps, laid on the part so they move with it: about seven across, hanging longer than wide
  let across = 6.0 + 2.0 * h1(seed * 3.1);
  let cq = vec2<f32>(q.x * across, q.y * across * 0.6) + vec2<f32>(seed * 7.3, seed * 2.9);
  var edge = 1.0;
  let ang = atan2(q.y, q.x);
  let down = max(sd.y / max(d, 1e-3), 0.0);
  if (kind == 0) {
    // the hem: the pile's tufts hang over the form's edge, longest underneath
    let lobe = n1(ang * across * 1.1 + seed * 17.0) - 0.5;
    let fine = n1(ang * across * 3.3 + seed * 5.0) - 0.5;
    edge = 1.0 + i.p.x * (0.18 + 0.7 * down * down) * (0.9 * lobe + 0.35 * fine + 0.45 * down);
  } else if (kind == 6) {
    edge = 1.0 + 0.22 * (n1(ang * 3.0 + seed * 9.0) - 0.5) + 0.12 * (n1(ang * 7.0 + seed * 3.0) - 0.5);
  } else if (kind == 5) {
    edge = 1.0 + 0.04 * (n1(ang * 18.0) - 0.5);
  } else if (kind == 7) {
    // felt's fuzz: fibres standing off the edge, a pixel or two
    edge = 1.0 + (1.2 * u.ppp / minr) * (n1(ang * minr / (1.5 * u.ppp) + seed) - 0.3);
  }
  let soft = select(1.0, 6.0, kind == 6);
  let cover = clamp((edge - d) * minr / (soft * u.ppp) + 0.5, 0.0, 1.0);
  if (cover <= 0.0) { discard; }
  let dd = min(d / max(edge, 0.2), 0.999);
  let nz = sqrt(1.0 - dd * dd);
  var n = normalize(vec3<f32>(sd / max(edge, 0.2), nz));
  var albedo = i.col.rgb;
  var occl = 1.0;
  var wrap = 0.2;
  var a = cover * i.col.a;
  if (kind == 0) {
    // fur fabric: each clump of pile a little dome, its own shade, dark in the parting between clumps
    // the clumps never in rows: the pile pushed about as it was glued
    let warp = vec2<f32>(n2(cq * 0.7 + vec2<f32>(3.0, 1.0)), n2(cq * 0.7 + vec2<f32>(8.0, 5.0))) - 0.5;
    let c = clumps(cq + warp * 1.1);
    // fabric, not hair: the clumps only a soft unevenness in the pile, which drinks the lamp's light
    let dome = 1.0 - smoothstep(0.0, 0.85, c.x);
    let parting = 0.35 + 0.65 * smoothstep(0.0, 0.3, c.y - c.x);
    let k = clamp(i.p.x * 2.6, 0.3, 1.0);
    albedo = albedo * mix(1.0, (0.86 + 0.2 * c.z) * (0.86 + 0.18 * dome) * (0.8 + 0.2 * parting), k);
    // the pile's own fibres, combed down each clump, and the backing's weave a fibre or two across,
    // fixed to the part
    let fib = n2(vec2<f32>(cq.x * 9.0, cq.y * 2.0));
    let weave = h2(floor(local / (0.9 * u.ppp)) + vec2<f32>(seed * 5.0, 1.0));
    albedo = albedo * (0.9 + 0.16 * fib + 0.14 * (weave - 0.5));
    let tilt = vec2<f32>(c.z - 0.5, -0.4) * 0.3 * dome;
    // the pile scatters the light, so the form shades flat and soft: the normal half turned to the lens
    n = normalize(mix(n, vec3<f32>(0.0, 0.0, 1.0), 0.4) + vec3<f32>(rot2(tilt, i.rk.x), 0.0));
    occl = 0.85 + 0.15 * parting;
    wrap = 0.8;
    // under the film's lamp, the fibres standing off the edge catch it: a pale fuzz on the lit rim
    let ld = normalize(u.light.xy + vec2<f32>(1e-4));
    let fuzz = smoothstep(0.72, 1.0, d) * max(dot(sd / max(d, 1e-3), ld), 0.0);
    albedo = albedo + vec3<f32>(0.2, 0.17, 0.13) * fuzz * (0.6 + 0.8 * fib);
    // where the fabric is glued round the form: a darker turned edge a little inside the rim
    let glue = smoothstep(0.78, 0.86, d) * (1.0 - smoothstep(0.86, 0.95, d));
    albedo = albedo * (1.0 - 0.25 * glue * (1.0 - down));
  } else if (kind == 7) {
    // felt: matte, mottled where the wool was pressed thicker, its fibres crossing
    let mott = n2(q * 3.0 + vec2<f32>(seed * 11.0));
    let fibre = h2(floor(local / (0.8 * u.ppp)) + vec2<f32>(seed * 3.0));
    albedo = albedo * (0.9 + 0.14 * mott + 0.12 * (fibre - 0.5));
    n = normalize(mix(n, vec3<f32>(0.0, 0.0, 1.0), 0.3));
    wrap = 0.75;
    if (i.p.z > 0.5) {
      // a blanket-stitched seam along the middle, the thread pale over the felt
      let along = q.x * minr / (3.0 * u.ppp);
      let st = step(0.55, fract(along)) * (1.0 - smoothstep(0.035, 0.07, abs(q.y)));
      let tick = step(0.85, fract(along)) * (1.0 - smoothstep(0.0, 0.16, abs(q.y)));
      albedo = mix(albedo, vec3<f32>(0.86, 0.82, 0.72), max(st, tick) * 0.7 * step(d, 0.9));
    }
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
    wrap = 0.5;
  } else if (kind == 6) {
    let fluff = n2(i.px / (3.0 * u.ppp) + vec2<f32>(seed * 13.0, 0.0));
    albedo = albedo * (0.85 + 0.2 * fluff);
    a = a * smoothstep(1.15, 0.2, d);
  }
  var rgb = lit(n, albedo, occl, wrap);
  if (kind == 8) {
    // a glass bead: dark, with the lamp in it as a hard bright point
    let l = normalize(u.light.xyz);
    let hl = 1.0 - smoothstep(0.12, 0.3, length(sd - vec2<f32>(l.x, l.y) * 0.45));
    rgb = albedo * (0.35 + 0.4 * nz) + vec3<f32>(1.0, 0.97, 0.9) * hl;
  } else if (kind == 1) {
    // horn and muzzle: a soft sheen
    let l = normalize(u.light.xyz);
    let h = normalize(l + vec3<f32>(0.0, 0.0, 1.0));
    rgb = rgb + u.key.rgb * pow(max(dot(n, h), 0.0), 18.0) * 0.18;
  }
  return vec4<f32>(rgb * a, a);
}

fn rod_part(i: O, kind: i32) -> vec4<f32> {
  let ab = i.b - i.a;
  let h = clamp(dot(i.px - i.a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
  let off = i.px - i.a - ab * h;
  let dist = length(off);
  let rad = mix(i.r.x, i.r.y, h);
  if (kind == 4) {
    // a string up to the keyboard above, catching the lamp now and then along its length; a player's is
    // wool, its twist showing
    let w = max(rad, 0.4 * u.ppp);
    var core = clamp(1.0 - dist / w, 0.0, 1.0);
    let len = length(ab) / u.ppp;
    var shade = 0.75 + 0.35 * n1(h * len / 14.0 + u.time * 0.7 + i.p.y);
    if (i.p.x > 0.5) {
      core = clamp((w - dist) / max(0.8 * u.ppp, 1.0) + 0.5, 0.0, 1.0);
      let side = dot(off, vec2<f32>(-ab.y, ab.x)) / max(length(ab), 1e-4) / w;
      shade = 0.8 + 0.3 * sin(h * len / 2.2 * 6.283 + side * 2.5) + 0.15 * (1.0 - abs(side));
    }
    // it rises out of the lamp's light into the studio's dark above, never quite gone
    let rise = select(0.92 * smoothstep(0.04, 0.5, h), 0.4 * smoothstep(0.15, 1.0, h), i.p.x > 0.5);
    let a = i.col.a * core * (1.0 - rise);
    return vec4<f32>(i.col.rgb * shade * a, a);
  }
  let cover = clamp(rad - dist + 0.5, 0.0, 1.0);
  if (cover <= 0.0) { discard; }
  var side = vec2<f32>(-ab.y, ab.x);
  side = side / max(length(side), 1e-4);
  let x = clamp(dot(off, side) / max(rad, 0.5), -0.999, 0.999);
  let n = normalize(vec3<f32>(side * x, sqrt(1.0 - x * x)));
  var albedo = i.col.rgb;
  var wrap = 0.2;
  if (i.p.z > 0.5) {
    // a horn: pale at its base, dark toward the tip, ridged across
    albedo = mix(albedo, vec3<f32>(0.08, 0.07, 0.06), smoothstep(0.45, 1.0, h + i.p.w));
    albedo = albedo * (0.9 + 0.12 * sin(h * 40.0));
  }
  if (i.p.x > 0.0) {
    // felt or pile wrapped round a wire (a leg, a tail): its fibres, fixed to the rod
    let len = length(ab) / u.ppp;
    albedo = albedo * (0.8 + 0.3 * n2(vec2<f32>(x * 3.0, h * len / 3.0) + vec2<f32>(i.p.y * 9.0)));
    wrap = 0.55;
  }
  let rgb = lit(n, albedo, 1.0, wrap);
  let a = cover * i.col.a;
  return vec4<f32>(rgb * a, a);
}

@fragment fn fs_main(i: O) -> @location(0) vec4<f32> {
  let kind = i32(i.rk.y + 0.5);
  if (kind == 3 || kind == 4) { return rod_part(i, kind); }
  return ellipse_part(i, kind);
}
