// The hillside as John Whitney filmed *Permutations* (UCLA, 1968): "architectures of color dots that
// develop pattern while displaying a kinetic rhythm", drawn "entirely off the black-and-white monitor" of
// an IBM 2250, the colour "added by editing with an optical printer" (SOURCES.md). Each rock is a dot on
// black at its place in the lattice; its holder's throat is the colour
// the printer gives that dot's pass. While the hill is small, the dots turn on orbits in Whitney's
// harmonic progression (see `fs_main`), over the hillside out of focus. A newcomer's dot swells in; the loser's shrinks away as a ring. Close
// in, each dot opens into a rosette that turns as its lizard turns. Outcrops and shrubs are left black.
//
// cells: one texel a rock (x: shown + 4*was + 16*look + 1024*ground (1 outcrop, 2 shrub), y: heading, z: seconds since it changed
// hands, w: where the newcomer ran in from, (fx+4) + 9*(fy+4)).

struct U {
  size: vec2<f32>,      // target, pixels
  center: vec2<f32>,    // world point at the centre, cells
  scale: f32,           // pixels a cell
  time: f32,
  ppp: f32,             // pixels a point
  night: f32,
  grid: vec2<f32>,      // the hill's size, cells
  still: f32,           // 1 under Reduce Motion
  _p: f32,
  hub: vec2<f32>,       // where the dots' figure turns round, cells (fixed to the hill)
  _q: vec2<f32>,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var cells: texture_2d<f32>;
@group(0) @binding(2) var relief: texture_2d<f32>;     // r: outcrops' height, g: shrubs' (blurred masks)
@group(0) @binding(3) var lin: sampler;
fn rel(w: vec2<f32>) -> vec4<f32> { return textureSampleLevel(relief, lin, w / u.grid, 0.0); }

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn hash22(p: vec2<f32>) -> vec2<f32> { return vec2(hash2(p), hash2(p + vec2(17.3, 41.9))); }
fn wrapc(c: vec2<i32>) -> vec2<i32> {
  let g = vec2<i32>(u.grid);
  return ((c % g) + g) % g;
}

fn cell(c: vec2<i32>) -> vec4<f32> { return textureLoad(cells, wrapc(c), 0); }


// the printer's colour for each throat's pass, as the toy has always named them
fn throat(k: i32) -> vec3<f32> {
  if (k == 1) { return vec3(1.0, 0.42, 0.06); }
  if (k == 2) { return vec3(0.18, 0.45, 1.0); }
  return vec3(1.0, 0.92, 0.20);
}

// The differential motion: seconds until every orbit comes round together, and a ring's width (cells).
const ORBIT_S = 48.0;
const RING = 2.0;
// how far apart the monitor's dots stand when the hill is small on the screen (px)
const DOT_PX = 24.0;
// how bright the still exposure under them is
const LATTICE = 0.12;
// how much brighter a rock just taken shows in it, and how fast that fades (s)
const FLARE = 4.0;
const FLARE_S = 0.35;
// how long the camera's shutter stays open on each frame (s)
const SHUTTER_S = 0.08;

fn seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
  let ab = b - a;
  let h = clamp(dot(p - a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
  return length(p - a - ab * h);
}

fn ease(x: f32) -> f32 { let c = clamp(x, 0.0, 1.0); return c * c * (3.0 - 2.0 * c); }

// A phosphor spot of radius r (cells) at distance d, px pixels a cell: a hard core and a little bloom.
fn spot(d: f32, r: f32, px: f32) -> f32 {
  let rr = max(r, 0.7 / px);
  let core = smoothstep(rr + 0.8 / px, rr - 0.8 / px, d);
  return core + 0.25 * exp(-max(d - rr, 0.0) * px / 2.5) * smoothstep(0.0, 1.5, rr * px);
}

// How much of the ground round `w` throat `k` holds, softly (0..1): the still exposure, out of focus.
fn wash(w: vec2<f32>, k: i32) -> f32 {
  let ci = vec2<i32>(floor(w - 0.5));
  var held = 0.0;
  var all = 0.0;
  for (var dy = 0; dy <= 1; dy++) {
    for (var dx = 0; dx <= 1; dx++) {
      let cc = ci + vec2(dx, dy);
      let q = abs(w - (vec2<f32>(cc) + 0.5));
      let wt = (1.0 - q.x) * (1.0 - q.y);
      let cv = cell(cc);
      let packed = i32(cv.x);
      // a rock just taken flares, then settles to the still exposure: the chase's fronts glow as they move
      if (packed / 1024 == 0 && packed % 4 == k) { held += wt * (1.0 + FLARE * exp(-cv.z / FLARE_S)); }
      all += wt;
    }
  }
  return held / max(all, 1e-4);
}

// The dots of throat `k` that light world point `w`: one dot for every `si` x `si` rocks (the block's
// middle rock's lizard), each on an orbit of `orbit` cells round its home.
fn dots(w: vec2<f32>, k: i32, si: i32, orbit: f32, still: f32, t: f32, pxc: f32) -> f32 {
  let sf = f32(si);
  let ci = vec2<i32>(floor(w / sf));
  var a = 0.0;
    for (var dy = -1; dy <= 1; dy++) {
      for (var dx = -1; dx <= 1; dx++) {
        let cc = (ci + vec2(dx, dy)) * si + si / 2;
        let home = vec2<f32>((ci + vec2(dx, dy)) * si) + 0.5 * sf;
        let c = cell(cc);
        let packed = i32(c.x);
        if (packed / 1024 != 0) { continue; }
        let held = packed % 4;
        let was = (packed / 4) % 4;
        if (held != k && was != k) { continue; }
        let bf = vec2<f32>(wrapc(cc));
        // its ring, counted out from the middle of the screen, and where on its orbit that ring has got to
        // counted from the hub, the view's middle when the toy opened, then fixed to the hill (the
        // nearest way round the torus), so a pinch or a pan moves the figure with the hill and never
        // jumps a dot to another orbit
        let rel0 = home - u.hub;
        let rel = rel0 - u.grid * round(rel0 / u.grid);
        let ring = floor(length(rel) / (RING * sf));
        let rate = (6.28318 / ORBIT_S) * f32(k) * ring;
        // and where round the middle it stands: each dot's orbit passes through its home, starting there
        // heading round the middle, so a ring's dots turn as one figure round it, not as parallel rows,
        // and when every orbit comes round the dot is home again
        let th = atan2(rel.y, rel.x);
        let hub = home - vec2(cos(th), sin(th)) * orbit;
        let an = t * rate + th;
        let at = hub + vec2(cos(an), sin(an)) * orbit;
        // the shutter stays open a while, so a moving dot is filmed as its trace
        let an0 = an - min(rate * SHUTTER_S, 1.2);
        let at0 = hub + vec2(cos(an0), sin(an0)) * orbit;
        // the trace follows the orbit's curve: two chords, through the middle of the arc
        let anm = 0.5 * (an + an0);
        let atm = hub + vec2(cos(anm), sin(anm)) * orbit;
        let q = w - at;
        let d = min(seg(w, at0, atm), seg(w, atm, at));
        // the dot's light is spread along its trace: a long trace is a faint one
        let spread = 1.0 / (1.0 + length(at - at0) / (0.9 * sf));
        let since = c.z;
        // a pulse runs out across the field now and then, every dot it passes a little larger
        let beat = 0.5 + 0.5 * sin(t * 1.3 - length(bf - u.grid * 0.5) * 0.11);
        var r = (0.13 + 0.04 * beat) * max(1.0, 0.5 * sf);
        if (held == k) {
          // a newcomer swells in, past its size and back
          let g = ease(since / 0.5);
          r *= g * (1.0 + 0.35 * sin(3.14159 * clamp(since / 0.9, 0.0, 1.0)));
          if (pxc > 26.0) {
            // close in: a rosette, its six dots turned as the lizard turns
            let open = smoothstep(26.0, 40.0, pxc);
            var ro = spot(d, mix(r, r * 0.38, open), pxc);
            for (var j = 0; j < 6; j++) {
              let an = c.y + f32(j) * 1.0472;
              let sp = vec2(cos(an), sin(an)) * r * open;
              ro = max(ro, spot(length(q - sp), r * 0.24, pxc) * open);
            }
            a = max(a, ro);
          } else {
            a = max(a, spot(d, r, pxc) * mix(spread, 1.0, still));
          }
        } else if (since < 0.9) {
          // the one that lost: its dot opens into a ring and fades
          let f = ease(since / 0.9);
          let rr = 0.2 * max(1.0, 0.5 * sf) * (1.0 + 0.8 * f);
          let lost = smoothstep(1.2 / pxc, 0.0, abs(d - rr) - 0.03);
          a = max(a, lost * (1.0 - f));
        }
      }
    }
  return a;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * u.size;
  // the film runs at 24 frames a second
  let frame = floor(u.time * 24.0);
  let t = frame / 24.0;
  let pxc = u.scale;
  var col = vec3<f32>(0.0);
  // Whitney's differential motion: every dot turns on an orbit of its own, the dots of ring n out from
  // the hub (where the view opened) n times as fast as the first ring, and each colour's pass at its own
  // harmonic (orange once, blue twice, yellow three times). So figures form, twist into spirals and
  // rosettes and come apart, and every ORBIT_S seconds every dot is back where it began and the field
  // snaps into its plain lattice. Two exposures on each frame: the hillside held still and out of focus,
  // faint, which keeps the throats' own spirals; and over it the monitor's dots, one for each block of
  // rocks about DOT_PX apart, bright, on orbits wide enough to cross their neighbours'. Close in, the
  // orbits still and each rock holds its lizard.
  let still = max(smoothstep(12.0, 26.0, pxc), u.still);
  // blocks of at least two rocks until the orbits have stilled, so pinching in never drops the dots at once
  let si = max(i32(clamp(exp2(round(log2(DOT_PX / pxc))), 1.0, 8.0)), select(1, 2, still < 1.0));
  let orbit = 0.9 * f32(si) * (1.0 - still);
  // each colour is its own pass through the printer, and each pass sits a little differently
  for (var k = 1; k <= 3; k++) {
    let off = (hash22(vec2<f32>(frame, f32(k) * 7.3)) - 0.5) * 0.9;
    let w = u.center + (px + off - u.size * 0.5) / u.scale;
    let lattice = dots(w, k, 1, 0.0, still, t, pxc);
    var a = lattice;
    if (still < 1.0 && si > 1) {
      a = mix(max(LATTICE * wash(w, k), dots(w, k, si, orbit, still, t, pxc)), lattice, still);
    }
    col += throat(k) * a;
  }
  // the print's grain, on the light only: the black stays black
  let g = hash2(floor(px / 1.5) + vec2<f32>(frame * 0.37, frame * 0.11)) - 0.5;
  col *= 1.0 + g * 0.18;
  return vec4(clamp(col, vec3(0.0), vec3(1.0)), 1.0);
}
