// The orcas, drawn: each a figure drawn in pen and ink on paper and cut out, a new drawing every frame
// (the line wanders a little from one to the next), its black filled in the way its person's is (solid,
// cross-hatched, stippled, ruled on the slant; the pod's own ruled lengthwise), its white left as the
// paper. Only ink and paper: no grey but what lines make. The figure is
// carved as a solid so it turns truly round the ball, then drawn: its outline where the pen passes the
// edge, its patches' borders, a few strokes of hatching where it turns from the lamp, every stroke laid on
// its skin so it runs along the body and over its curve. A person's orca carries a clean saddle.

struct VI {
  @location(0) a0: vec4<f32>, // centre px, half size px, px a metre
  @location(1) a1: vec4<f32>, // centre in view, length
  @location(2) a2: vec4<f32>, // forward, fin kind
  @location(3) a3: vec4<f32>, // up, beat
  @location(4) a4: vec4<f32>, // right, phase
  @location(5) a5: vec4<f32>, // bend, fluke, flash, here
  @location(6) a6: vec4<f32>, // gel, gel amount
  @location(7) a7: vec4<f32>, // pod (1) or person (0), its fill, its slot, this phone's own (1)
};
struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) @interpolate(flat) a0: vec4<f32>,
  @location(1) @interpolate(flat) a1: vec4<f32>,
  @location(2) @interpolate(flat) a2: vec4<f32>,
  @location(3) @interpolate(flat) a3: vec4<f32>,
  @location(4) @interpolate(flat) a4: vec4<f32>,
  @location(5) @interpolate(flat) a5: vec4<f32>,
  @location(6) @interpolate(flat) a6: vec4<f32>,
  @location(7) @interpolate(flat) a7: vec4<f32>,
};

@vertex fn vs_main(@builtin(vertex_index) vi: u32, v: VI) -> VO {
  let c = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0))[vi];
  let px = v.a0.xy + c * v.a0.z;
  var o: VO;
  o.pos = vec4<f32>(px.x / u.size.x * 2.0 - 1.0, 1.0 - px.y / u.size.y * 2.0, 0.5, 1.0);
  o.a0 = v.a0; o.a1 = v.a1; o.a2 = v.a2; o.a3 = v.a3; o.a4 = v.a4; o.a5 = v.a5; o.a6 = v.a6; o.a7 = v.a7;
  return o;
}

struct Fig { len: f32, fin: f32, beat: f32, phase: f32, bend: f32, fluke: f32 };

fn prof(t: f32) -> f32 {
  let h = clamp(t / 0.3, 0.0, 1.0);
  let head = sqrt(h) * (0.62 + 0.38 * h);
  return head * mix(1.0, 0.1, smoothstep(0.34, 0.94, t));
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
  let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
  return mix(b, a, h) - k * h * (1.0 - h);
}

// the spine's offsets at t (0 nose .. 1 tail): the strings' beat up and down, the curve round the ring
fn spine(t: f32, f: Fig) -> vec2<f32> {
  let y = f.beat * f.len * sin(f.phase - 5.5 * t) * t * t;
  let z = f.bend * f.len * (t - 0.45) * (t - 0.45);
  return vec2<f32>(y, z);
}

fn radii(t: f32, f: Fig) -> vec2<f32> {
  let r = 0.1 * f.len * prof(t);
  let k = smoothstep(0.6, 0.93, t);
  return vec2<f32>(r * (1.0 + 0.55 * k), r * (1.0 - 0.5 * k));
}

fn body(q: vec3<f32>, f: Fig) -> f32 {
  let t = clamp(0.5 - q.x / f.len, 0.0, 1.0);
  let s = spine(t, f);
  let p = q - vec3<f32>(0.0, s.x, s.y);
  // never a zero radius: at the nose it would make the distance NaN, and a wall of the bounding cap
  var r = max(radii(t, f), vec2<f32>(0.004 * f.len));
  if (p.y < 0.0) { r.x *= 0.9; }
  let e = length(vec2<f32>(p.y / r.x, p.z / r.y));
  let d = (e - 1.0) * min(r.x, r.y);
  return max(d, abs(q.x) - 0.5 * f.len);
}

