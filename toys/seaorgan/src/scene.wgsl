// The Sea Organ's picture as Zagreb Film made one: a background painted once in gouache (the sky, the town,
// the marble steps) and over it the cels, flat opaque colour with no outline (the water and its swells, the
// foam, the ferry), each changed only when the animator made a new drawing. The field holds the drawing:
// row 0 the seven sections (level, foam, how much they sound, chord), row 1 and 2 the swells, row 3 the
// fingers' swells and the ferry. p0 = (drawing, still, untuned, aspect).

const Y_TOWN: f32 = 0.30;
const Y_WATER: f32 = 0.55;
const Y_FLOOR: f32 = 0.69;
const LEVEL: f32 = 0.035;

fn sq(x: f32) -> f32 { return x * x; }

fn box(q: vec2<f32>, lo: vec2<f32>, hi: vec2<f32>) -> bool {
  return q.x >= lo.x && q.x <= hi.x && q.y >= lo.y && q.y <= hi.y;
}

// the gouache: a brush's drag and the paper's tooth, the same in every frame (the background is one painting)
fn gouache(px: vec2<f32>) -> f32 {
  let drag = noise2(vec2<f32>(px.x / 90.0, px.y / 14.0)) - 0.5;
  let tooth = noise2(px / 3.5) - 0.5;
  return 1.0 + 0.05 * drag + 0.035 * tooth;
}

// a painted edge: not ruled, the brush wanders a little
fn wobble(x: f32, seed: f32) -> f32 {
  return (noise2(vec2<f32>(x * 40.0, seed)) - 0.5) * 0.004;
}

fn sky(q: vec2<f32>) -> vec3<f32> {
  // to the east at sunset: the Earth's shadow, deep blue, rising under the pink band above it
  let belt = 0.205 + wobble(q.x, 1.0);
  let shadow = 0.255 + wobble(q.x, 2.0);
  var c = vec3<f32>(0.25, 0.23, 0.42);
  if (q.y > 0.11 + wobble(q.x, 3.0)) { c = vec3<f32>(0.42, 0.36, 0.58); }
  if (q.y > belt) { c = vec3<f32>(0.86, 0.6, 0.62); }
  if (q.y > shadow) { c = vec3<f32>(0.5, 0.47, 0.66); }
  // the moon rising, full
  let a = u.p0.w;
  let m = vec2<f32>((q.x - 0.78) * a, q.y - 0.165);
  if (length(m) < 0.03) { c = vec3<f32>(0.97, 0.92, 0.8); }
  return c;
}

