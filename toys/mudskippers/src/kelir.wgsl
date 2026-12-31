// The kelir from the audience's side: a white cotton cloth, a kerosene pressure lamp hung at its middle
// behind it, and between them the dalang's cut cowhide figures, each casting its shadow. A figure pressed to
// the cloth throws a sharp shadow its own size, the punched holes in it showing as points of light; lifted
// toward the lamp, its shadow grows about the lamp's foot and softens at the edge (the lamp's mantle is not a
// point), until the holes blur shut. Nothing is drawn but light and what stands in its way.
//
// Places come in as "duel units" (`flat.rs`): s along the line between the two players (-1 at seat 0's
// edge, +1 at seat 1's), x across it; the pass turns each screen pixel into those for every figure's own
// distance from the cloth.

struct U { v: array<vec4<f32>, 24> };
@group(0) @binding(0) var<uniform> u: U;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}
fn sq(x: f32) -> f32 { return x * x; }
fn rot(p: vec2<f32>, a: f32) -> vec2<f32> {
  let c = cos(a); let s = sin(a);
  return vec2<f32>(c * p.x - s * p.y, s * p.x + c * p.y);
}
fn sd_ellipse(p: vec2<f32>, r: vec2<f32>) -> f32 {
  // (a cheap bound: exact enough for a shadow's soft edge)
  let k = length(p / r);
  return (k - 1.0) * min(r.x, r.y);
}
fn sd_seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
  let pa = p - a; let ba = b - a;
  let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
  return length(pa - ba * h);
}

// ---- where things are -------------------------------------------------------------------------------

fn center() -> vec2<f32> { return u.v[1].xy; }
fn unit() -> f32 { return max(u.v[1].z, 1.0); }
fn axis() -> vec2<f32> { return u.v[2].xy; }
fn across() -> vec2<f32> { return u.v[2].zw; }
fn lamp() -> vec2<f32> { return u.v[5].xy; }

// A screen pixel as the point on a figure `z` of the way to the lamp whose shadow falls there (duel units:
// x across, s along). The shadow of a figure at z is the figure scaled 1 / (1 - k z) about the lamp's foot.
fn at_lift(px: vec2<f32>, z: f32) -> vec2<f32> {
  let k = 1.0 - 0.3 * clamp(z, 0.0, 1.0);
  let q = lamp() + (px - lamp()) * k;
  let d = q - center();
  return vec2<f32>(dot(d, across()), dot(d, axis())) / unit();
}
// The soft edge of a figure's shadow at z (duel units): the mantle's size seen from the cloth.
fn penumbra(z: f32) -> f32 {
  let k = 0.3 * clamp(z, 0.0, 1.0);
  return 0.0035 + 0.045 * k / (1.0 - k) + 0.8 / unit();
}
fn cover(d: f32, pen: f32) -> f32 { return 1.0 - smoothstep(-pen, pen, d); }

// ---- the figures ------------------------------------------------------------------------------------

