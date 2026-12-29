// The cut-out pieces moved over the cloth, as a panorama's figures were: each whale shark a side-on
// figure painted on card in the cloth's own paint (the dark grey-blue back with its chalk spots and pale
// bars, the white belly), run along its own track across the sea. What is above the water (the first
// dorsal fin and the back of a shark at the top, the open mouth of one hanging head-up to feed) is the
// card itself; what is below is seen dimly through the painted water. Then the tuna's boil and the
// spreading slick of their eggs. `su` is the show's uniform (stage.wgsl); `under` the painted cloth.
const SHARKS: i32 = 10;
const PATCHES: i32 = 4;
const SH0: i32 = 4;
const PA0: i32 = 44;
struct SU { v: array<vec4<f32>, 64> };
@group(0) @binding(0) var<uniform> su: SU;

// The signed distance from `p` to a triangle (negative inside), in `p`'s units.
fn edge_d(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
  let e = b - a;
  return dot(p - a, normalize(vec2<f32>(e.y, -e.x)));
}
fn tri_d(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, c: vec2<f32>) -> f32 {
  let s = sign((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x));
  return max(max(edge_d(p, a, b) * s, edge_d(p, b, c) * s), edge_d(p, c, a) * s);
}

// The body's half-depth at `a` (0 the nose, 1 the tail's tip), in lengths, about its axis at `AXIS`:
// the broad blunt head, deepest behind it, a long taper to the tail's stalk.
const AXIS: f32 = 0.09;
fn half_depth(a: f32) -> f32 {
  return (0.055 + 0.035 * sqrt(clamp(a / 0.22, 0.0, 1.0))) * (1.0 - 0.78 * ss(0.3, 0.84, a));
}

// The open mouth seen from the side: a gape at the very front of the flat head, wider as the lower jaw
// drops, running a little way back into the head.
fn mouth_d(q: vec2<f32>, gape: f32) -> f32 {
  let c = vec2<f32>(0.02, AXIS + 0.012 * gape);
  let r = vec2<f32>(0.055, 0.004 + 0.013 * gape);
  let e = (q - c) / r;
  return (length(e) - 1.0) * min(r.x, r.y);
}

// A shark's figure at body point `q` (along from the nose, down from its back's line), in lengths: the
// distance to its outline, and which part (0 the body, 1 a fin).
fn figure(q: vec2<f32>, tail: f32, gape: f32) -> vec2<f32> {
  let a = q.x;
  let hd = half_depth(clamp(a, 0.0, 0.9));
  var d = max(abs(q.y - AXIS) - hd, max(0.05 - a, a - 0.88));
  // the blunt head, and the mouth's wedge cut into it when it opens
  d = min(d, length(vec2<f32>((a - 0.05) / 0.05, (q.y - AXIS) / 0.05)) * 0.05 - 0.05);
  if (gape > 0.05) {
    d = min(d, mouth_d(q, gape));
  }
  // the fins: the tall first dorsal, the small second, the pectoral, and the tail's two lobes, which
  // narrow and widen as the tail sweeps side to side
  let top = AXIS - half_depth(0.45);
  var fin = tri_d(q, vec2<f32>(0.37, top + 0.012), vec2<f32>(0.53, AXIS - half_depth(0.53) + 0.012), vec2<f32>(0.57, top - 0.11));
  fin = min(fin, tri_d(q, vec2<f32>(0.7, AXIS - 0.03), vec2<f32>(0.77, AXIS - 0.022), vec2<f32>(0.78, AXIS - 0.06)));
  let belly = AXIS + half_depth(0.25);
  fin = min(fin, tri_d(q, vec2<f32>(0.21, belly - 0.015), vec2<f32>(0.31, belly - 0.02), vec2<f32>(0.37, belly + 0.05)));
  let sw = 0.35 + 0.65 * abs(cos(tail * 2.4));
  fin = min(fin, tri_d(q, vec2<f32>(0.8, AXIS - 0.02), vec2<f32>(0.89, AXIS + 0.018), vec2<f32>(0.87 + 0.1 * sw, AXIS - 0.16)));
  fin = min(fin, tri_d(q, vec2<f32>(0.82, AXIS + 0.005), vec2<f32>(0.88, AXIS - 0.01), vec2<f32>(0.86 + 0.06 * sw, AXIS + 0.07)));
  return vec2<f32>(min(d, fin), select(0.0, 1.0, fin < d));
}

