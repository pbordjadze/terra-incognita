// The map's three sheets under the camera, each cut with scissors and laid on the one below: the desert's
// (ochre, its dunes inked in short pen strokes), the old seabed's cut along the 1960 shore (salt white,
// stippled, cracked into a net), and the sea's (blue), cut again whenever the shore has walked. A sheet's edge
// is a run of short straight cuts: the cut is made on a lattice of triangles a few points across, and within
// each triangle the shore is the straight line where the water's level meets the ground, the corners nudged
// the way a hand cuts. Each sheet throws a small shadow from the stand's lamps (up and to the left).
// u.p0: the levels of the Small Aral, the western and eastern basins (m), the 1960 shore (m).
// u.p1: the lattice (px), pixels a point, the drawing's number, unused.

struct Cut { s: f32, d: f32, n: vec2<f32> };

// The sea's level over the ground (m) at a sample, and the old seabed's: below zero, dry.
fn wet_at(f: vec4<f32>) -> vec2<f32> {
  let w = f.y + f.z + f.w;
  let level = (f.y * u.p0.x + f.z * u.p0.y + f.w * u.p0.z) / max(w, 1e-3);
  let sea = select(-8.0, level - f.x, w > 0.02);
  let bed = select(-8.0, u.p0.w - f.x, w > 0.5);
  return vec2<f32>(sea, bed);
}

fn hash22(q: vec2<f32>) -> vec2<f32> {
  return vec2<f32>(hash2(q), hash2(q + vec2<f32>(17.3, 5.9))) - 0.5;
}

fn sample_at(px: vec2<f32>) -> vec2<f32> {
  let world = clamp(u.center + (px - u.size * 0.5) / u.scale, vec2<f32>(0.5), u.grid - 0.5);
  return wet_at(fld(world));
}

// a stroke of ink `w` px wide at distance `d` px
fn stroke(d: f32, w: f32) -> f32 { return 1.0 - smoothstep(w * 0.5, w * 0.5 + 0.9, d); }