// One mudskipper seen from above, head up its own +y, about one unit long: the broad head with its eyes
// set on top, the pectoral fins it props itself on, the body tapering to the round tail, and its dorsal fins
// (the figure's one moving part, on a rod of its own) fanned out when raised. Rows of punched holes for the
// blue spots along its flanks. Returns the shape's distance (negative inside, holes cut out).
fn fish_shape(q0: vec2<f32>, coil: f32, fin: f32, gape: f32, bend: f32, walk: f32, pen: f32, lace: f32) -> f32 {
  var q = q0;
  // coiled to spring: the body bent sideways into a C, the tail swung round
  let b = bend * coil * 1.3;
  q.x = q.x - b * sq(min(q.y - 0.18, 0.0)) * 1.3;
  let y = q.y;
  // body: deep at the shoulders, a long taper to the tail
  let w = mix(0.028, 0.1, smoothstep(-0.46, 0.14, y));
  var d = max(abs(q.x) - w, max(-0.46 - y, y - 0.26));
  // the blunt head, the jaw dropping open a little when he gapes
  d = min(d, sd_ellipse(q - vec2<f32>(0.0, 0.25), vec2<f32>(0.115, 0.125 + 0.025 * gape)));
  // the eyes, close together on top of the head and standing proud of it, a frog's
  let ex = vec2<f32>(abs(q.x), q.y);
  d = min(d, length(ex - vec2<f32>(0.058, 0.33)) - 0.058);
  // the pectoral fins he props himself on and crutches along with: a muscled stalk, a paddle
  let pa = 0.55 + 0.3 * sin(walk) * sign(q.x);
  let pq = rot(ex - vec2<f32>(0.1, 0.15), pa);
  d = min(d, min(sd_ellipse(pq - vec2<f32>(0.06, 0.0), vec2<f32>(0.075, 0.05)), sd_ellipse(pq, vec2<f32>(0.05, 0.028))));
  // pelvic fins under him
  d = min(d, sd_ellipse(rot(ex - vec2<f32>(0.075, 0.03), 0.9), vec2<f32>(0.045, 0.022)));
  // the tail fin: a rounded fan with its rays
  let tq = q - vec2<f32>(0.0, -0.5);
  d = min(d, sd_ellipse(tq, vec2<f32>(0.065, 0.085)));
  // the dorsal fins, fanned out either side when raised: the spined first and the long second
  let f = clamp(fin, 0.0, 1.0);
  if (f > 0.05) {
    // the first: a rounded fan of spines from the shoulder, its tips scalloped between them
    let fq = ex - vec2<f32>(0.035, 0.1);
    let r = length(fq);
    let a = atan2(fq.y, fq.x);
    let spread = 0.4 + 0.9 * f;
    let ang = abs(a - 0.15) - spread;
    let edge = r - (0.05 + 0.15 * f) * (1.0 - 0.12 * abs(sin(a * 8.0)));
    d = min(d, max(edge, ang * r));
    // the second: long and low, down the back
    let lo = ex - vec2<f32>(0.04, -0.16);
    d = min(d, max(abs(lo.y) - 0.15, lo.x - 0.012 - 0.055 * f * (1.0 - sq(lo.y / 0.15))));
  }
  // ---- the punching: holes to let the light through, lost when the shadow is soft --------------------
  var holes = 1e3;
  // the eyes' pupils
  holes = min(holes, length(ex - vec2<f32>(0.06, 0.34)) - 0.026);
  holes = max(holes, -(length(ex - vec2<f32>(0.066, 0.35)) - 0.009));
  // the blue spots: two rows down each flank
  if (y > -0.34 && y < 0.2) {
    let cy = (fract((y + 0.34) / 0.065) - 0.5) * 0.065;
    let row = min(abs(abs(q.x) - 0.03), abs(abs(q.x) - 0.07 * (0.5 + 0.5 * smoothstep(-0.34, 0.1, y))));
    holes = min(holes, length(vec2<f32>(row, cy)) - 0.012);
  }
  // a line of fine holes round the head, and the gill slit
  holes = min(holes, abs(sd_ellipse(q - vec2<f32>(0.0, 0.23), vec2<f32>(0.085, 0.09))) - 0.005);
  // rays in the fins: slits
  if (f > 0.05) {
    let fq = ex - vec2<f32>(0.035, 0.1);
    let a = atan2(fq.y, fq.x);
    let ray = abs(fract(a * 8.0 / 6.2832 + 0.5) - 0.5) * length(fq) * 0.78;
    holes = min(holes, max(ray - 0.0035, max(0.035 - length(fq), length(fq) - 0.04 - 0.11 * f)));
  }
  let tr = atan2(tq.y, tq.x);
  holes = min(holes, max(abs(fract(tr * 7.0 / 6.2832) - 0.5) * length(tq) * 0.6 - 0.004, max(0.02 - length(tq), length(tq) - 0.075)));
  // (holes smaller than the soft edge close up: a lifted figure's shadow loses its lace)
  let h = holes + max(0.0, pen - 0.012) * 0.9 + (1.0 - lace) * 1e3;
  return max(d, -h);
}