// The chalk spots, each a dab of a small round brush laid by hand: no two the same size or turned the
// same way, here and there one missing, the hairs showing across it, and none sharper than a pixel or
// two (smaller ones fade to the pale they average to). `len` is the shark's length in pixels.
fn spots(q: vec2<f32>, seed: f32, len: f32) -> f32 {
  let cs = 0.02;
  let g = q / cs + seed * 31.0;
  let px = 1.0 / max(len * cs, 1.0);
  let e = max(0.07, px * 1.3);
  var dab = 0.0;
  // the dabs are laid loosely, so one may reach into the next cell: look at the four nearest
  let base = floor(g - 0.5);
  for (var j = 0; j < 2; j = j + 1) {
    for (var i = 0; i < 2; i = i + 1) {
      let id = base + vec2<f32>(f32(i), f32(j));
      let h = hash22(id + 7.0);
      let f = g - id - 0.5 - (h - 0.5) * 0.7;
      let ang = hash2(id + 4.0) * 3.1416;
      let rf = vec2<f32>(f.x * cos(ang) + f.y * sin(ang), f.y * cos(ang) - f.x * sin(ang));
      let hs = hash2(id + 5.0);
      let r = 0.07 + 0.26 * hs * hs;
      let d = length(rf * vec2<f32>(1.0, 1.2 + 0.8 * h.y)) + 0.12 * (noise2(rf * 7.0 + id) - 0.5);
      let hair = 0.65 + 0.35 * noise2(vec2<f32>(rf.x * 3.0, rf.y * 16.0) + id * 3.0);
      dab = max(dab, ss(r + e * 0.5, r - e * 0.5, d) * hair * step(0.38, hash2(id + 2.0)));
    }
  }
  return mix(dab, 0.12, ss(0.22, 0.45, px));
}

// The paint on the card at body point `q`, laid with the cloth's brush: the dark back in strokes running
// along the body, the chalk spots and pale bars dabbed on, the ridges along the flank, the white belly
// brushed in, the mouth's dark inside.
fn card_paint(q: vec2<f32>, seed: f32, len: f32, gape: f32) -> vec3<f32> {
  let a = q.x;
  let rel = (q.y - AXIS) / max(half_depth(clamp(a, 0.0, 0.9)), 0.01);
  let qp = q * len;
  let st = bristle(qp + seed * 90.0, vec2<f32>(1.0, 0.08), max(len * 0.06, 4.0), max(len * 0.006, 1.0));
  var c = mix(vec3<f32>(0.29, 0.35, 0.44), vec3<f32>(0.2, 0.25, 0.33), ss(0.2, 0.9, a + 0.3 * (st - 0.5)));
  c = c * (0.86 + 0.28 * st);
  let belly = ss(0.2, 0.6, rel + 0.25 * (st - 0.5)) * step(a, 0.86);
  c = mix(c, vec3<f32>(0.84, 0.85, 0.8) * (0.92 + 0.12 * st), belly);
  let spot = spots(q, seed, len);
  let bars = ss(0.006, 0.002, abs(fract(a / 0.06 + seed + 0.2 * noise2(q * 30.0)) - 0.5) * 0.06) * step(0.2, a) * step(a, 0.8) * step(0.4, noise2(vec2<f32>(a * 40.0, q.y * 60.0)));
  let back = 1.0 - ss(0.1, 0.45, rel);
  let chalk = mix(vec3<f32>(0.9, 0.9, 0.84), vec3<f32>(0.74, 0.8, 0.84), hash2(floor(q / 0.019) + 9.0));
  c = mix(c, chalk, max(spot, bars * 0.35 * st) * back);
  let ridge = ss(0.004, 0.0, min(abs(rel + 0.55), abs(rel + 0.1)) * 0.06) * step(0.15, a) * step(a, 0.85);
  c = mix(c, vec3<f32>(0.5, 0.57, 0.64), ridge * 0.4 * st);
  // the open mouth, its pale lips round the dark of it
  let m = mouth_d(q, max(gape, 0.1));
  let open = step(0.05, gape);
  c = mix(c, vec3<f32>(0.66, 0.64, 0.62), ss(0.005, 0.0, abs(m + 0.003)) * open * 0.7);
  return mix(c, vec3<f32>(0.13, 0.09, 0.11), ss(0.0, -0.008, m) * open);
}

// The waterline's breadth at a shark: 1 on it, 0 a few pixels off.
fn band(dy: f32, len: f32) -> f32 {
  let z = dy / max(1.5, len * 0.012);
  return exp(-z * z);
}

