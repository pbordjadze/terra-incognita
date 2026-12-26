// The set, built once and lit by the stage lamps: a length of oak branch weeping sap, an oak twig, and a
// painted backdrop of the wood at dusk behind, out of focus as a flat far behind the action is. Colours are
// as they were on the set; the film's emulsion (projector.wgsl) sees them its own way.

// The painted flat: the wood at dusk, soft.
fn backdrop(px: vec2<f32>) -> vec3<f32> {
  let uv = px / u.size.xy;
  let asp = u.size.x / u.size.y;
  // the evening sky through the trees: cool overhead, a warm last light low behind the trunks
  var col = mix(vec3<f32>(0.42, 0.5, 0.66), vec3<f32>(0.92, 0.8, 0.6), smoothstep(0.05, 0.62, uv.y));
  col = mix(col, vec3<f32>(0.45, 0.46, 0.44), smoothstep(0.62, 1.0, uv.y));
  let q = vec2<f32>(uv.x * asp, uv.y);
  // trunks of the far oaks, two rows, the farther paler in the haze
  for (var row = 0; row < 2; row = row + 1) {
    let far = f32(row);
    let k = 4.0 + 3.0 * far;
    let cell = floor(q.x * k);
    let fx = fract(q.x * k);
    let at = 0.25 + 0.5 * hash2(vec2<f32>(cell, far * 7.0));
    let wide = (0.08 + 0.1 * hash2(vec2<f32>(cell, 3.0 + far))) * (1.0 + 0.2 * (1.0 - uv.y));
    let wob = (noise2(vec2<f32>(cell * 3.1, uv.y * 3.0 + far * 5.0)) - 0.5) * 0.18;
    let d = abs(fx - at - wob) - wide;
    let trunk = 1.0 - smoothstep(-0.04, 0.05, d);
    let tone = mix(vec3<f32>(0.1, 0.11, 0.09), vec3<f32>(0.4, 0.42, 0.42), far * 0.6 + 0.15);
    col = mix(col, tone, trunk * select(0.0, 1.0, hash2(vec2<f32>(cell, 11.0 + far)) > 0.25));
  }
  // the canopy over all, holes of sky through it; the undergrowth below
  let leaves = fbm2(q * vec2<f32>(9.0, 9.0) + vec2<f32>(3.0, 1.0)) + 0.35 * noise2(q * 30.0);
  let canopy = smoothstep(0.5, 0.66, leaves + 0.62 - uv.y * 1.9);
  col = mix(col, vec3<f32>(0.08, 0.11, 0.06), canopy * 0.92);
  let under = fbm2(q * vec2<f32>(7.0, 4.0) + vec2<f32>(9.0, 2.0));
  let floor_ = smoothstep(0.45, 0.6, under * 0.5 + uv.y * 0.9 - 0.25);
  col = mix(col, vec3<f32>(0.14, 0.18, 0.1), floor_ * 0.85);
  // the flat's own paint: the brush's grain on canvas
  col = col * (0.94 + 0.12 * noise2(px / u.size.w * 0.45));
  return col * 0.85;
}

// The bark's relief: an oak's long ridges running along the branch, split by deep furrows, broken into
// plates by cracks across them now and then.
fn bark_h(x: f32, arc: f32) -> f32 {
  // the furrows wander a little across the branch as they run along it
  let a = arc * 2.4 + 0.5 * (noise2(vec2<f32>(x * 0.18, arc * 0.6)) - 0.5);
  let ridge = smoothstep(0.08, 0.6, 1.0 - abs(noise2(vec2<f32>(x * 0.07, a)) * 2.0 - 1.0));
  let fine = 1.0 - abs(noise2(vec2<f32>(x * 0.35, arc * 9.0) + vec2<f32>(3.0, 7.0)) * 2.0 - 1.0);
  let c = noise2(vec2<f32>(x * 0.9, a * 1.3) + vec2<f32>(11.0, 2.0));
  // (a crack only here and there along a ridge, never a net of them)
  let here = smoothstep(0.55, 0.7, noise2(vec2<f32>(x * 0.4, a * 0.7) + vec2<f32>(5.0, 1.0)));
  let crack = (1.0 - smoothstep(0.0, 0.02, abs(c - 0.5))) * here;
  return clamp(0.8 * ridge + 0.2 * fine - 0.3 * crack * ridge, 0.0, 1.0);
}

// The sap: a wound near the top on the near side weeping a wet run down the face, frothing at the wound.
// Returns (wet 0..1, froth 0..1, the wound's dark).
fn sap(x: f32, th: f32) -> vec3<f32> {
  let th0 = 0.3;
  let v = th - th0;
  let drift = 0.2 * sin(v * 4.0 + 1.0) + 0.08 * sin(v * 9.0);
  let w = select(0.0, 0.3 - 0.12 * v + 0.05 * sin(v * 7.0), v > -0.06);
  let dx = abs(x - u.look.z - drift * v);
  let run = (1.0 - smoothstep(w - 0.12, w + 0.04, dx)) * (1.0 - smoothstep(0.75, 1.0, v));
  let wound = (1.0 - smoothstep(0.2, 0.35, length(vec2<f32>((x - u.look.z) * 0.9, v * 3.0))));
  let bubbles = smoothstep(0.5, 0.75, noise2(vec2<f32>(x * 14.0, th * 45.0)));
  let froth = (1.0 - smoothstep(0.25, 0.5, length(vec2<f32>((x - u.look.z) * 0.8, (v + 0.04) * 2.6)))) * bubbles;
  return vec3<f32>(run, froth, wound);
}

