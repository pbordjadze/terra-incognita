// The cut-out pieces moved over the cloth, as a panorama's figures were: each whale shark a side-on
// figure painted on card in the cloth's own paint (the dark grey-blue back with its chalk spots and pale
// bars, the white belly), run along its own track across the sea. What is above the water (the first
// dorsal fin and the back of a shark at the top, the open mouth of one hanging head-up to feed) is the
// card itself; what is below is seen dimly through the painted water. Then the tuna's boil and the
// spreading slick of their eggs. `su` is the show's uniform (stage.wgsl); `under` the painted cloth.
const SHARKS: i32 = 13;
const PATCHES: i32 = 4;
const SH0: i32 = 4;
const PA0: i32 = 56;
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
  return (0.05 + 0.04 * ss(0.0, 0.2, a)) * (1.0 - 0.78 * ss(0.3, 0.84, a));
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
    d = min(d, tri_d(q, vec2<f32>(-0.02, AXIS - 0.01 * gape), vec2<f32>(-0.02, AXIS + 0.07 * gape), vec2<f32>(0.07, AXIS + 0.012)));
  }
  // the fins: the tall first dorsal, the small second, the pectoral, and the tail's two lobes, which
  // narrow and widen as the tail sweeps side to side
  let top = AXIS - half_depth(0.45);
  var fin = tri_d(q, vec2<f32>(0.37, top + 0.012), vec2<f32>(0.53, AXIS - half_depth(0.53) + 0.012), vec2<f32>(0.57, top - 0.11));
  fin = min(fin, tri_d(q, vec2<f32>(0.7, AXIS - 0.03), vec2<f32>(0.77, AXIS - 0.022), vec2<f32>(0.78, AXIS - 0.06)));
  let belly = AXIS + half_depth(0.25);
  fin = min(fin, tri_d(q, vec2<f32>(0.2, belly - 0.015), vec2<f32>(0.3, belly - 0.02), vec2<f32>(0.37, belly + 0.085)));
  let sw = 0.35 + 0.65 * abs(cos(tail * 2.4));
  fin = min(fin, tri_d(q, vec2<f32>(0.8, AXIS - 0.02), vec2<f32>(0.89, AXIS + 0.018), vec2<f32>(0.86 + 0.14 * sw, AXIS - 0.19)));
  fin = min(fin, tri_d(q, vec2<f32>(0.82, AXIS + 0.005), vec2<f32>(0.88, AXIS - 0.01), vec2<f32>(0.85 + 0.1 * sw, AXIS + 0.1)));
  return vec2<f32>(min(d, fin), select(0.0, 1.0, fin < d));
}

// The paint on the card at body point `q`: the dark back with chalk spots and pale bars, the ridges along
// the flank, the white belly, the mouth's dark inside.
fn card_paint(q: vec2<f32>, seed: f32, len: f32, gape: f32) -> vec3<f32> {
  let a = q.x;
  let rel = (q.y - AXIS) / max(half_depth(clamp(a, 0.0, 0.9)), 0.01);
  var c = mix(vec3<f32>(0.27, 0.33, 0.42), vec3<f32>(0.2, 0.25, 0.33), ss(0.2, 0.9, a));
  c = mix(c, vec3<f32>(0.85, 0.86, 0.82), ss(0.25, 0.55, rel) * step(a, 0.86));
  // the spots: a grid of chalk dabs, no sharper than a pixel, fading to the pale they would average to
  let cs = 0.017;
  let g = q / cs + seed * 31.0;
  let id = floor(g);
  let f = fract(g) - 0.5 + (hash22(id) - 0.5) * 0.35;
  let px = 1.0 / max(len * cs, 1.0);
  let e = max(0.08, px * 1.2);
  let r = 0.14 + 0.12 * hash2(id + 5.0);
  let spot = mix(ss(r + e * 0.5, r - e * 0.5, length(f)) * step(0.2, hash2(id + 2.0)), 0.15, ss(0.22, 0.45, px));
  let bars = ss(0.006, 0.003, abs(fract(a / 0.055 + seed) - 0.5) * 0.055) * step(0.2, a) * step(a, 0.8) * step(0.35, noise2(vec2<f32>(a * 40.0, q.y * 60.0)));
  let back = 1.0 - ss(0.1, 0.4, rel);
  c = mix(c, vec3<f32>(0.88, 0.89, 0.84), max(spot, bars * 0.3) * back);
  let ridge = ss(0.004, 0.0, min(abs(rel + 0.55), abs(rel + 0.1)) * 0.06) * step(0.15, a) * step(a, 0.85);
  c = mix(c, vec3<f32>(0.5, 0.57, 0.64), ridge * 0.6);
  // the open mouth, its pale lips round the dark of it
  let gm = max(gape, 0.1);
  let m = tri_d(q, vec2<f32>(-0.03, AXIS - 0.004 * gm), vec2<f32>(-0.03, AXIS + 0.06 * gm), vec2<f32>(0.065, AXIS + 0.012));
  let open = step(0.05, gape);
  c = mix(c, vec3<f32>(0.78, 0.76, 0.72), ss(0.012, 0.0, abs(m + 0.006)) * open);
  return mix(c, vec3<f32>(0.13, 0.09, 0.11), ss(0.0, -0.008, m) * open);
}