// the town on the shore, lit by the sun low behind you: flat facades, the cathedral's bell tower and the
// round church of St Donatus, pines; drawn as geometry, the Zagreb way
fn town(q: vec2<f32>, c0: vec3<f32>) -> vec3<f32> {
  var c = c0;
  let lit = vec3<f32>(0.93, 0.71, 0.55);
  let lit2 = vec3<f32>(0.86, 0.6, 0.52);
  let shade = vec3<f32>(0.6, 0.42, 0.5);
  let dark = vec3<f32>(0.3, 0.22, 0.32);
  let x = q.x;
  // houses: a row of blocks of a few heights
  let cell = floor(x * 11.0);
  let h = 0.035 + 0.03 * hash2(vec2<f32>(cell, 4.0));
  if (q.y > Y_TOWN - h) {
    c = select(lit, lit2, hash2(vec2<f32>(cell, 9.0)) > 0.5);
    let wx = fract(x * 11.0 * 4.0);
    let wy = fract((Y_TOWN - q.y) * 90.0);
    if (wx > 0.4 && wx < 0.65 && wy > 0.45 && wy < 0.8 && q.y < Y_TOWN - 0.008) { c = dark; }
    // its roof: a flat band of shade
    if (q.y < Y_TOWN - h + 0.005) { c = shade; }
  }
  // St Donatus: a drum and a low cone
  let dx = abs(x - 0.4);
  let a0 = u.p0.w;
  if (dx < 0.075 && q.y > Y_TOWN - 0.1) { c = lit; if (x > 0.44) { c = lit2; } }
  // its dome, round on the drum, and the lantern's little drum on top
  let dome = vec2<f32>(dx * a0, (q.y - (Y_TOWN - 0.1)) * 1.0);
  if (length(dome) < 0.075 * a0 && q.y <= Y_TOWN - 0.1) { c = shade; }
  if (dx < 0.018 && q.y > Y_TOWN - 0.1 - 0.075 * a0 - 0.018 && q.y <= Y_TOWN - 0.1 - 0.075 * a0 + 0.004) { c = lit2; }
  if (dx < 0.012 && q.y > Y_TOWN - 0.07 && q.y < Y_TOWN - 0.03) { c = dark; }
  if (abs(dx - 0.05) < 0.007 && q.y > Y_TOWN - 0.085 && q.y < Y_TOWN - 0.06) { c = dark; }
  // the bell tower: four storeys, each with its arches, and a pyramid
  let tx = abs(x - 0.68);
  if (tx < 0.034 && q.y > Y_TOWN - 0.2) {
    c = select(lit, lit2, x > 0.69);
    let st = fract((Y_TOWN - q.y) / 0.04);
    if (abs(tx - 0.014) < 0.006 && st > 0.35 && st < 0.8) { c = dark; }
    if (st < 0.08) { c = shade; }
  }
  if (tx < 0.034 - (Y_TOWN - 0.2 - q.y) * 0.75 && q.y > Y_TOWN - 0.245 && q.y <= Y_TOWN - 0.2) { c = shade; }
  // pines: a dark disc on a stick
  for (var i = 0; i < 3; i = i + 1) {
    let px = array<f32, 3>(0.12, 0.86, 0.55)[i];
    let ph = array<f32, 3>(0.085, 0.075, 0.06)[i];
    let a = u.p0.w;
    let d = vec2<f32>((x - px) * a, (q.y - (Y_TOWN - ph)) * 1.6);
    if (length(d) < 0.03) { c = vec3<f32>(0.24, 0.3, 0.3); }
    if (abs(x - px) * a < 0.004 && q.y > Y_TOWN - ph) { c = vec3<f32>(0.3, 0.22, 0.25); }
  }
  // the promenade's edge
  if (q.y > Y_TOWN - 0.012) { c = vec3<f32>(0.9, 0.8, 0.72); }
  return c;
}

// the marble steps: seven flights, two steps in the north-west one to eight in the south-east
fn steps(q: vec2<f32>) -> vec3<f32> {
  let xs = q.x * 7.0;
  let s = clamp(floor(xs), 0.0, 6.0);
  let n = 2.0 + s;
  let span = Y_FLOOR - Y_TOWN;
  let k = (q.y - Y_TOWN) / span * n;
  let f = fract(k);
  let warm = 1.0 - 0.06 * floor(k) / n;
  var c = vec3<f32>(0.83, 0.74, 0.74) * warm;
  // the tread's front edge catches the low sun; the riser darkens down to the next tread's shadow
  let tread = max(0.2, 0.011 * n / span);
  if (f < tread) { c = vec3<f32>(0.98, 0.9, 0.84); }
  if (f > 0.82) { c = c * 0.9; }
  // the seam between flights
  if (abs(fract(xs) - 0.5) > 0.49) { c = c * 0.82; }
  // the 35 openings in the top step's face, five a flight
  let top = Y_TOWN + span / n * tread + 0.006;
  let fx = fract(xs) * 5.0;
  let j = fract(fx);
  if (q.y > top && q.y < top + 0.013 && j > 0.25 && j < 0.75) {
    let cell = fld(vec2<f32>(s + 0.5, 0.5));
    let glow = clamp(cell.z, 0.0, 1.0);
    let tint = select(vec3<f32>(0.95, 0.66, 0.3), vec3<f32>(0.45, 0.8, 0.82), cell.w > 0.5);
    c = mix(vec3<f32>(0.22, 0.17, 0.24), tint, glow * 0.85);
  }
  return c;
}