// The stand-off just decided (1 the instant, easing off), and whether fish `i` lost it.
fn standoff() -> f32 { return clamp(u.v[16].w, 0.0, 1.0); }
fn lost(i: i32) -> f32 { return select(1.0, 0.0, i32(u.v[17].z) == i); }
// How far fish `i` is into the match winner's dance (0 for the other).
fn parade(i: i32) -> f32 { return select(0.0, clamp(u.v[16].x, 0.0, 1.0), i32(u.v[16].y) == i); }

// Fish `i`'s shadow (0..1), and a margin just round it: the stand-off's winner stands clear of what is
// behind him, so his figure reads whole on top of the lower one's.
fn fish(px: vec2<f32>, i: i32) -> vec2<f32> {
  let a = u.v[6 + 2 * i];
  let b = u.v[7 + 2 * i];
  let z = a.z;
  let side = select(1.0, -1.0, i == 0); // the way to his own edge, in s
  let p = at_lift(px, z);
  // the match's winner, held up at the middle: brought forward big, and danced on his rod
  let pr = parade(i);
  // smaller as he goes down his burrow
  let len = 0.4 * (1.0 - 0.75 * b.w) * (1.0 + 1.3 * pr);
  let dance = pr * (0.2 * sin(u.v[17].x * 2.6) + 0.06 * sin(u.v[17].x * 6.1));
  // his own frame: facing the wall, away from his own edge; knocked askew when he is shoved back
  // (knocked askew at once, and righting himself as he is brought back)
  let q = rot(vec2<f32>(p.x - a.y, p.y - a.x) * (-side) / len, 0.7 * smoothstep(0.0, 0.4, b.z) + dance);
  // pressed to the cloth by the dalang (the stand-off's winner, the match's), his edge comes sharp
  let press = clamp(u.v[15][2 + i], 0.0, 1.0);
  let pen = penumbra(z) * (1.0 - 0.85 * press) / len;
  // (outside his reach, nothing to work out)
  if (length(q) > 1.3) { return vec2<f32>(0.0); }
  let walk = u.v[0].z * 3.0 + f32(i) * 1.7;
  let bend = select(1.0, -1.0, i == 1) * u.v[17].y;
  let d = fish_shape(q, a.w, b.x, b.y, bend, walk, pen, 1.0);
  let keep = 1.0 - 0.85 * smoothstep(0.75, 1.0, b.w);
  let margin = 0.035 / len;
  return vec2<f32>(cover(d, pen), cover(d - margin, pen * 0.5 + 0.004 / len)) * keep;
}

// While he is up, his shadow on the mud where he left it: a plain piece pressed to the cloth, sharp, and
// smaller the higher he goes, beside the big soft figure held up toward the lamp. The gap between the two is
// his height, as the dalang shows near and far.
fn mud_shadow(px: vec2<f32>, i: i32) -> f32 {
  let g = u.v[13 + i];
  let z = g.z;
  if (z < 0.015) { return 0.0; }
  let side = select(1.0, -1.0, i == 0);
  let p = at_lift(px, 0.0);
  let len = 0.4 * (1.0 - 0.45 * clamp(z, 0.0, 1.0));
  let q = vec2<f32>(p.x - g.y, p.y - g.x) * (-side) / len;
  if (length(q) > 1.1) { return 0.0; }
  let pen = penumbra(0.0) / len;
  let d = fish_shape(q, 0.0, 0.35, 0.0, 0.0, 0.0, pen, 0.0);
  // (the stand-off's loser is thrown clear: his piece on the mud goes faint, out of the winner's way)
  let gone = 1.0 - 0.8 * standoff() * lost(i);
  return cover(d, pen) * 0.92 * smoothstep(0.015, 0.1, z) * gone;
}