// One shark over the cloth, the part above the water (`above`) or the part below it: (colour, coverage).
// Below, the colour is the cloth `under` with the body's shadow already laid in, so a nearer body over a
// farther one hides it rather than darkening the two into one mass.
fn shark(px: vec2<f32>, k: i32, under: vec3<f32>, above: bool) -> vec4<f32> {
  let s0 = su.v[SH0 + k * 4];
  let s1 = su.v[SH0 + k * 4 + 1];
  let s2 = su.v[SH0 + k * 4 + 2];
  let len = s0.z;
  let face = s0.w;
  let water = s0.y;
  if ((px.y < water) != above) {
    return vec4<f32>(0.0);
  }
  // the card turned side-on to us; as it turns about it narrows to its edge
  let wide = max(abs(face), 0.04);
  let dir = select(-1.0, 1.0, face >= 0.0);
  let tilt = s1.w;
  // the nose's place: at the water when it feeds, the head lifted clear
  let nose = vec2<f32>(s0.x + dir * 0.5 * len * wide, water + s1.x + (AXIS + 0.012) * len - tilt * 0.27 * len);
  let o = vec2<f32>((px.x - nose.x) * dir / wide, px.y - nose.y) / len;
  let th = tilt * 0.9;
  let r = vec2<f32>(o.x * cos(th) - o.y * sin(th), o.x * sin(th) + o.y * cos(th));
  let q = vec2<f32>(-r.x, r.y + AXIS + 0.004 * sin(s1.y * 2.4 + r.x * 4.0) * r.x);
  let fig = figure(q, s1.y, s1.z);
  // cut out and painted by hand: the edge ragged with the brush's hairs, never a ruled line
  let rag = (bristle(px + s2.y * 50.0, vec2<f32>(dir, 0.2), 6.0, 1.3) - 0.5) * 1.8 + (noise2(px * 0.35 + s2.y * 50.0) - 0.5) * 0.8;
  let dpx = fig.x * len * wide + rag;
  let wl = band(px.y - water, len);
  let foam = ss(len * 0.025 + 3.0, 0.0, dpx) * wl * ss(0.3, 0.7, noise2(vec2<f32>(px.x * 0.12, s1.y * 3.0)));
  if (above) {
    var col = card_paint(q, s2.y, len, s1.z);
    // the card's cut edge, darker, and the water breaking white along the waterline
    col = col * (1.0 - 0.3 * ss(-2.5, -0.5, dpx));
    let cover = clamp(0.6 - dpx * 0.7, 0.0, 1.0);
    let c = mix(col, vec3<f32>(0.94, 0.95, 0.93), foam * (1.0 - cover));
    return vec4<f32>(mix(c, vec3<f32>(0.94, 0.95, 0.93), foam * 0.6), max(cover, foam * 0.9));
  }
  // under the water: a dark shape and the ghost of its spots, darkest just under the surface where it
  // joins what shows above, softer and fainter the deeper it lies
  let deep = s2.x;
  let below = max(px.y - water, 0.0) / len;
  let soft = 1.0 + 4.0 * deep + len * 0.006 + 3.0 * below * len * 0.02;
  let cover = ss(soft, -soft, dpx);
  // the broad body carries the figure; the fins, thin and edge-on, fade into the water
  let strength = (0.76 - 0.36 * deep) * mix(1.0, 0.75, ss(0.0, 0.4, below)) * select(1.0, 0.5, fig.y > 0.5);
  var ghost = under * mix(vec3<f32>(0.4, 0.52, 0.64), vec3<f32>(0.52, 0.62, 0.72), ss(0.2, 0.7, (q.y - AXIS) / 0.09));
  let back = 1.0 - ss(0.1, 0.45, (q.y - AXIS) / max(half_depth(clamp(q.x, 0.0, 0.9)), 0.01));
  ghost = mix(ghost, under * 0.95, spots(q, s2.y, len * 0.6) * back * (0.5 - 0.4 * deep));
  // the water's own brushwork over it
  let wash = bristle(px, vec2<f32>(1.0, 0.05), 14.0, 2.0);
  let c = mix(under, ghost, strength * (0.85 + 0.3 * wash));
  return vec4<f32>(mix(c, vec3<f32>(0.94, 0.95, 0.93), foam * 0.8), max(cover, foam * 0.8));
}