// distance to the nearest edge of a jittered net of cells `cell` px across (dried salt cracking)
fn net(q: vec2<f32>, cell: f32) -> f32 {
  let g = q / cell;
  let i = floor(g);
  var d1 = 9.0;
  var d2 = 9.0;
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let n = i + vec2<f32>(f32(x), f32(y));
      let c = n + 0.5 + 0.7 * hash22(n);
      let d = length(g - c);
      if (d < d1) { d2 = d1; d1 = d; } else if (d < d2) { d2 = d; }
    }
  }
  return (d2 - d1) * 0.5 * cell;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let pt = u.p1.y;
  let lat = max(u.p1.x, 2.0);
  // which triangle of the lattice the pixel lies in (the diagonal flips cell to cell)
  let g = px / lat;
  let i = floor(g);
  var f = fract(g);
  let flip = hash2(i + vec2<f32>(3.1, 7.7)) < 0.5;
  if (flip) { f.x = 1.0 - f.x; }
  var a = vec2<f32>(0.0, 0.0);
  var b = vec2<f32>(1.0, 0.0);
  var c = vec2<f32>(1.0, 1.0);
  if (f.y > f.x) { b = vec2<f32>(0.0, 1.0); }
  let wa = 1.0 - max(f.x, f.y);
  let wc = min(f.x, f.y);
  let wb = 1.0 - wa - wc;
  // the corners in pixels, back in the unflipped frame
  var ca = a;
  var cb = b;
  var cc = c;
  if (flip) { ca.x = 1.0 - ca.x; cb.x = 1.0 - cb.x; cc.x = 1.0 - cc.x; }
  let pa = (i + ca) * lat;
  let pb = (i + cb) * lat;
  let pc = (i + cc) * lat;
  // each corner's value read a little off the lattice: the hand's wobble
  let sa = sample_at(pa + hash22(i + ca) * lat * 0.7);
  let sb = sample_at(pb + hash22(i + cb) * lat * 0.7);
  let sc = sample_at(pc + hash22(i + cc) * lat * 0.7);
  let s = wa * sa + wb * sb + wc * sc;
  // the gradient over the triangle (constant on it), for the distance to the cut and its shadow
  let e1 = pb - pa;
  let e2 = pc - pa;
  let det = e1.x * e2.y - e1.y * e2.x;
  let inv = 1.0 / select(det, 1.0, abs(det) < 1e-4);
  let gsea = vec2<f32>((sb.x - sa.x) * e2.y - (sc.x - sa.x) * e1.y, (sc.x - sa.x) * e1.x - (sb.x - sa.x) * e2.x) * inv;
  let gbed = vec2<f32>((sb.y - sa.y) * e2.y - (sc.y - sa.y) * e1.y, (sc.y - sa.y) * e1.x - (sb.y - sa.y) * e2.x) * inv;
  let dsea = s.x / max(length(gsea), 1e-4);
  let dbed = s.y / max(length(gbed), 1e-4);
  let light = normalize(vec2<f32>(0.55, 0.85));
  let nsea = -gsea / max(length(gsea), 1e-4);
  let nbed = -gbed / max(length(gbed), 1e-4);

  let q = px / pt;
  // the desert: ochre card, mottled, with dunes inked in short strokes along the wind
  let mottle = noise2(q * 0.035) - 0.5;
  var col = vec3<f32>(0.851, 0.722, 0.478) + mottle * 0.05;
  // dunes come in drifts, not rows: each row's dashes have their own length and spacing, and most of the
  // desert is left bare card
  let row = floor(q.y / 11.0);
  let span = 19.0 + 17.0 * hash2(vec2<f32>(row, 4.2));
  let dash = fract((q.x + row * 7.3) / span);
  let long = 0.12 + 0.3 * hash2(vec2<f32>(row, 9.1));
  let dune = stroke(abs(fract(q.y / 11.0) - 0.5) * 11.0 * pt, 0.8 * pt) * step(dash, long) * step(0.68, noise2(vec2<f32>(q.x * 0.012, row * 0.37)));
  col = mix(col, vec3<f32>(0.47, 0.33, 0.18), dune * 0.75);
  // the seabed's shadow on the desert, then the seabed
  let sh_bed = (1.0 - step(2.4 * pt, -dbed)) * step(dbed, 0.0) * step(0.25, dot(-nbed, light));
  col = col * (1.0 - 0.32 * sh_bed);
  if (dbed > 0.0) {
    var bed = vec3<f32>(0.925, 0.906, 0.851) + (noise2(q * 0.05 + 9.0) - 0.5) * 0.04;
    let crack = stroke(net(q, 8.5) * pt, 0.4 * pt) * smoothstep(0.3, 0.6, noise2(q * 0.03));
    let speck = step(0.93, hash2(floor(q * 0.9))) * 0.5;
    bed = mix(bed, vec3<f32>(0.50, 0.47, 0.43), max(crack * 0.55, speck * 0.3));
    // the cut edge catches the light
    bed = mix(bed, vec3<f32>(1.0), (1.0 - smoothstep(0.0, 0.9 * pt, dbed)) * 0.5);
    col = bed;
  }
  // the sea's shadow on the seabed, then the sea
  let sh_sea = (1.0 - step(2.4 * pt, -dsea)) * step(dsea, 0.0) * step(0.25, dot(-nsea, light));
  col = col * (1.0 - 0.38 * sh_sea * step(-8.0 * pt, dbed));
  if (dsea > 0.0) {
    var sea = vec3<f32>(0.153, 0.400, 0.510) + (noise2(q * 0.03 + 3.0) - 0.5) * 0.04;
    // deeper water a darker sheet laid under: two tones, as a cut-out would have it
    let deep = smoothstep(7.5, 8.5, s.x);
    sea = mix(sea, vec3<f32>(0.098, 0.290, 0.400), deep);
    // the swell inked in light, short, level strokes that ride the drawings
    let r2 = floor(q.y / 7.0);
    let wave = stroke(abs(fract(q.y / 7.0) - 0.5) * 7.0 * pt, 0.7 * pt)
      * step(fract((q.x + r2 * 13.1 + u.p1.z * 0.6) / 31.0), 0.22) * step(0.5, noise2(vec2<f32>(q.x * 0.03, r2)));
    sea = mix(sea, vec3<f32>(0.62, 0.80, 0.84), wave * 0.55);
    sea = mix(sea, vec3<f32>(0.86, 0.93, 0.94), (1.0 - smoothstep(0.0, 0.9 * pt, dsea)) * 0.45);
    col = sea;
  }
  return vec4<f32>(col, 1.0);
}