// Before a round, under each fish no one is holding yet: a ring of cut dashes pressed to the cloth that
// tightens as a coil does and springs open, again and again. Your side: hold here.
fn cues(px: vec2<f32>) -> f32 {
  let p = at_lift(px, 0.0);
  let t = u.v[17].x;
  var c = 0.0;
  for (var i = 0; i < 2; i = i + 1) {
    let w = u.v[12][i];
    if (w < 0.01) { continue; }
    let g = u.v[13 + i];
    let side = select(1.0, -1.0, i == 0);
    let q = (p - vec2<f32>(g.y, g.x)) * (-side);
    let ph = fract(t / 1.6 + f32(i) * 0.5);
    // drawn in over most of the beat, let go at its end
    let tight = smoothstep(0.0, 0.75, ph) * (1.0 - smoothstep(0.82, 1.0, ph));
    let r = 0.3 - 0.08 * tight;
    let rr = length(q);
    let a = atan2(q.y, q.x) + 1.2 * tight;
    let ring = abs(rr - r) - 0.008;
    let dash = 0.022 - abs(fract(a * 14.0 / 6.2832) - 0.5) * rr * 0.449;
    c = max(c, cover(max(ring, dash), penumbra(0.0)) * w * 0.85);
  }
  return c;
}

// The score: each player's cut leaves on his own patch behind his burrow, one for each round of the match.
// One still to win is only its outline pressed to the cloth; one won is a whole leaf, punched, and comes in
// from the lamp (big and soft) to press flat (sharp) the moment it is won.
fn marks(px: vec2<f32>) -> f32 {
  let n = i32(u.v[11].x);
  var c = 0.0;
  for (var i = 0; i < 2; i = i + 1) {
    let side = select(1.0, -1.0, i == 0);
    let won = i32(u.v[10][2 * i]);
    let age = u.v[10][2 * i + 1];
    for (var k = 0; k < 3; k = k + 1) {
      if (k >= n) { break; }
      let fresh = k == won - 1;
      let z = select(0.0, 1.0 - smoothstep(0.0, 0.7, age), fresh);
      let p = at_lift(px, z);
      // the match won, the winner's leaves come off his patch and stand round him, big
      let pr = parade(i);
      let home = vec2<f32>(-side * (-0.27 + 0.115 * f32(k)), side * 0.86);
      let ca = 0.62 * (f32(k) - 1.0);
      let crown = vec2<f32>(sin(ca) * 0.5, -side * (cos(ca) * 0.6 - 0.04));
      let at = mix(home, crown, smoothstep(0.0, 1.0, pr));
      let grow = 1.0 + 1.2 * pr;
      let q = rot((p - at) * (-side) / grow, -ca * pr);
      if (length(q) > 0.12) { continue; }
      let l = vec2<f32>(abs(q.x), abs(q.y));
      let d = length(l + vec2<f32>(0.026, 0.0)) - 0.066;
      let pen = penumbra(z) / grow;
      var m = 0.0;
      if (k < won) {
        // a whole leaf: its stem cut through, three holes punched each side
        var holes = max(abs(q.x) - 0.004, l.y - 0.04);
        let hy = (fract(l.y / 0.026) - 0.5) * 0.026;
        holes = min(holes, max(length(vec2<f32>(l.x - 0.016, hy)) - 0.0055, l.y - 0.045));
        let h = holes + max(0.0, pen - 0.006);
        m = cover(max(d, -h), pen);
      } else {
        m = cover(abs(d + 0.006) - 0.0045, pen) * 0.8;
      }
      c = max(c, m);
    }
  }
  return c;
}

// A duel point at lift z, as the screen pixel its shadow falls on (the inverse of `at_lift`).
fn to_screen(p: vec2<f32>, z: f32) -> vec2<f32> {
  let k = 1.0 - 0.3 * clamp(z, 0.0, 1.0);
  let q = center() + (across() * p.x + axis() * p.y) * unit();
  return lamp() + (q - lamp()) / k;
}