// A skipjack tuna seen from the side as it darts: a spindle of a body, dark blue back and silver belly
// with its dark stripes, the forked tail. `fp` the point in its own frame (along, across), in body
// lengths from its middle. (colour, coverage)
fn tuna(fp: vec2<f32>) -> vec4<f32> {
  let a = fp.x;
  let hw = 0.22 * sqrt(max(1.0 - a * a * 4.0, 0.0)) * (1.0 - 0.3 * ss(0.0, 0.5, -a));
  var d = select(1.0, abs(fp.y) - hw, abs(a) < 0.5);
  // the tail's fork behind
  let tx = -a - 0.45;
  let fork = abs(abs(fp.y) - tx * 0.9) - 0.05;
  d = min(d, select(1.0, fork, tx > 0.0 && tx < 0.2));
  let cover = ss(0.03, -0.01, d);
  var c = mix(vec3<f32>(0.16, 0.22, 0.36), vec3<f32>(0.84, 0.87, 0.9), ss(-0.04, 0.06, fp.y));
  c = mix(c, vec3<f32>(0.32, 0.36, 0.44), ss(0.015, 0.0, abs(fract(fp.y * 14.0 + 0.5) - 0.5) / 14.0) * step(0.04, fp.y) * 0.7);
  return vec4<f32>(c, cover);
}

// The tuna's spawn: the boil of fish at the surface and the cream slick of their eggs spreading.
fn spawn_patch(px: vec2<f32>, k: i32, t: f32, under: vec3<f32>) -> vec4<f32> {
  let pa = su.v[PA0 + k * 2];
  let pb = su.v[PA0 + k * 2 + 1];
  let r = pa.z;
  if (r <= 0.5) {
    return vec4<f32>(0.0);
  }
  let d = px - pa.xy;
  // the slick drawn out along the coast by the current, its edge ragged
  let q = vec2<f32>(d.x / 1.5, d.y / max(pa.w, 0.04)) / r;
  let rr = 1.0 + 0.7 * (fbm(q * 1.6 + pb.w * 13.0) - 0.5);
  let lq = length(q);
  if (lq > 1.6) {
    return vec4<f32>(0.0);
  }
  let slick = ss(rr, rr - 0.7, lq) * clamp(pb.x, 0.0, 1.0) * (0.6 + 0.4 * ss(0.3, 0.7, noise2(q * 5.0 + 3.0)));
  // the slick: a milky cream skin on the water, its edge dragged in the brush's direction
  let skin = 0.55 + 0.25 * bristle(px, vec2<f32>(1.0, 0.0), 18.0, 3.0);
  var col = mix(under, vec3<f32>(0.84, 0.86, 0.76), skin * slick);
  let eg = px / 4.0 + pb.w * 77.0;
  let egg = ss(0.32, 0.12, length(fract(eg) - 0.5 - (hash22(floor(eg)) - 0.5) * 0.4)) * step(0.7, hash2(floor(eg))) * slick;
  col = mix(col, vec3<f32>(0.96, 0.94, 0.84), egg * 0.7);
  var a = max(slick * 0.9, egg);
  // the tuna, darting dashes of blue and silver, and their splashes
  let boil = pb.y * ss(1.1, 0.6, lq);
  if (boil > 0.01) {
    let cs = max(r * 0.2, 6.0);
    let g = px / cs;
    let id = floor(g);
    let h = hash2(id + pb.w * 19.0);
    let ph = h * 40.0;
    let mv = vec2<f32>(sin(t * 3.1 + ph), cos(t * 2.3 + ph * 1.7));
    let dir = normalize(vec2<f32>(cos(t * 3.1 + ph), -sin(t * 2.3 + ph * 1.7) * 0.7) + 0.0001);
    let fp = fract(g) - 0.5 - mv * 0.18;
    let along = dot(fp, dir) / 0.42;
    let across = dot(fp, vec2<f32>(-dir.y, dir.x)) / 0.42;
    let fish = tuna(vec2<f32>(along, across * sign(dir.x + 0.0001)));
    let show = fish.a * step(h, 0.6 * boil);
    col = mix(col, fish.rgb, show);
    // the water churned white where they break it: short strokes that come and go
    let churn = bristle(px + vec2<f32>(t * 9.0, 0.0), vec2<f32>(1.0, 0.1), 7.0, 1.6) - (1.0 - boil) * 0.5;
    let froth = ss(0.5, 0.65, churn) * ss(1.0, 0.5, lq);
    col = mix(col, vec3<f32>(0.93, 0.95, 0.94), froth * 0.85);
    a = max(a, max(show, froth * 0.85));
  }
  return vec4<f32>(col, a);
}

