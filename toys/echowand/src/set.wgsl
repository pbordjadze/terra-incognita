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
  let head = base + vec2<f32>(-0.012 - 0.01 * raise, 0.6 + 0.012 * tilt * raise) + jit(2.0);
  // the horn's line: a little up for the high partials, down and away when he rests
  let ang = mix(-0.55, 0.12 + 0.1 * tilt, raise);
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

// the sound's fronts at a point on the water (X across, z ahead, in m): a bright wire for each
fn sound_at(xz: vec2<f32>, foot: f32) -> f32 {
  let zw = u.a.y;
  let wall = u.flags.x;
  let air = u.flags.y;
  var glow = 0.0;
  for (var i = 0; i < 24; i = i + 1) {
    let n = u.notes[i];
    if (n.z <= 0.0) {
      continue;
    }
    let lam = 6.0 * 4.0 / max(n.w, 1.0);
    let w = 0.35 + 1.6 * foot;
    // out from the horn
    // each front a silver wire bent by hand: its own gentle bends, laid again a hair differently each
    // exposure
    let bend = (0.5 + 0.012 * xz.y) * (sin(xz.x * 0.09 + f32(i) * 1.7) + 0.5 * sin(xz.x * 0.23 + f32(i) * 4.1 + u.a.z * 0.05 * (1.0 - u.flags.z)));
    let d1 = length(xz) + bend;
    // back from the wall, as from its mirror image behind it; spread wider when the air has taken its top
    let d2 = length(vec2<f32>(xz.x, 2.0 * zw - xz.y)) + bend;
    for (var j = 0; j < 2; j = j + 1) {
      let d = select(d1, d2, j == 1);
      let amp = n.z * select(1.0, 0.55 * wall, j == 1) * 18.0 / (18.0 + d * 0.05);
      if (amp <= 0.0 || d > n.x + 2.0 * w || d < n.y - 2.0 * w) {
        continue;
      }
      let soft = select(1.0, select(2.4, 1.0, air > 0.5), j == 1);
      // the front, a bright wire, and two or three fainter ones behind it a wavelength apart; and where
      // the note ended, the last of its sound passing
      let into = n.x - d;
      let behind = smoothstep(-w, w * 0.5, into) * exp(-max(into, 0.0) / (3.0 * lam * soft));
      let wire = 1.6 * exp(-sq(into / (w * soft))) + 0.5 * behind * pow(0.5 + 0.5 * cos(TAU * into / (lam * soft)), 8.0) / soft
        + 0.5 * exp(-sq((d - n.y) / (w * soft))) * step(0.5, n.y);
      glow = glow + amp * wire;
    }
  }
  return glow;
}

fn shade(px: vec2<f32>) -> vec4<f32> {
  let hh = u.size.y * 0.5;
  let s = vec2<f32>((px.x - u.size.x * 0.5) / hh, -(px.y - hh) / hh);
  let aa = 1.4 / hh;
  let yw = u.a.x;
  let zw = u.a.y;
  let roll = u.pose.w;
  var col = 0.0;
  if (s.y >= yw) {
    col = textureSampleLevel(tex, samp, px / u.size, 0.0).r;
    // the rock catching the sound where a front strikes it: faint, slow
    let hm = HC + (s.y - YH) * zw / FOC;
    let xm = s.x * zw / FOC;
    let reach = length(vec3<f32>(xm, hm - 2.5, zw));
    // the rock catching the sound while a note's sound is passing over it: brightest where the wall
    // faces the boat, fading out over a hundred metres of it (a patch, never the whole picture)
    let spot = exp(-sq(length(vec2<f32>(xm, hm - 2.5)) / 110.0));
    var ring = 0.0;
    for (var i = 0; i < 24; i = i + 1) {
      let n = u.notes[i];
      if (n.z > 0.0) {
        let w = 6.0;
        let inside = smoothstep(-w, w, n.x - reach) * (1.0 - smoothstep(-w, w, n.y - reach));
        ring = ring + n.z * inside * u.flags.x;
      }
    }
    ring = min(ring, 0.6) * spot;
    col = col * (1.0 + 0.4 * ring) + 0.05 * ring;
  } else {
    // the lake: the black glass and what it mirrors of the wall
    let z = FOC * HC / max(YH - s.y, 1e-4);
    let xw = s.x * z / FOC;
    let foot = z * z / (FOC * HC) * (2.0 / u.size.y) * 3.0;
    let t = u.a.w;
    let rip = noise2(vec2<f32>(xw * 0.6, z * 1.4) + vec2<f32>(t * 0.15, t * 0.5)) - 0.5;
    let fine = noise2(vec2<f32>(xw * 2.5, z * 5.0) - vec2<f32>(t * 0.3, t * 0.9)) - 0.5;
    let sound = sound_at(vec2<f32>(xw, z), foot);
    let wob = (rip * 0.6 + fine * 0.4) * 0.012 * (1.0 - smoothstep(60.0, 250.0, z)) + sound * 0.004;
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
    col = col + 0.55 * min(sound, 1.6);
  }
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