// the sea's flat colours: three bands deeper toward you
fn water_colour(y: f32) -> vec3<f32> {
  if (y < Y_WATER + 0.05) { return vec3<f32>(0.24, 0.52, 0.6); }
  if (y < Y_WATER + 0.17) { return vec3<f32>(0.18, 0.43, 0.55); }
  return vec3<f32>(0.14, 0.35, 0.5);
}

// how far out (0 the steps, 1 the bottom) a height on the screen is
fn d_of(y: f32) -> f32 {
  return pow(max(y - Y_WATER, 0.0) / (1.0 - Y_WATER), 1.25);
}

// the swells: a darker band behind a pale crest with teeth, as a cel painter cut a wave
fn swells(q: vec2<f32>, c0: vec3<f32>, d: f32) -> vec3<f32> {
  var c = c0;
  let xs = q.x * 7.0;
  for (var i = 0; i < 24; i = i + 1) {
    let a = fld(vec2<f32>(f32(i) + 0.5, 1.5));
    if (a.z < 0.005) { continue; }
    let b = fld(vec2<f32>(f32(i) + 0.5, 2.5));
    let dc = a.x + (a.y - a.x) * xs / 7.0;
    let along = abs(xs - b.x) / max(b.y, 0.1);
    let reach = select(exp(-(along - 1.0) * 4.0), 1.0, along <= 1.0);
    let amp = a.z * reach;
    if (amp < 0.04 || dc < 0.012) { continue; }
    // nearer, bigger: the band's depth grows toward you
    let th = (0.02 + 0.05 * amp) * (0.5 + 0.8 * dc);
    let teeth = abs(fract(xs * 3.0 + f32(i) * 0.37) - 0.5) * 0.012 * (0.5 + dc);
    if (d > dc - teeth && d < dc + th) {
      c = c * 0.78;
      if (d < dc + 0.006 + 0.01 * dc) {
        c = select(vec3<f32>(0.62, 0.8, 0.82), vec3<f32>(0.9, 0.93, 0.9), b.z > 0.5);
      }
    }
  }
  return c;
}

// a finger's swell: the water heaped where it touches, and a lighter path up to the steps
fn pushes(q: vec2<f32>, c0: vec3<f32>, d: f32) -> vec3<f32> {
  var c = c0;
  let xs = q.x * 7.0;
  for (var i = 0; i < 10; i = i + 1) {
    let p = fld(vec2<f32>(f32(i) + 0.5, 3.5));
    if (p.z < 0.01) { continue; }
    let dx = abs(xs - p.x);
    let lift = min(p.z, 1.6);
    // the swell raised under the finger: crests like the sea's, the nearest a flight and more wide, two
    // shorter ones running in ahead of it to the steps
    for (var k = 0; k < 3; k = k + 1) {
      let fk = f32(k);
      let dk = p.y - fk * (0.045 + 0.03 * p.y);
      if (dk < 0.0) { break; }
      let half = (0.9 + 0.25 * lift) * (1.0 - 0.25 * fk);
      if (dx < half) {
        let end = sqrt(max(1.0 - sq(max(dx - half * 0.6, 0.0) / (half * 0.4)), 0.0));
        let th = (0.012 + 0.022 * lift) * end * (0.6 + 0.8 * dk) * (1.0 - 0.3 * fk);
        let teeth = abs(fract(xs * 3.0 + 0.2 + fk * 0.3) - 0.5) * 0.014 * (0.5 + dk) * end;
        if (d > dk - teeth && d < dk + th) {
          c = c * 0.62;
          if (d < dk + 0.006 + 0.01 * dk) { c = vec3<f32>(0.93, 0.95, 0.9); }
        }
      }
    }
  }
  return c;
}

