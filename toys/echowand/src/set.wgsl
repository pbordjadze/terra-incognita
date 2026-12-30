// One exposure of the set: the built flats (`tex`), the lake in front of them (a sheet of black glass
// over the tank, its swell a few hand-moved ripples), the boat's rail in the foreground and the boatman,
// a carved and sewn puppet on a ball-jointed metal skeleton, set in a new pose for every exposure. His
// head and hands are carved wood, his jacket felt, the brush on his hat real hair, his horn turned brass.
// Each exposure the animator has touched every joint, so each part sits a hair differently (`jit`).
//
// The sound on the water: each note a train of ripples going out from the horn across the lake at the
// speed of sound, and coming back from the wall as from the wall's mirror image (the image source) 2×ZW
// behind the boat. Laid on the glass as fine silver wire bent to each front, a new bend every exposure
// (drawn, not attested: the film never showed sound).
//
// u.size: px. u.a: x the waterline (s units), y the wall's distance (m), z the seed of this exposure,
// w the lake's time (s). u.pose: the horn raised (0..1), the cheeks blown (0..1), the partial's tilt
// (-1..1), the boat's roll. u.flags: x the wall answers (1/0), y the air softens it (1/0), z Reduce Motion,
// w unused. u.notes[i]: how far the note's first sound has gone (m), how far its last (m), its strength
// (0 for none), its partial.

struct U {
  size: vec2<f32>,
  _p: vec2<f32>,
  a: vec4<f32>,
  pose: vec4<f32>,
  flags: vec4<f32>,
  notes: array<vec4<f32>, 24>,
};
@group(0) @binding(0) var<uniform> u: U;

const YH: f32 = 0.34;
const FOC: f32 = 2.0;
const HC: f32 = 12.0;
const TAU: f32 = 6.2831853;
const L: vec3<f32> = vec3<f32>(-0.5735, 0.6258, 0.5281);

fn sq(x: f32) -> f32 { return x * x; }

// a part's placement error this exposure (s units)
fn jit(part: f32) -> vec2<f32> {
  let k = u.a.z;
  let still = u.flags.z;
  return (vec2<f32>(hash2(vec2<f32>(k, part)), hash2(vec2<f32>(part, k + 3.1))) - 0.5) * 0.0026 * (1.0 - still);
}

// a rounded solid seen from the side: its coverage (antialiased by `aa`) and its normal
struct Solid { cover: f32, n: vec3<f32> };

fn round_solid(d: f32, toward: vec2<f32>, r: f32, aa: f32) -> Solid {
  var o: Solid;
  o.cover = clamp(0.5 - d / aa, 0.0, 1.0);
  let t = clamp(1.0 + d / max(r, 1e-4), 0.0, 1.0);
  let side = toward * (1.0 - t * 0.35);
  o.n = normalize(vec3<f32>(side, sqrt(max(1.0 - dot(side, side), 0.02))));
  return o;
}

fn disc(p: vec2<f32>, c: vec2<f32>, r: f32, aa: f32) -> Solid {
  let q = p - c;
  let l = length(q);
  return round_solid(l - r, q / max(l, 1e-5) * min(l / r, 1.0), r, aa);
}

fn capsule(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, r: f32, aa: f32) -> Solid {
  let pa = p - a;
  let ba = b - a;
  let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-8), 0.0, 1.0);
  let q = pa - ba * h;
  let l = length(q);
  return round_solid(l - r, q / max(l, 1e-5) * min(l / r, 1.0), r, aa);
}

// an ellipse (radii `r`, turned by `a`)
fn oval(p: vec2<f32>, c: vec2<f32>, r: vec2<f32>, a: f32, aa: f32) -> Solid {
  let q0 = p - c;
  let cs = cos(a);
  let sn = sin(a);
  let q = vec2<f32>(cs * q0.x + sn * q0.y, -sn * q0.x + cs * q0.y) / r;
  let l = length(q);
  let d = (l - 1.0) * min(r.x, r.y);
  let nq = q / max(l, 1e-5) * min(l, 1.0);
  let nw = vec2<f32>(cs * nq.x - sn * nq.y, sn * nq.x + cs * nq.y);
  return round_solid(d, nw, min(r.x, r.y), aa);
}