// The rod each fish is held by, from the dalang's hand at the player's own edge to the fish's piece on the
// mud; while he is up, it goes on from that sharp piece up to his lifted figure, softening as it rises, so
// the two read as one fish raised.
fn rods(px: vec2<f32>) -> f32 {
  var c = 0.0;
  for (var i = 0; i < 2; i = i + 1) {
    let a = u.v[6 + 2 * i];
    let b = u.v[7 + 2 * i];
    let g = u.v[13 + i];
    let side = select(1.0, -1.0, i == 0);
    // the rod slants back from the cloth toward the dalang's hand, below the cloth on the player's own
    // side: its shadow runs a short way straight back from the fish and fades out before his hand, so it
    // never reaches across into the other half
    let p = at_lift(px, 0.18);
    let foot = vec2<f32>(g.y, g.x + side * 0.05);
    let hand = foot + vec2<f32>(-side * 0.05, side * 0.42);
    let pa = p - foot;
    let ba = hand - foot;
    let along = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
    let d = length(pa - ba * along) - 0.006 * (1.0 - 0.5 * along);
    let keep = (1.0 - b.w) * (1.0 - smoothstep(0.35, 1.0, along)) * (1.0 - parade(i));
    c = max(c, cover(d, mix(penumbra(0.0), penumbra(0.3), along)) * 0.9 * keep);
    // up to the lifted figure
    if (a.z > 0.02) {
      let m = to_screen(vec2<f32>(g.y, g.x), 0.0);
      let f = to_screen(vec2<f32>(a.y, a.x + side * 0.04), a.z);
      let pa = px - m;
      let ba = f - m;
      let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
      let dd = length(pa - ba * h) / unit() - 0.005;
      let pen = mix(penumbra(0.0), penumbra(a.z) * 0.6, h);
      c = max(c, cover(dd, pen) * 0.85 * (1.0 - b.w) * (1.0 - parade(i)) * smoothstep(0.02, 0.12, a.z));
    }
  }
  return c;
}

// How wet each fish still is: three drops cut beside him on the mud, on his left, following him. A full
// drop is solid; as a leap dries him the front one shrinks inside its outline, then the next; resting on
// the wet mud fills them again.
fn drops(px: vec2<f32>) -> f32 {
  let p = at_lift(px, 0.0);
  var c = 0.0;
  for (var i = 0; i < 2; i = i + 1) {
    let g = u.v[13 + i];
    let b = u.v[7 + 2 * i];
    let side = select(1.0, -1.0, i == 0);
    let wet = clamp(u.v[15][i], 0.0, 1.0);
    // (beside his hind half, back from the wall)
    let base = vec2<f32>(g.y + side * 0.15, g.x + side * 0.11);
    let q0 = (p - base) * (-side);
    if (length(q0) > 0.2) { continue; }
    for (var k = 0; k < 3; k = k + 1) {
      // k 0 the hindmost, the last to go
      let q = q0 - vec2<f32>(0.0, -0.075 + 0.075 * f32(k));
      let full = clamp(wet * 3.0 - f32(k), 0.0, 1.0);
      // a drop: a round foot drawn up to a point toward the wall
      let r = 0.021;
      let foot = length(q + vec2<f32>(0.0, 0.006)) - r;
      let tip = max(abs(q.x) - r * (1.0 - smoothstep(-0.006, 0.034, q.y)), max(q.y - 0.034, -q.y - 0.006));
      let d = min(foot, tip);
      let ring = abs(d + 0.0035) - 0.0035;
      // the fill shrinks toward the drop's foot
      let fill = length(q + vec2<f32>(0.0, 0.006)) - r * full * 0.9;
      let m = max(cover(ring, penumbra(0.0)), select(0.0, cover(min(fill, d), penumbra(0.0)), full > 0.02));
      c = max(c, m * (1.0 - b.w));
    }
  }
  return c;
}

