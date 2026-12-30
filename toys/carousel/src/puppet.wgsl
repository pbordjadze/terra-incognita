// The orca puppets: each a carved and lacquered figure, black with ivory-white paint, a jointed tail its
// strings bend, lit by the studio's key lamp from up to the left, a cool fill, the ripple tray's light from
// above, and, for a person's orca, a coloured gel lamp behind it. Each is marched as a solid in its own
// quad, its depth written so the tin herring pass in front of and behind it.

struct VI {
  @location(0) a0: vec4<f32>, // centre px, half size px, px a metre
  @location(1) a1: vec4<f32>, // centre in view, length
  @location(2) a2: vec4<f32>, // forward, fin kind
  @location(3) a3: vec4<f32>, // up, beat
  @location(4) a4: vec4<f32>, // right, phase
  @location(5) a5: vec4<f32>, // bend, fluke, flash, here
  @location(6) a6: vec4<f32>, // gel, gel amount
  @location(7) a7: vec4<f32>, // pod (1) or person (0), -, -, -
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
  var r = radii(t, f);
  if (p.y < 0.0) { r.x *= 0.9; }
  let e = length(vec2<f32>(p.y / r.x, p.z / max(r.y, 1e-3)));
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
  var p = q - vec3<f32>(-0.47 * L, s.x, s.y);
  // the flukes' angle of attack, through the slap's two phases
  let cf = cos(f.fluke); let sf = sin(f.fluke);
  p = vec3<f32>(p.x * cf + p.y * sf, -p.x * sf + p.y * cf, p.z);
  p.z = abs(p.z);
  // a lobe swept back from the tail stock
  let ca = 0.86; let sa = 0.5;
  let l = vec2<f32>((p.x + 0.02 * L) * ca - (p.z - 0.11 * L) * sa, (p.x + 0.02 * L) * sa + (p.z - 0.11 * L) * ca);
  let rad = vec2<f32>(0.05 * L, 0.13 * L);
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

// The paint: black lacquer, ivory where the orca is white (chin and belly, the flank behind the fin, the
// eye patch), a grey saddle behind the fin, grooves where the tail's joints are.
fn paint(q: vec3<f32>, f: Fig, pod: f32) -> vec3<f32> {
  let black = vec3<f32>(0.03, 0.03, 0.036);
  let white = vec3<f32>(0.9, 0.88, 0.8);
  let t = clamp(0.5 - q.x / f.len, 0.0, 1.0);
  let s = spine(t, f);
  let r = radii(t, f);
  let p = q - vec3<f32>(0.0, s.x, s.y);
  let vy = p.y / max(r.x, 1e-3);
  let vz = abs(p.z) / max(r.y, 1e-3);
  var w = 0.0;
  // chin and belly
  w = max(w, smoothstep(-0.28, -0.42, vy) * step(0.03, t) * (1.0 - smoothstep(0.58, 0.66, t)));
  // the flank patch sweeping up behind the fin
  let flank = -0.15 + 0.75 * exp(-((t - 0.67) * (t - 0.67)) / 0.004);
  w = max(w, smoothstep(flank + 0.06, flank - 0.06, vy) * step(0.5, t) * (1.0 - smoothstep(0.8, 0.86, t)) * step(0.25, vz));
  // the eye patch
  let ex = (t - 0.135) / 0.055; let ey = (vy - 0.3) / 0.17;
  w = max(w, smoothstep(1.05, 0.9, ex * ex + ey * ey) * step(0.4, vz));
  var c = mix(black, white, w);
  // the saddle
  let sad = smoothstep(0.46, 0.5, t) * (1.0 - smoothstep(0.6, 0.66, t)) * smoothstep(0.5, 0.7, vy);
  c = mix(c, vec3<f32>(0.34, 0.33, 0.33), sad * (0.65 + 0.2 * pod));
  // the flukes' undersides pale
  if (t > 0.94 && p.y < -0.004 * f.len) { c = mix(c, white * 0.8, 0.6); }
  // the joints of the tail, where its strings turn it
  let groove = min(abs(t - 0.62), abs(t - 0.79));
  c *= mix(0.45, 1.0, smoothstep(0.0, 0.006, groove));
  return c;
}

struct FO { @location(0) c: vec4<f32>, @builtin(frag_depth) depth: f32 };

@fragment fn fs_main(i: VO) -> FO {
  let sk = i.a0.w;
  let cv = i.a1.xyz;
  let f = Fig(i.a1.w, i.a2.w, i.a3.w, i.a4.w, i.a5.x, i.a5.y);
  let fw = i.a2.xyz; let up = i.a3.xyz; let rt = i.a4.xyz;
  let ro_v = vec3<f32>(cv.x + (i.pos.x - i.a0.x) / sk, cv.y - (i.pos.y - i.a0.y) / sk, cv.z - f.len);
  let rd_v = vec3<f32>(0.0, 0.0, 1.0);
  let rel = ro_v - cv;
  let ro = vec3<f32>(dot(rel, fw), dot(rel, up), dot(rel, rt));
  let rd = vec3<f32>(fw.z, up.z, rt.z);
  // the figure's bounding sphere
  let B = 0.62 * f.len;
  let b = dot(ro, rd);
  let cc = dot(ro, ro) - B * B;
  let disc = b * b - cc;
  if (disc < 0.0) { discard; }
  var s = max(-b - sqrt(disc), 0.0);
  let s1 = -b + sqrt(disc);
  var hit = false;
  let eps = max(0.6 / sk, 0.002 * f.len);
  for (var k = 0; k < 64; k++) {
    let d = orca(ro + rd * s, f);
    if (d < eps) { hit = true; break; }
    s += d * 0.7;
    if (s > s1) { break; }
  }
  if (!hit) { discard; }
  let q = ro + rd * s;
  let nl = normal(q, f);
  let n = normalize(fw * nl.x + up * nl.y + rt * nl.z);
  let pv = ro_v + rd_v * s;
  let y = world_y(pv);
  let wz = world_z(pv);
  let V = vec3<f32>(0.0, 0.0, -1.0);
  let key = normalize(vec3<f32>(-0.45, 0.75, -0.5));
  let fill = normalize(vec3<f32>(0.75, 0.05, -0.6));
  let back = normalize(vec3<f32>(0.25, 0.45, 0.85));
  let under = smoothstep(0.0, 3.0, -y);
  // under the water the key comes through a blue-green gel, dimmer with depth, netted by the ripple tray
  let keyc = mix(vec3<f32>(1.0, 0.93, 0.8), vec3<f32>(0.5, 0.8, 0.82) * exp(y * 0.03), under);
  let net = ripple(vec2<f32>(pv.x, wz), y) * max(dot(n, vec3<f32>(0.0, cos(u.tilt), sin(u.tilt))), 0.0) * under;
  let base = paint(q, f, i.a7.x);
  let dif = max(dot(n, key) * 0.85 + 0.15, 0.0);
  var c = base * (keyc * dif * 1.25 + vec3<f32>(0.3, 0.42, 0.55) * max(dot(n, fill), 0.0) * 0.35 + vec3<f32>(0.6, 0.85, 0.85) * net * 0.9);
  // lacquer
  let h = normalize(key + V);
  c += keyc * pow(max(dot(n, h), 0.0), 36.0) * 0.55;
  // the gel lamp behind a person's orca: its rim in their colour
  let rim = pow(1.0 - max(dot(n, V), 0.0), 1.6) * smoothstep(-0.4, 0.5, dot(n, back) + 0.3);
  c += i.a6.rgb * i.a6.a * rim * 1.3;
  // the belly turned to the light as it flashes
  c += base * i.a5.z * 0.35 * smoothstep(0.5, 0.9, base.r);
  // the water's haze, and the deep it comes up out of
  let hz = clamp(haze(y, pv.z) + (1.0 - i.a5.w) * 0.85, 0.0, 1.0);
  c = mix(c, water(y), hz);
  var o: FO;
  o.c = to_screen(c);
  o.depth = depth01(pv.z);
  return o;
}