// matte light on a surface: the key lamp and the studio's fill
fn matte(n: vec3<f32>) -> f32 {
  return 0.2 + 0.8 * max(dot(n, L), 0.0);
}

// turned brass: dark where it faces away, a hard lamp in it, and the room's bright reflection
fn brass(n: vec3<f32>) -> f32 {
  let r = reflect(-L, n);
  let spec = pow(max(r.z, 0.0), 28.0);
  return clamp(0.18 + 0.5 * max(dot(n, L), 0.0) + 0.9 * spec + 0.25 * smoothstep(0.2, 0.9, n.y), 0.0, 1.2);
}

// lay part `s` of grey `g` over `col`
fn over(col: f32, s: Solid, g: f32) -> f32 {
  return mix(col, g, s.cover);
}

// the horn, its bell to the left of the lips, along `ax` (unit), in s units; `aa` is a pixel
fn horn(p: vec2<f32>, lips: vec2<f32>, ax: vec2<f32>, col0: f32, aa: f32) -> f32 {
  var col = col0;
  let up = vec2<f32>(-ax.y, ax.x);
  let q = p - lips;
  let along = dot(q, ax);
  let across = dot(q, up);
  // the loop of tubing under the valves
  let loop_a = lips + ax * 0.085 - up * 0.04;
  let loop_b = lips + ax * 0.19 - up * 0.045;
  col = over(col, capsule(p, loop_a, loop_b, 0.0085, aa), brass(capsule(p, loop_a, loop_b, 0.0085, aa).n) * 0.85);
  col = over(col, capsule(p, lips + ax * 0.07 - up * 0.01, loop_a, 0.008, aa), brass(capsule(p, lips + ax * 0.07 - up * 0.01, loop_a, 0.008, aa).n) * 0.85);
  // the leadpipe from the mouthpiece to the valves, and on to the bell
  let lead = capsule(p, lips + ax * 0.012, lips + ax * 0.2, 0.0065, aa);
  col = over(col, lead, brass(lead.n));
  // three valves standing across the pipe, their caps and buttons
  for (var i = 0; i < 3; i = i + 1) {
    let c = lips + ax * (0.095 + 0.028 * f32(i));
    let v = capsule(p, c - up * 0.032, c + up * 0.026, 0.0115, aa);
    col = over(col, v, brass(v.n) * 0.95);
    let cap = disc(p, c + up * 0.036, 0.0075, aa);
    col = over(col, cap, 0.3 + 0.5 * matte(cap.n));
  }
  // the bell: a cone flaring out to its rim
  let t = clamp((along - 0.2) / 0.2, 0.0, 1.0);
  let radius = 0.009 + 0.052 * pow(t, 2.4);
  let inbell = step(0.2, along) * step(along, 0.4);
  let d = abs(across) - radius;
  let side = sign(across) * clamp(abs(across) / max(radius, 1e-4), 0.0, 1.0);
  var b: Solid;
  b.cover = clamp(0.5 - d / aa, 0.0, 1.0) * inbell;
  b.n = normalize(vec3<f32>(up * side * 0.9 - ax * 0.35 * t, sqrt(max(1.0 - side * side * 0.8, 0.05))));
  col = over(col, b, brass(b.n));
  // the rim, rolled, and the dark of the bell's mouth seen past it
  let rim = capsule(p, lips + ax * 0.4 - up * 0.061, lips + ax * 0.4 + up * 0.061, 0.006, aa);
  col = over(col, rim, brass(rim.n) * 1.05);
  // the mouthpiece's cup at the lips
  let mp = capsule(p, lips - ax * 0.004, lips + ax * 0.02, 0.0085, aa);
  col = over(col, mp, brass(mp.n));
  return col;
}