fn ferry(q: vec2<f32>, c0: vec3<f32>) -> vec3<f32> {
  let f = fld(vec2<f32>(12.5, 3.5));
  if (f.x < -0.5) { return c0; }
  var c = c0;
  let a = u.p0.w;
  let len = 0.75 / max(a, 0.3) * 0.6;
  let x0 = mix(-len, 1.0, f.x);
  let bx = (q.x - x0) / len;
  if (bx < 0.0 || bx > 1.0) { return c; }
  let back = select(bx, 1.0 - bx, f.y < 0.0);
  // the hull: white, its bow raked, a blue band at the water
  let deck = 0.905 + 0.02 * back;
  if (q.y > deck) {
    c = vec3<f32>(0.95, 0.93, 0.88);
    if (q.y > 0.955) { c = vec3<f32>(0.16, 0.25, 0.48); }
    let w = fract(bx * 26.0);
    if (q.y > deck + 0.012 && q.y < deck + 0.022 && w > 0.3 && w < 0.7 && back > 0.15) { c = vec3<f32>(0.3, 0.35, 0.45); }
  }
  // the superstructure, then the funnel
  if (back > 0.3 && back < 0.8 && q.y > 0.875 && q.y <= deck) { c = vec3<f32>(0.98, 0.96, 0.92); }
  if (back > 0.5 && back < 0.58 && q.y > 0.85 && q.y <= 0.875) { c = vec3<f32>(0.2, 0.3, 0.55); }
  return c;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let q = px / u.size;
  let drawing = u.p0.x;
  var c: vec3<f32>;
  if (q.y < Y_TOWN) {
    c = town(q, sky(q));
  } else {
    c = steps(q);
  }
  c = c * gouache(px);
  // the cels over the background: the water, its level at each flight drawn anew each drawing
  let s = clamp(floor(q.x * 7.0), 0.0, 6.0);
  let sec = fld(vec2<f32>(s + 0.5, 0.5));
  // the water is one surface: its drawn heights at the flights' middles, joined straight between them
  let xm = clamp(q.x * 7.0 - 0.5, 0.0, 6.0);
  let s0 = floor(xm);
  let l0 = fld(vec2<f32>(s0 + 0.5, 0.5)).x;
  let l1 = fld(vec2<f32>(min(s0 + 1.0, 6.0) + 0.5, 0.5)).x;
  let line = Y_WATER - mix(l0, l1, xm - s0) * LEVEL;
  if (q.y > line) {
    let d = d_of(q.y);
    var w = water_colour(q.y);
    // the steps under the water show through it
    if (q.y < Y_FLOOR) { w = mix(c, w, 0.72); }
    // the sun's glints, two drawings that change places
    let g = vec2<f32>(floor(q.x * 22.0), floor(d * 34.0));
    if (hash2(g + vec2<f32>(fract(drawing * 0.5) * 2.0, 0.0)) > 0.94 && fract(q.x * 22.0) > 0.2 && fract(d * 34.0) < 0.22 + 0.2 * d && d > 0.1) {
      w = vec3<f32>(0.95, 0.68, 0.45);
    }
    w = swells(q, w, d);
    w = pushes(q, w, d);
    // foam where the water meets the steps
    let foam = clamp(sec.y, 0.0, 1.0);
    let zig = abs(fract(q.x * 7.0 * 6.0) - 0.5) * 0.008;
    if (q.y < line + 0.004 + 0.01 * foam + zig * foam) { w = vec3<f32>(0.95, 0.95, 0.92); }
    c = ferry(q, w);
    // a speck of dust on this drawing's cel
    let dust = hash2(floor(px / 3.0) + vec2<f32>(drawing * 1.7, 3.0));
    if (dust > 0.99985) { c = c * 0.55; }
  }
  return vec4<f32>(c, 1.0);
}