// The mud walls: the shared one between the two pans, the pans' sides, and the edges of the neighbours'
// pans beyond (mudskippers on the flat wall their territories into a mosaic of polygons). Cut as one long
// pressed piece: a sharp shadow with a row of punched holes along it.
fn walls(px: vec2<f32>) -> f32 {
  let p = at_lift(px, 0.0);
  let wall = u.v[3].x;
  let pen = penumbra(0.0);
  let wob = 0.012 * sin(p.x * 11.0 + 1.3) + 0.006 * sin(p.x * 27.0);
  var d = abs(p.y - wall - wob) - 0.016;
  // the pans' sides, from the shared wall's ends back past each burrow
  for (var k = 0; k < 2; k = k + 1) {
    let sx = select(-1.0, 1.0, k == 1);
    for (var j = 0; j < 2; j = j + 1) {
      let ss = select(-1.0, 1.0, j == 1);
      let aw = u.v[1].w;
      let a = vec2<f32>(sx * aw * 0.7, wall);
      let m = vec2<f32>(sx * aw * 0.92, wall + ss * 0.48);
      let e = vec2<f32>(sx * aw * 0.66, ss * 1.15);
      d = min(d, min(sd_seg(p, a, m), sd_seg(p, m, e)) - 0.014);
      // the neighbours' walls, going off the cloth's sides
      d = min(d, sd_seg(p, m, vec2<f32>(sx * aw * 1.6, wall + ss * 0.62)) - 0.013);
    }
  }
  // the shared wall's row of holes
  let hx = (fract(p.x / 0.055) - 0.5) * 0.055;
  let holes = length(vec2<f32>(hx, p.y - wall - wob)) - 0.006;
  return cover(max(d, -holes), pen);
}

// Each burrow: the mud ring of its mouth, with punched holes round it.
fn burrows(px: vec2<f32>) -> f32 {
  let p = at_lift(px, 0.0);
  var c = 0.0;
  for (var i = 0; i < 2; i = i + 1) {
    let side = select(1.0, -1.0, i == 0);
    let q = p - vec2<f32>(side * 0.22, side * 0.62);
    let r = length(q);
    let a = atan2(q.y, q.x);
    let ring = abs(r - 0.062 - 0.006 * sin(a * 11.0)) - 0.022;
    let holes = length(vec2<f32>((fract(a * 12.0 / 6.2832) - 0.5) * r * 0.52, r - 0.062)) - 0.007;
    let mouth = r - 0.034;
    c = max(c, cover(min(max(ring, -holes), mouth), penumbra(0.0)));
  }
  return c;
}

// The tide: a long cut piece with a scalloped edge and curls of wave punched in it, slid in from both
// sides of the flat until they meet; held a little off the cloth, so softer than the mud.
fn tide(px: vec2<f32>) -> f32 {
  let f = u.v[3].y;
  if (f < 0.002) { return 0.0; }
  let z = 0.1;
  let p = at_lift(px, z);
  let t = u.v[17].x;
  let reach = u.v[1].w * 1.05;
  let front = reach * (1.0 - f) + 0.02;
  let edge = front + 0.035 * sin(p.y * 13.0 + t * 1.6) + 0.015 * sin(p.y * 31.0 - t * 2.3);
  let d = edge - abs(p.x);
  // the swell cut as rows of crests running along the front, broken into dashes, drifting in with it
  let ax = abs(p.x) + t * 0.015;
  let row = floor(ax / 0.065);
  let wy = (fract((ax + 0.012 * sin(p.y * 24.0 + row * 1.7 + t)) / 0.065) - 0.5) * 0.065;
  let dash = sin(p.y * 7.0 + row * 2.3 + t * 0.4);
  let curl = max(abs(wy) - 0.0055, -dash - 0.2);
  let pen = penumbra(z);
  return cover(max(d, -curl), pen) * 0.8;
}