// the boatman, his waist at `base` behind the rail
fn boatman(p: vec2<f32>, base: vec2<f32>, col0: f32, aa: f32) -> f32 {
  var col = col0;
  let raise = u.pose.x;
  let blow = u.pose.y;
  let tilt = u.pose.z;
  // the whole rig of arms and horn turns about his shoulder: up to his lips, or down to rest
  let shoulder = base + vec2<f32>(0.0, 0.43) + jit(1.0);
  let head = base + vec2<f32>(-0.012 - 0.01 * raise, 0.6 + 0.025 * tilt * raise) + jit(2.0);
  // the horn's line: up for the high partials, down for the low (the lips tighten, the chin comes up),
  // down and away when he rests
  let ang = mix(-0.55, 0.12 + 0.3 * tilt, raise);
  let ax = vec2<f32>(-cos(ang), sin(ang));
  let lips_up = head + vec2<f32>(-0.083, -0.038);
  let lips_rest = shoulder + vec2<f32>(-0.12, -0.15);
  let lips = mix(lips_rest, lips_up, raise) + jit(3.0);

  // the far arm, behind everything: holding the valves from below
  let elbow_far = shoulder + vec2<f32>(-0.06, -0.17) + jit(4.0);
  let hand_far = lips + ax * 0.12 - vec2<f32>(-ax.y, ax.x) * 0.05;
  let fa = capsule(p, shoulder + vec2<f32>(-0.02, 0.0), elbow_far, 0.034, aa);
  col = over(col, fa, 0.16 * matte(fa.n) + 0.05);
  let fb = capsule(p, elbow_far, hand_far, 0.03, aa);
  col = over(col, fb, 0.16 * matte(fb.n) + 0.05);

  // the jacket: loden felt, its collar and its horn buttons
  let body = capsule(p, base + vec2<f32>(0.01, 0.06), base + vec2<f32>(0.0, 0.36), 0.12, aa);
  let felt = 0.85 + 0.3 * (noise2(p * 900.0) - 0.5) + 0.12 * (noise2(p * 140.0) - 0.5);
  col = over(col, body, 0.34 * matte(body.n) * felt);
  let collar = capsule(p, base + vec2<f32>(-0.06, 0.4), base + vec2<f32>(0.05, 0.41), 0.04, aa);
  col = over(col, collar, 0.2 * matte(collar.n) * felt);
  for (var i = 0; i < 3; i = i + 1) {
    let bt = disc(p, base + vec2<f32>(-0.105, 0.32 - 0.08 * f32(i)), 0.011, aa);
    col = over(col, bt, 0.15 + 0.5 * matte(bt.n));
  }
  // the neck and the carved head
  let neck = capsule(p, base + vec2<f32>(-0.005, 0.44), head + vec2<f32>(0.01, -0.05), 0.04, aa);
  col = over(col, neck, 0.62 * matte(neck.n));
  let hd = oval(p, head, vec2<f32>(0.082, 0.09), 0.1, aa);
  let wood = 0.95 + 0.06 * sin(dot(p, vec2<f32>(380.0, 90.0)) + 6.0 * noise2(p * 60.0));
  col = over(col, hd, 0.74 * matte(hd.n) * wood);
  let ear = oval(p, head + vec2<f32>(0.022, -0.002), vec2<f32>(0.017, 0.026), 0.2, aa);
  col = over(col, ear, 0.68 * matte(ear.n));
  // the cheek: one of his replacement mouths, the puffed one while he blows
  let ch = disc(p, head + vec2<f32>(-0.05, -0.03), 0.026 + 0.017 * blow, aa);
  col = over(col, ch, 0.78 * matte(ch.n) * wood);
  let nose = oval(p, head + vec2<f32>(-0.085, 0.006), vec2<f32>(0.026, 0.022), -0.3, aa);
  col = over(col, nose, 0.8 * matte(nose.n));
  // the great moustache, of real hair
  let mo = oval(p, head + vec2<f32>(-0.066, -0.03), vec2<f32>(0.032, 0.013), -0.25, aa);
  let hair = 0.75 + 0.5 * noise2(vec2<f32>(p.x * 1400.0, p.y * 250.0));
  col = over(col, mo, 0.16 * hair * matte(mo.n));
  // the eye: open, or screwed shut when he blows hard
  let eye_c = head + vec2<f32>(-0.045, 0.024);
  let eye = disc(p, eye_c, 0.008 * (1.0 - 0.75 * blow), aa);
  col = over(col, eye, 0.05);
  let brow = capsule(p, eye_c + vec2<f32>(-0.012, 0.018), eye_c + vec2<f32>(0.014, 0.022 - 0.006 * blow), 0.005, aa);
  col = over(col, brow, 0.18);
  // the felt hat: brim, crown, cord, and the brush of chamois hair standing up at the back
  let hat_c = head + vec2<f32>(0.006, 0.072) + jit(5.0);
  let brush_c = hat_c + vec2<f32>(0.055, 0.06);
  let br = oval(p, brush_c, vec2<f32>(0.026, 0.05), -0.35 + 0.08 * u.pose.w, aa);
  let tuft = 0.6 + 0.6 * noise2(vec2<f32>(p.x * 600.0 + p.y * 200.0, p.y * 90.0));
  col = over(col, br, (0.22 + 0.45 * smoothstep(brush_c.y - 0.02, brush_c.y + 0.05, p.y)) * tuft * matte(br.n));
  let crown = capsule(p, hat_c + vec2<f32>(-0.03, 0.025), hat_c + vec2<f32>(0.035, 0.03), 0.032, aa);
  col = over(col, crown, 0.26 * matte(crown.n) * felt);
  let cord = capsule(p, hat_c + vec2<f32>(-0.058, 0.004), hat_c + vec2<f32>(0.064, 0.008), 0.006, aa);
  col = over(col, cord, 0.5);
  let brim = oval(p, hat_c, vec2<f32>(0.115, 0.017), 0.06, aa);
  col = over(col, brim, 0.24 * matte(brim.n) * felt);

  // the horn, and the near arm with its fingers on the valves
  col = horn(p, lips, ax, col, aa);
  let elbow = shoulder + vec2<f32>(-0.03, -0.2) + jit(6.0);
  let hand = lips + ax * 0.12 + vec2<f32>(-ax.y, ax.x) * 0.03;
  let ua = capsule(p, shoulder + vec2<f32>(0.03, 0.0), elbow, 0.038, aa);
  col = over(col, ua, 0.33 * matte(ua.n) * felt);
  let la = capsule(p, elbow, hand - ax * 0.02, 0.034, aa);
  col = over(col, la, 0.33 * matte(la.n) * felt);
  let fist = disc(p, hand, 0.026, aa);
  col = over(col, fist, 0.66 * matte(fist.n) * wood);
  return col;
}