fn fin(q: vec3<f32>, f: Fig) -> f32 {
  let L = f.len;
  let tb = 0.45;
  let s = spine(tb, f);
  let r = radii(tb, f);
  let p = q - vec3<f32>(0.0, s.x + r.x * 0.8, s.y);
  var hf = 0.13 * L; var sweep = 0.09 * L; var chord = 0.17 * L;
  if (f.fin < 0.5) { hf = 0.24 * L; sweep = 0.015 * L; chord = 0.15 * L; }
  if (f.fin > 2.5) { hf = 0.085 * L; sweep = 0.05 * L; chord = 0.13 * L; }
  let fy = clamp(p.y / hf, 0.0, 1.0);
  let lead = 0.04 * L + chord * 0.5 - sweep * fy * fy * 1.6 - chord * 0.35 * fy;
  let c = mix(chord, 0.012 * L, pow(fy, 0.8));
  let dx = max(p.x - lead, (lead - c) - p.x);
  var d2 = max(dx, max(-p.y, p.y - hf));
  if (f.fin > 1.5 && f.fin < 2.5) {
    // a nick in the trailing edge, as photo-identification knows them
    d2 = max(d2, -(length(vec2<f32>(p.x - (lead - c), p.y - 0.55 * hf)) - 0.025 * L));
  }
  let dz = abs(p.z) - 0.02 * L * (1.0 - 0.7 * fy);
  return max(d2, dz);
}

fn flippers(q: vec3<f32>, f: Fig) -> f32 {
  let L = f.len;
  let t = 0.27;
  let s = spine(t, f);
  let r = radii(t, f);
  var p = q - vec3<f32>(0.5 * L - t * L - 0.03 * L, s.x - r.x * 0.62, s.y);
  p.z = abs(p.z) - r.y * 0.95 - 0.03 * L;
  // angled down and back
  let ca = 0.8; let sa = 0.6;
  p = vec3<f32>(p.x * ca - p.z * sa * 0.3, p.y + p.z * 0.45, p.z * ca + p.x * sa);
  let rad = vec3<f32>(0.09 * L, 0.016 * L, 0.05 * L);
  return (length(p / rad) - 1.0) * rad.y * 1.5;
}

fn flukes(q: vec3<f32>, f: Fig) -> f32 {
  let L = f.len;
  let s = spine(0.97, f);
  var p = q - vec3<f32>(-0.46 * L, s.x, s.y);
  // the flukes' angle of attack, through the slap's two phases
  let cf = cos(f.fluke); let sf = sin(f.fluke);
  p = vec3<f32>(p.x * cf + p.y * sf, -p.x * sf + p.y * cf, p.z);
  p.z = abs(p.z);
  // a lobe swept back from the tail stock
  let ca = 0.78; let sa = 0.62;
  let l = vec2<f32>((p.x + 0.02 * L) * ca - (p.z - 0.065 * L) * sa, (p.x + 0.02 * L) * sa + (p.z - 0.065 * L) * ca);
  let rad = vec2<f32>(0.03 * L, 0.075 * L);
  let d2 = (length(l / rad) - 1.0) * rad.x;
  let notch = -(length(vec2<f32>(p.x - 0.02 * L, p.z)) - 0.02 * L);
  return max(max(d2, notch), abs(p.y) - 0.012 * L);
}

fn orca(q: vec3<f32>, f: Fig) -> f32 {
  var d = body(q, f);
  d = smin(d, fin(q, f), 0.02 * f.len);
  d = smin(d, flippers(q, f), 0.012 * f.len);
  d = smin(d, flukes(q, f), 0.02 * f.len);
  return d;
}

fn normal(q: vec3<f32>, f: Fig) -> vec3<f32> {
  let e = 0.004 * f.len;
  let k = vec2<f32>(1.0, -1.0);
  return normalize(k.xyy * orca(q + k.xyy * e, f) + k.yyx * orca(q + k.yyx * e, f)
    + k.yxy * orca(q + k.yxy * e, f) + k.xxx * orca(q + k.xxx * e, f));
}