fn bark(ro: vec3<f32>, hb: vec4<f32>) -> vec3<f32> {
  let x = ro.x;
  let zc = branch_zc(x);
  let r = branch_r(x);
  let p = vec3<f32>(x, hb.y, hb.z);
  let n0 = vec3<f32>(0.0, p.y, p.z - zc) / r;
  let th = atan2(-p.y, p.z - zc);
  let arc = th * r;
  let h = bark_h(x, arc);
  let e = 0.04;
  let hx = (bark_h(x + e, arc) - h) / e;
  let ha = (bark_h(x, arc + e) - h) / e;
  let ta = vec3<f32>(0.0, -cos(th), -sin(th));
  let s = sap(x, th);
  let relief = 0.55 * (1.0 - 0.8 * s.x);
  let n = normalize(n0 - relief * (hx * vec3<f32>(1.0, 0.0, 0.0) + ha * ta) * 0.35);
  // grey-brown plates, darker in the furrows; pale lichen on the plates, moss in the furrows on top
  var alb = vec3<f32>(0.25, 0.21, 0.17) * (0.25 + 0.9 * h);
  let lichen = smoothstep(0.6, 0.72, fbm2(vec2<f32>(x * 0.5, arc * 0.7) + vec2<f32>(4.0, 9.0))) * h;
  alb = mix(alb, vec3<f32>(0.5, 0.54, 0.44), lichen * 0.8);
  let moss = smoothstep(0.55, 0.7, fbm2(vec2<f32>(x * 0.8, arc * 1.1))) * (1.0 - h) * smoothstep(0.2, 0.9, n0.z);
  alb = mix(alb, vec3<f32>(0.08, 0.15, 0.04), moss);
  // wet sap over it: dark and glossy; froth pale at the wound
  alb = mix(alb, vec3<f32>(0.11, 0.055, 0.02), s.x);
  alb = mix(alb, vec3<f32>(0.03, 0.015, 0.01), s.z);
  alb = mix(alb, vec3<f32>(0.5, 0.45, 0.36), s.y * 0.35);
  let l = normalize(u.light.xyz);
  let v = -view_dir();
  let key = max(dot(n, l), 0.0) * mix(0.45, 1.0, h);
  let fill = 0.2 + 0.12 * n.z;
  let hv = normalize(l + v);
  let gloss = mix(0.03 * pow(max(dot(n, hv), 0.0), 12.0), 0.25 * pow(max(dot(n, hv), 0.0), 60.0), s.x);
  let lamp = vec3<f32>(1.0, 0.9, 0.76);
  var col = alb * (key * 1.25 * lamp + fill * vec3<f32>(0.55, 0.62, 0.8)) + gloss * lamp;
  return col * pool(p);
}

// An oak twig rising from the far side of the branch, with its lobed leaves, a little behind the action.
fn leaf(q: vec2<f32>, c: vec2<f32>, ang: f32, len: f32) -> f32 {
  let d = q - c;
  let cs = cos(ang); let sn = sin(ang);
  let l = vec2<f32>(cs * d.x + sn * d.y, -sn * d.x + cs * d.y) / len;
  // a stalk-to-tip length of 1: widest past the middle, the wavy lobes of an oak
  let u2 = clamp(l.x, 0.0, 1.0);
  let lobes = 0.85 + 0.2 * sin(u2 * 28.0);
  let half = 0.36 * sin(3.14159 * pow(u2, 0.8)) * lobes;
  let inside = select(0.0, 1.0, l.x > 0.0 && l.x < 1.0 && abs(l.y) < half);
  return inside;
}

// An oak twig from `a` to `b` (x, z) in the plane `y` behind the branch, its leaves spread `spread` from it.
fn twig(ro: vec3<f32>, a: vec2<f32>, b: vec2<f32>, y: f32, spread: f32) -> vec4<f32> {
  let q = vec2<f32>(ro.x, ro.z + (ro.y - y) * u.cam.w / u.cam.z);
  let qx = q.x; let qz = q.y;
  let ab = b - a;
  let h = clamp(dot(vec2<f32>(qx, qz) - a, ab) / dot(ab, ab), 0.0, 1.0);
  let stem = length(vec2<f32>(qx, qz) - a - ab * h) - (0.2 - 0.12 * h);
  var cover = 0.0;
  var shade = 0.0;
  if (stem < 0.0) { cover = 1.0; shade = 0.35; }
  for (var k = 0; k < 6; k = k + 1) {
    let fk = f32(k);
    let at = a + ab * (0.35 + 0.13 * fk);
    let side = select(-1.0, 1.0, k % 2 == 0);
    let ang = spread + side * 0.9 + 0.2 * sin(fk * 2.3);
    let lf = leaf(vec2<f32>(qx, qz), at, ang, 3.0 + 0.6 * sin(fk * 1.7));
    if (lf > 0.5 && cover < 0.5) { cover = 1.0; shade = 0.55 + 0.35 * hash2(vec2<f32>(fk, 2.0)); }
  }
  return vec4<f32>(vec3<f32>(0.1, 0.17, 0.05) * shade * pool(vec3<f32>(qx, y, qz)) * 1.6, cover);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.pos.xy;
  let ro = ray_o(px);
  var col = backdrop(px);
  // a twig of the oak reaching in from the left, another hanging from above on the right
  let tw = twig(ro, vec2<f32>(-4.0, 3.0), vec2<f32>(-9.0, 12.5), 3.0, 1.9);
  col = mix(col, tw.rgb, tw.a);
  let hang = twig(ro, vec2<f32>(9.5, 26.0), vec2<f32>(3.5, 13.0), 5.0, -1.3);
  col = mix(col, hang.rgb * 0.8, hang.a);
  let hb = hit_branch(ro);
  if (hb.w > 0.5) { col = bark(ro, hb); }
  return vec4<f32>(col, 1.0);
}