// The waterline's breadth at a shark: 1 on it, 0 a few pixels off.
fn band(dy: f32, len: f32) -> f32 {
  let z = dy / max(1.5, len * 0.012);
  return exp(-z * z);
}

// One shark over the cloth, the part above the water (`above`) or the part below it: (colour, coverage).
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
  // cut out with scissors: the edge a pixel wide and a little uneven
  let dpx = fig.x * len * wide + (noise2(px * 0.35 + s2.y * 50.0) - 0.5) * 0.7;
  if (above) {
    var col = card_paint(q, s2.y, len, s1.z);
    col = col * (0.9 + 0.2 * bristle(px, vec2<f32>(1.0, 0.15), 10.0, 2.0));
    // the card's cut edge, darker, and the water breaking white along the waterline
    col = col * (1.0 - 0.35 * ss(-2.5, -0.5, dpx));
    let cover = clamp(0.5 - dpx, 0.0, 1.0);
    let wl = band(px.y - water, len);
    let foam = ss(len * 0.02 + 2.5, 0.0, dpx) * wl * ss(0.3, 0.7, noise2(vec2<f32>(px.x * 0.12, s1.y * 3.0)));
    let c = mix(col, vec3<f32>(0.94, 0.95, 0.93), foam * (1.0 - cover));
    return vec4<f32>(mix(c, vec3<f32>(0.94, 0.95, 0.93), foam * 0.6), max(cover, foam * 0.9));
  }
  // under the water: a dark shape and the ghost of its spots, softer and fainter the deeper it is
  let deep = s2.x;
  let soft = 1.0 + 5.0 * deep + len * 0.01;
  let cover = ss(soft, -soft, dpx);
  let ghost = under * mix(vec3<f32>(0.42, 0.55, 0.66), vec3<f32>(0.62, 0.72, 0.8), ss(0.2, 0.6, (q.y - AXIS) / 0.09));
  let wl = band(px.y - water, len);
  let foam = ss(len * 0.02 + 2.5, 0.0, dpx) * wl * ss(0.35, 0.75, noise2(vec2<f32>(px.x * 0.12, s1.y * 3.0)));
  let c = mix(ghost, vec3<f32>(0.94, 0.95, 0.93), foam);
  return vec4<f32>(c, max(cover * (0.62 - 0.4 * deep), foam * 0.8));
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
    let along = dot(fp, dir);
    let across = dot(fp, vec2<f32>(-dir.y, dir.x));
    let fish = ss(1.0, 0.8, length(vec2<f32>(along / 0.19, across / 0.055))) * step(h, 0.6 * boil);
    col = mix(col, mix(vec3<f32>(0.2, 0.27, 0.38), vec3<f32>(0.85, 0.88, 0.9), ss(-0.05, 0.12, along)), fish);
    // the water churned white where they break it: short strokes that come and go
    let churn = bristle(px + vec2<f32>(t * 9.0, 0.0), vec2<f32>(1.0, 0.1), 7.0, 1.6) - (1.0 - boil) * 0.5;
    let froth = ss(0.5, 0.65, churn) * ss(1.0, 0.5, lq);
    col = mix(col, vec3<f32>(0.93, 0.95, 0.94), froth * 0.85);
    a = max(a, max(fish, froth * 0.85));
  }
  return vec4<f32>(col, a);
}