// The patches: how white (0 black .. 1 paper) the orca is at q (chin and belly, the flank behind the
// fin, the eye patch), how near q is to a patch's border (1 on it), and the saddle behind the fin: on a
// person's orca (`person` 1) a clean patch of paper inked round, the same on every phone, so a friend's
// orca is known from the pod's at a glance; on the pod's, none (their black runs on).
fn patches(q: vec3<f32>, f: Fig, person: f32) -> vec4<f32> {
  let t = clamp(0.5 - q.x / f.len, 0.0, 1.0);
  let s = spine(t, f);
  let r = radii(t, f);
  let p = q - vec3<f32>(0.0, s.x, s.y);
  let vy = p.y / max(r.x, 1e-3);
  let vz = abs(p.z) / max(r.y, 1e-3);
  var w = 0.0;
  var border = 0.0;
  // chin and belly
  let belly = (-0.35 - vy) / 0.07;
  let bspan = step(0.03, t) * (1.0 - smoothstep(0.58, 0.66, t));
  w = max(w, clamp(belly + 0.5, 0.0, 1.0) * bspan);
  border = max(border, (1.0 - smoothstep(0.3, 0.75, abs(belly))) * bspan);
  // the flank patch sweeping up behind the fin
  let fl = -0.15 + 0.75 * exp(-((t - 0.67) * (t - 0.67)) / 0.004);
  let flank = (fl - vy) / 0.06;
  let fspan = step(0.5, t) * (1.0 - smoothstep(0.8, 0.86, t)) * step(0.25, vz);
  w = max(w, clamp(flank + 0.5, 0.0, 1.0) * fspan);
  border = max(border, (1.0 - smoothstep(0.3, 0.75, abs(flank))) * fspan);
  // the eye patch
  let ex = (t - 0.135) / 0.055; let ey = (vy - 0.3) / 0.17;
  let e = (1.0 - (ex * ex + ey * ey)) / 0.12;
  let espan = step(0.4, vz);
  w = max(w, clamp(e + 0.5, 0.0, 1.0) * espan);
  border = max(border, (1.0 - smoothstep(0.3, 0.75, abs(e))) * espan);
  // the saddle behind the fin, over the back: a rounded patch
  let sx = (t - 0.57) / 0.1; let sy = (1.0 - vy) / 0.62;
  let sad = (1.0 - (sx * sx + sy * sy)) / 0.2;
  let on = person * step(0.85, length(vec2<f32>(vy, vz)));
  w = max(w, clamp(sad + 0.5, 0.0, 1.0) * on);
  border = max(border, (1.0 - smoothstep(0.3, 0.75, abs(sad))) * on);
  // the flukes' undersides pale
  if (t > 0.94 && p.y < -0.004 * f.len) { w = 1.0; }
  return vec4<f32>(step(0.5, w), border, 0.0, 0.0);
}

// Where q is on the figure's own skin: along it from the nose (m) and round it from the back, as an angle
// laid on one girth for the whole body, so each stroke keeps to one line of the form from nose to tail and
// the lines close together where the body narrows, as a cartoonist hatches a form; never rings. Past the
// tail stock the strokes run on along the flukes' chord. The third is how many times closer the lines
// come here than on the widest girth: where they crowd, the pen leaves every other one out (`spread`).
fn skin(q: vec3<f32>, f: Fig) -> vec3<f32> {
  let tr = 0.5 - q.x / f.len;
  let t = clamp(tr, 0.0, 1.0);
  let s = spine(t, f);
  let r = max(radii(t, f), vec2<f32>(0.004 * f.len));
  let p = q - vec3<f32>(0.0, s.x, s.y);
  // round from the top of the back; the seam where it closes falls on the white belly
  let th = atan2(p.z / r.y, p.y / r.x);
  let girth = 0.062 * f.len;
  // the fin stands off the body: its own height, so strokes run up it too
  let off = max(p.y - r.x, 0.0);
  let round = th * girth + off * sign(p.z + 1e-4) * 0.3 - off * 0.2;
  let k = smoothstep(0.9, 1.0, tr);
  let crowd = mix(girth / (0.5 * (r.x + r.y)), 1.0, k);
  return vec3<f32>(tr * f.len, mix(round, p.z, k), crowd);
}

// How much wider to rule the strokes where they crowd: by whole doublings, so the strokes kept run on
// unbroken from where all were drawn.
fn spread(crowd: f32) -> f32 {
  return exp2(floor(log2(clamp(crowd, 1.0, 16.0))));
}

struct FO { @location(0) c: vec4<f32>, @builtin(frag_depth) depth: f32 };