// The pohon beringin, the tree of life that opens and closes the play: a leaf pointed at both ends so it
// stands the right way for both, its branches cut out of it. Brought to the middle between rounds; at the
// count it is drawn back toward the lamp a beat at a time, and goes.
fn beringin(px: vec2<f32>) -> f32 {
  let b = u.v[4];
  if (b.z < 0.01) { return 0.0; }
  let z = b.y;
  let p0 = at_lift(px, z);
  let p = rot(p0 - vec2<f32>(0.0, b.x), b.w);
  let pen = penumbra(z);
  // the leaf: two arcs meeting in points
  let l = vec2<f32>(abs(p.x), abs(p.y));
  let d = length(l - vec2<f32>(-0.42, 0.0)) - 0.7;
  if (d > 0.1) { return 0.0; }
  // the trunk, and the branches curling out of it either side, cut through; leaves punched among them
  var holes = abs(p.x) - 0.011 + step(0.56, l.y) * 1e3;
  for (var k = 0; k < 5; k = k + 1) {
    let y0 = 0.06 + f32(k) * 0.1;
    let rr = 0.075 - 0.009 * f32(k);
    let c = vec2<f32>(rr + 0.01, y0);
    let arc = abs(length(l - c) - rr) - 0.008;
    // a curl: the lower half of the circle, from the trunk out and round
    holes = min(holes, max(arc, l.y - y0 - 0.25 * rr));
    holes = min(holes, length(l - c) - 0.018);
  }
  let lv = vec2<f32>((fract(l.x / 0.05) - 0.5) * 0.05, (fract(l.y / 0.06) - 0.5) * 0.06);
  holes = min(holes, max(length(lv) - 0.006, max(d + 0.06, 0.2 - l.x)));
  // a border of punched holes
  let ang = atan2(l.y, l.x + 0.42);
  holes = min(holes, length(vec2<f32>(d + 0.035, (fract(ang * 40.0) - 0.5) * 0.02)) - 0.008);
  let h = holes + max(0.0, pen - 0.01);
  return cover(max(d, -h), pen) * b.z;
}

// ---- the light ---------------------------------------------------------------------------------------

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let size = u.v[0].xy;
  let px = i.uv * size;
  let ppp = max(u.v[0].w, 1.0);
  // the lamp: brightest at its foot, falling off as the cloth turns away from it and recedes
  let r = length(px - lamp()) / (unit() * 1.15);
  let flick = u.v[3].z;
  var light = flick / pow(1.0 + r * r, 1.6);
  // the cloth's weave, very fine
  let wv = px / ppp;
  light = light * (0.97 + 0.03 * sin(wv.x * 2.6) * sin(wv.y * 2.6) + 0.025 * (noise2(wv * 0.35) - 0.5));
  // the figures
  var shade = 0.0;
  shade = max(shade, walls(px));
  shade = max(shade, burrows(px));
  shade = max(shade, tide(px));
  shade = max(shade, marks(px));
  shade = max(shade, cues(px));
  // the stand-off's winner on top: what is behind him (the lower fish, the rods, the pieces on the mud)
  // stands back from his edge, and he alone is whole there
  let f0 = fish(px, 0);
  let f1 = fish(px, 1);
  let w = i32(u.v[17].z);
  let won = select(f0, f1, w == 1);
  let lower = select(f1.x, f0.x, w == 1);
  let clear = 1.0 - smoothstep(0.0, 0.3, standoff()) * won.y;
  var behind = max(rods(px), drops(px));
  behind = max(behind, max(mud_shadow(px, 0), mud_shadow(px, 1)));
  behind = max(behind, lower);
  shade = max(shade, behind * clamp(clear, 0.0, 1.0));
  shade = max(shade, won.x);
  shade = max(shade, beringin(px));
  let warm = vec3<f32>(1.0, 0.8, 0.5);
  let hot = vec3<f32>(1.0, 0.93, 0.74);
  let cloth = mix(warm, hot, clamp(light - 0.6, 0.0, 1.0)) * light;
  // a shadow is never quite black: the cloth carries light sideways
  let dark = cloth * 0.07 + vec3<f32>(0.035, 0.018, 0.01);
  var col = mix(cloth, dark, shade);
  // the panggung's frame round the cloth: its wood in the dark
  let be = u.v[5].z;
  let bs = u.v[5].w;
  let ax = abs(axis());
  let inset_x = mix(be, bs, ax.y);
  let inset_y = mix(be, bs, ax.x);
  let o = max(vec2<f32>(inset_x, inset_y) - px, px - (size - vec2<f32>(inset_x, inset_y)));
  let frame = smoothstep(-1.5 * ppp, 1.5 * ppp, max(o.x, o.y));
  let wood = vec3<f32>(0.075, 0.045, 0.028) * (0.8 + 0.4 * noise2(vec2<f32>(wv.x * 0.04, wv.y * 0.6)));
  col = mix(col, wood, frame);
  return vec4<f32>(col, 1.0);
}