// the boat's rail and its inner planking across the foot of the picture
fn rail(s: vec2<f32>, col0: f32, top: f32, aa: f32) -> f32 {
  var col = col0;
  if (s.y > top + 0.02) {
    return col;
  }
  // the planks of the side, varnished, their seams, the ribs standing in front of them
  let grain = 0.9 + 0.1 * sin(s.y * 900.0 + 8.0 * noise2(vec2<f32>(s.x * 3.0, s.y * 40.0)));
  let plank = fract((top - s.y) * 11.0);
  var wood = (0.3 + 0.08 * smoothstep(0.0, 0.5, plank)) * grain * (1.0 - 0.6 * smoothstep(0.92, 1.0, plank));
  let side = clamp(0.5 - (s.y - top) / aa, 0.0, 1.0);
  col = mix(col, wood * (0.7 + 0.3 * smoothstep(-1.0, top, s.y)), side);
  // the rounded top of the rail catching the lamp
  let r = 0.022;
  let d = abs(s.y - top) - r;
  let t = clamp((s.y - top) / r, -1.0, 1.0);
  let n = vec3<f32>(0.0, t, sqrt(max(1.0 - t * t, 0.0)));
  let rr = reflect(-L, n);
  let lit = (0.36 * (0.2 + 0.8 * max(dot(n, L), 0.0)) + 0.35 * pow(max(rr.z, 0.0), 18.0)) * grain;
  col = mix(col, lit, clamp(0.5 - d / aa, 0.0, 1.0));
  return col;
}

// Where the sound goes on the picture: out from the horn's bell (as he holds it up to play) to the spot on
// the rock that faces the boat, and from there back. Its way is drawn as fine silver wire bent to each
// front and laid on a sheet of glass in the tank, between the boat and the lake (the camera sees the set
// through it; drawn, not attested: the film never showed sound). The wire's place along the way is the
// sound's place along its path, so the answer reaches the bell exactly when it is heard.
const BELL: vec2<f32> = vec2<f32>(-0.302, -0.12);
const SPOT: vec2<f32> = vec2<f32>(-0.2, 0.56);

// how much of a fan round `dir` the point `q` (from the fan's centre) is in: full in the middle,
// tapering to nothing at `wide` radians
fn fan(q: vec2<f32>, dir: vec2<f32>, wide: f32) -> f32 {
  let c = dot(q / max(length(q), 1e-5), dir);
  return smoothstep(cos(wide), cos(wide * 0.4), c);
}