@fragment fn fs_main(i: VO) -> FO {
  let sk = i.a0.w;
  let cv = i.a1.xyz;
  let f = Fig(i.a1.w, i.a2.w, i.a3.w, i.a4.w, i.a5.x, i.a5.y);
  let fw = i.a2.xyz; let up = i.a3.xyz; let rt = i.a4.xyz;
  let seed = sheet() + i.a7.z * 13.0;
  // the drawing's hand: this frame's line a little off the last one's
  let jit = (vec2<f32>(vnoise(i.pos.xy * 0.02 + seed), vnoise(i.pos.yx * 0.02 + seed + 7.0)) - 0.5) * 1.2 * pt();
  let pxy = i.pos.xy + jit;
  let ro_v = vec3<f32>(cv.x + (pxy.x - i.a0.x) / sk, cv.y - (pxy.y - i.a0.y) / sk, cv.z - f.len);
  let rel = ro_v - cv;
  let ro = vec3<f32>(dot(rel, fw), dot(rel, up), dot(rel, rt));
  let rd = vec3<f32>(fw.z, up.z, rt.z);
  let B = 0.62 * f.len;
  let b = dot(ro, rd);
  let cc = dot(ro, ro) - B * B;
  let disc = b * b - cc;
  if (disc < 0.0) { discard; }
  var s = max(-b - sqrt(disc), 0.0);
  let s1 = -b + sqrt(disc);
  var hit = false;
  var mind = 1e9;
  var mins = s;
  let eps = max(0.4 / sk, 0.002 * f.len);
  for (var k = 0; k < 72; k++) {
    let d = orca(ro + rd * s, f);
    if (d < mind) { mind = d; mins = s; }
    if (d < eps) { hit = true; break; }
    s += max(d * 0.6, eps * 0.5);
    if (s > s1) { break; }
  }
  // the pen's width (m here): heavier on a person's orca, finer on the pod's, swelling and thinning; this
  // phone's own orca gone over again with a broad nib, so it is known from a friend's at a glance
  let pod = i.a7.x;
  let swell = 0.75 + 0.5 * vnoise(i.pos.xy * 0.05 + seed * 0.3);
  let lw = mix(1.6, 1.0, pod) * (1.0 + 1.1 * i.a7.w) * pt() * swell / sk;
  // a scene pixel, in metres: the pen's edge is drawn across one, never stepped
  let aa = 0.7 / sk;
  var cov = 1.0;
  var ink = 1.0;
  var y = 0.0;
  var depth = 0.0;
  if (!hit) {
    // the outline, where the pen passed the figure's edge
    cov = 1.0 - smoothstep(lw - aa, lw + aa, mind);
    if (cov < 0.02) { discard; }
    let pv = ro_v + vec3<f32>(0.0, 0.0, 1.0) * mins;
    y = world_y(pv);
    depth = depth01(pv.z);
  } else {
    let q = ro + rd * s;
    let nl = normal(q, f);
    let n = normalize(fw * nl.x + up * nl.y + rt * nl.z);
    let pv = ro_v + vec3<f32>(0.0, 0.0, 1.0) * s;
    y = world_y(pv);
    depth = depth01(pv.z);
    let key = normalize(vec3<f32>(-0.45, 0.75, -0.5));
    let pw = patches(q, f, 1.0 - pod);
    // the black filled the person's way (`fill`), the white left as the paper with a few strokes of
    // hatching where it turns from the lamp, the saddle ruled; drawn on the figure, so it travels with it
    let sq = skin(q, f);
    let pf = sq.xy * sk + vec2<f32>(hash21(vec2<f32>(seed, 1.0)), hash21(vec2<f32>(seed, 2.0))) * 2.0;
    let wide = spread(sq.z);
    let blk = fill(i.a7.y, pf, seed, wide);
    let away = clamp(0.3 - dot(n, key), 0.0, 1.0);
    // the shade on the white run along the body too, a little aslant, never round it in rings
    let form = hatch_wide(pf, 0.14, 2.6 * pt(), wide, away * 0.8, seed + 3.0);
    // a flash: the belly turned to the ball left clean paper
    ink = mix(blk, form * (1.0 - i.a5.z), pw.x);
    // the patches' borders and the inside of the outline, inked
    ink = max(ink, pw.y);
    let rim = 1.0 - abs(dot(n, vec3<f32>(0.0, 0.0, -1.0)));
    ink = max(ink, smoothstep(0.93, 0.96, rim));
    // the eye: a dot of paper in the black, ahead of the patch
    let t = clamp(0.5 - q.x / f.len, 0.0, 1.0);
    let ey = q.y - spine(t, f).x - radii(t, f).x * 0.12;
    if (abs(t - 0.075) < 0.012 && abs(ey) < 0.01 * f.len && abs(q.z) > radii(t, f).y * 0.6) { ink = 0.0; }
  }
  // coming and going, and deep down, the pen draws less of it: only some of its lines, level as the
  // water's, and the sea's own lines show between
  let vis = i.a5.w * (1.0 - 0.7 * smoothstep(20.0, 34.0, -y));
  if (vis < 0.995) {
    let g = 3.2 * pt();
    let row = abs(fract(i.pos.y / g) - 0.5) * 2.0;
    cov *= 1.0 - smoothstep(vis - 0.5 / g, vis + 0.5 / g, row);
    if (cov < 0.02) { discard; }
  }
  var o: FO;
  o.c = vec4<f32>(inked(ink) * cov, cov);
  o.depth = depth;
  return o;
}