// one note's wires at path position `d` (s units along its way): a bright wire at its first sound, a train
// of wires a wavelength apart behind it while it sounds, and one where its last sound is; `w` the wire's
// half-width, `blur` how far the air has softened it (1 for crisp)
fn wires(d: f32, n: vec4<f32>, kk: f32, w: f32, blur: f32) -> f32 {
  let front = n.x * kk;
  let back = n.y * kk;
  let ww = w * blur;
  if (d > front + 4.0 * ww || d < back - 4.0 * ww) {
    return 0.0;
  }
  let lam = max(26.0 / max(n.w, 1.0) * kk, 3.0 * w);
  let into = front - d;
  let lead = exp(-sq(into / ww));
  // the train behind the front: each wire a wavelength back, brightest near the front, never gone while
  // the note sounds; softened by the air, its wires blur into a haze
  let m = abs(fract(into / lam + 0.5) - 0.5) * lam;
  let inside = smoothstep(0.0, ww, into) * smoothstep(back - ww, back + ww, d);
  let train = inside * (0.3 + 0.5 * exp(-max(into, 0.0) / (3.0 * lam))) * exp(-sq(m / ww)) / blur;
  let tail = 0.6 * exp(-sq((d - back) / ww)) * step(1e-4, n.y);
  return 1.4 * lead + train + tail;
}

// the silver of the sound on the glass at `p` (s units); `px` a pixel in s units
fn sound_glass(p: vec2<f32>, px: f32) -> f32 {
  let wall = u.flags.x;
  let air = u.flags.y;
  let path = SPOT - BELL;
  let dd = length(path);
  let kk = dd / u.a.y;
  let dir = path / dd;
  let q1 = p - BELL;
  let r1 = length(q1);
  let q2 = p - SPOT;
  let r2 = length(q2);
  // out: a fan from the bell, its wire thinning as it goes away from the camera; it ends at the rock
  let out_on = fan(q1, dir, 0.62) * (1.0 - smoothstep(dd - 0.02, dd + 0.01, r1));
  // back: from the spot, a wider fan toward the boat, its wire thickening as it comes nearer; on the rock
  // itself the whole ring, where the rock rings
  let on_rock = step(u.a.x, p.y) * exp(-r2 / 0.16);
  let back_on = max(fan(q2, -dir, 0.85), on_rock) * (1.0 - smoothstep(dd * 1.05, dd * 1.3, r2)) * wall;
  if (out_on + back_on <= 0.0) {
    return 0.0;
  }
  let f1 = clamp(r1 / dd, 0.0, 1.0);
  let f2 = clamp(r2 / dd, 0.0, 1.3);
  let w1 = px * mix(3.2, 1.2, f1);
  let w2 = px * mix(1.3, 3.8, f2);
  let blur = select(1.0, 1.7, air > 0.5);
  var glow = 0.0;
  for (var i = 0; i < 24; i = i + 1) {
    let n = u.notes[i];
    if (n.z <= 0.0) {
      continue;
    }
    if (out_on > 0.0) {
      glow = glow + n.z * out_on * (1.0 - 0.45 * f1) * wires(r1, n, kk, w1, 1.0);
    }
    if (back_on > 0.0) {
      glow = glow + n.z * back_on * 0.75 * (0.6 + 0.4 * f2) * wires(dd + r2, n, kk, w2, mix(1.0, blur, f2));
    }
  }
  return min(glow, 1.6);
}

// the rock answering at `p`: the lamp's light caught on it where the sound arrives, at the spot that
// faces the boat, and spreading out from there over the face as the sound goes on striking it (the
// spot's light rises over a tenth of a second or more, never a flash); it fades when the last sound has
// struck
fn rock_answer(p: vec2<f32>) -> f32 {
  let zw = u.a.y;
  let kk = length(SPOT - BELL) / zw;
  let r = length((p - SPOT) * vec2<f32>(1.0, 1.4));
  var lit = 0.0;
  for (var i = 0; i < 24; i = i + 1) {
    let n = u.notes[i];
    if (n.z > 0.0) {
      let w = 30.0;
      let gone = n.x - zw;
      if (gone < -w) {
        continue;
      }
      // how far over the rock the light has spread (s units): from a point, at the picture's speed of
      // sound, to the whole of the bare face
      let reach = 0.03 + min(max(gone, 0.0) * kk * 0.8, 0.5);
      let full = smoothstep(0.38, 0.53, reach);
      let inside = 1.0 - smoothstep(reach * mix(0.75, 0.3, full), reach, r);
      // brightest at its spreading edge, a glow left behind it, and the spot itself
      let edge = exp(-sq((r - reach * 0.88) / max(reach * 0.14, 0.012)));
      let shape = inside * (0.35 + 0.65 * exp(-sq(r / 0.16))) + 0.5 * edge * step(0.06, reach) * (1.0 - full);
      let on = smoothstep(-w, w, gone) * (1.0 - smoothstep(-w, w, n.y - zw));
      lit = lit + n.z * on * shape;
    }
  }
  return min(lit, 0.9) * u.flags.x;
}

fn shade(px: vec2<f32>) -> vec4<f32> {
  let hh = u.size.y * 0.5;
  let s = vec2<f32>((px.x - u.size.x * 0.5) / hh, -(px.y - hh) / hh);
  let aa = 1.4 / hh;
  let yw = u.a.x;
  let roll = u.pose.w;
  var col = 0.0;
  if (s.y >= yw) {
    col = textureSampleLevel(tex, samp, px / u.size, 0.0).r;
    // the rock answering: its relief lit up round the spot that faces the boat
    let ans = rock_answer(s);
    col = col * (1.0 + 1.1 * ans) + 0.08 * ans;
  } else {
    // the lake: the black glass and what it mirrors of the wall
    let z = FOC * HC / max(YH - s.y, 1e-4);
    let xw = s.x * z / FOC;
    let t = u.a.w;
    let rip = noise2(vec2<f32>(xw * 0.6, z * 1.4) + vec2<f32>(t * 0.15, t * 0.5)) - 0.5;
    let fine = noise2(vec2<f32>(xw * 2.5, z * 5.0) - vec2<f32>(t * 0.3, t * 0.9)) - 0.5;
    let wob = (rip * 0.6 + fine * 0.4) * 0.012 * (1.0 - smoothstep(60.0, 250.0, z));
    let my = 2.0 * yw - s.y + wob;
    let mpx = vec2<f32>(px.x + wob * hh * 0.5, hh - my * hh);
    // (a little blurred: the glass is never quite still)
    let bl = vec2<f32>(0.0, 2.5 + 6.0 * (1.0 - smoothstep(-0.6, yw, s.y)));
    let mirrored = (textureSampleLevel(tex, samp, (mpx - bl) / u.size, 0.0).r
      + textureSampleLevel(tex, samp, mpx / u.size, 0.0).r
      + textureSampleLevel(tex, samp, (mpx + bl) / u.size, 0.0).r) / 3.0;
    // glass at a low angle mirrors more
    let fres = mix(0.16, 0.55, smoothstep(-0.7, yw, s.y));
    col = 0.035 + mirrored * fres * (0.9 + 0.25 * fine);
    // the swell's own glints near the boat
    col = col + 0.12 * smoothstep(0.32, 0.5, fine + rip * 0.5) * (1.0 - smoothstep(10.0, 40.0, z));
    // and the rock's answer, mirrored
    let mans = rock_answer(vec2<f32>(s.x, my));
    col = col + (mirrored * 0.7 * mans + 0.04 * mans) * fres;
  }
  // the silver wire of the sound on its glass, behind the boat; a hair of its shadow on the set beyond
  let wire = sound_glass(s, 1.0 / hh);
  let shadow = sound_glass(s + vec2<f32>(0.006, 0.008), 1.0 / hh);
  col = col * (1.0 - 0.25 * min(shadow, 1.0)) + 0.5 * wire * (1.0 - 0.5 * col);
  // the boat rolls a little on the lake
  let top = -0.7 + 0.008 * roll + (s.x * 0.02 * roll);
  let base = vec2<f32>(0.2, top - 0.03 + 0.004 * roll);
  if (s.x > base.x - 0.62 && s.x < base.x + 0.25 && s.y > top - 0.06 && s.y < base.y + 0.9) {
    col = boatman(s, base, col, aa);
  }
  // he stands behind the rail: its top hides his waist
  col = rail(s, col, top, aa);
  return vec4<f32>(vec3<f32>(col), 1.0);
}
