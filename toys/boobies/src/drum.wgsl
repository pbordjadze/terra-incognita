// The zoetrope, seen as an eye at its slits sees it: a tin drum 29.5 cm across (V&A; the Whipple Museum's
// 13-slit drum is 29.9 cm) turning on its stand, thirteen slits above the strip (Lincoln's arrangement, 1867),
// the strip on the inside of the far wall. Each pixel is a ray from the eye: it meets the near wall, and only
// where a slit is passing does it go on through the drum to the strip on the far side, which it sees at the
// moment the slit passed, as it was then. So the pictures stand still and move only from slit to slit, one
// drawing a slit; between glimpses there is the black tin. The eye keeps a glimpse a little while
// (persistence, `u.p0.z` seconds) and the screen shows what it keeps: the slits' sweep of light and dark.
//
// u.p0: the drum's angle (radians), its speed (radians a second), the persistence window, the strip half.
// u.p1: his feet's blue (0 dull to 1 bright), hers, how dark the tin between glimpses is drawn (0 to 1; over
// 100, the strip laid flat instead), the lamp's flicker.

const R: f32 = 14.75;
const H: f32 = 18.0;
const SLIT_LO: f32 = 12.9;
const SLIT_HI: f32 = 16.0;
const STRIP_LO: f32 = 0.6;
const STRIP_HI: f32 = 9.5;
const SLIT_HALF: f32 = 0.0145; // radians: a slit 0.43 cm wide
const N: f32 = 13.0;
const SLAT: f32 = 0.055; // radians of near wall: the drawn slats' period at speed
const TAU: f32 = 6.2831853;
const EYE: vec3<f32> = vec3<f32>(0.0, 18.6, -26.75);
const LOOK: vec3<f32> = vec3<f32>(0.0, 14.6, -14.75);
const FOV: f32 = 0.085; // tan of half the narrower side's view

fn wrap(a: f32) -> f32 { return a - floor(a / TAU) * TAU; }

// The ray for a pixel: the eye's frame, the narrower side of the screen spanning FOV.
fn ray(px: vec2<f32>) -> vec3<f32> {
  let f = normalize(LOOK - EYE);
  let r = normalize(cross(vec3(0.0, 1.0, 0.0), f));
  let up = cross(f, r);
  let s = min(u.size.x, u.size.y);
  let q = (px - u.size * 0.5) / (s * 0.5) * FOV;
  return normalize(f + r * q.x - up * q.y);
}

// Where a ray meets the drum's cylinder: (entering, leaving), negative when it misses.
fn cyl(o: vec3<f32>, d: vec3<f32>) -> vec2<f32> {
  let a = dot(d.xz, d.xz);
  let b = dot(o.xz, d.xz);
  let c = dot(o.xz, o.xz) - R * R;
  let h = b * b - a * c;
  if (h < 0.0) { return vec2(-1.0); }
  let s = sqrt(h);
  return vec2((-b - s) / a, (-b + s) / a);
}

// The world angle of a point on the drum (0 nearest the eye, growing to the eye's right... as the drum turns).
fn ang(p: vec3<f32>) -> f32 { return atan2(p.x, -p.z); }

// The parlour behind: dark papered wall, the lamp's warm light falling on it from the upper left.
fn room(d: vec3<f32>) -> vec3<f32> {
  let p = d.xy / max(d.z, 0.05);
  let glow = exp(-dot(p - vec2(-0.3, 0.3), p - vec2(-0.3, 0.3)) * 5.0);
  let paper = 0.5 + 0.5 * sin(p.x * 40.0) * sin(p.y * 28.0 + sin(p.x * 20.0) * 1.5);
  let base = vec3(0.10, 0.055, 0.045) * (0.85 + 0.15 * paper);
  return base * (0.35 + 1.6 * glow * u.p1.w) + vec3(0.30, 0.17, 0.07) * glow * glow * u.p1.w;
}

// The japanned tin of the outside, lit by the lamp: black with a long soft sheen, gilt lines, and a band
// of red with a gold scroll below the slits that blurs as it turns.
fn tin(p: vec3<f32>, local: f32, blur: f32) -> vec3<f32> {
  let n = normalize(vec3(p.x, 0.0, p.z));
  let l = normalize(vec3(-0.55, 0.5, -0.65));
  let e = normalize(EYE - p);
  let hv = normalize(l + e);
  let spec = pow(max(dot(n, hv), 0.0), 40.0);
  let diff = max(dot(n, l), 0.0);
  var c = vec3(0.022, 0.020, 0.022) * (0.4 + diff) + vec3(0.55, 0.45, 0.35) * spec * 0.5;
  let px = 0.06;
  let gilt = vec3(0.62, 0.48, 0.22) * (0.5 + 0.8 * diff + spec);
  let lines = max(1.0 - smoothstep(0.05, 0.05 + px, abs(p.y - (SLIT_LO - 0.5))),
              max(1.0 - smoothstep(0.05, 0.05 + px, abs(p.y - (SLIT_HI + 0.45))),
                  1.0 - smoothstep(0.05, 0.05 + px, abs(p.y - (H - 0.55)))));
  c = mix(c, gilt, lines);
  if (p.y > 2.0 && p.y < SLIT_LO - 1.2) {
    let band = vec3(0.30, 0.045, 0.035) * (0.45 + diff) + vec3(0.5, 0.3, 0.2) * spec * 0.4;
    let v = (p.y - 2.0) / (SLIT_LO - 3.2);
    let scroll = abs(v - 0.5 - 0.28 * sin(local * N * 2.0)) ;
    let detail = clamp(1.0 - blur * 6.0, 0.0, 1.0);
    let gold = (1.0 - smoothstep(0.03, 0.08, scroll)) * detail;
    c = mix(band, gilt, gold * 0.85 + (1.0 - detail) * 0.08);
    let edge = max(1.0 - smoothstep(0.04, 0.1, abs(p.y - 2.0)), 1.0 - smoothstep(0.04, 0.1, abs(p.y - (SLIT_LO - 1.2))));
    c = mix(c, gilt, edge);
  }
  // the rolled brass rim
  if (p.y > H - 0.35) { c = vec3(0.55, 0.40, 0.18) * (0.4 + diff + 2.0 * spec); }
  return c;
}

// The strip on the far wall (drum-local angle `a`, height y), as printed and coloured, and the feet's blue.
fn strip(a: f32, y: f32) -> vec3<f32> {
  let s = 1.0 - fract(a / TAU);
  let v = (y - STRIP_LO) / (STRIP_HI - STRIP_LO);
  let t = textureSampleLevel(tex, samp, vec2(s, (u.p0.w + 1.0 - v) * 0.5), 0.0);
  let dull = vec3(0.60, 0.66, 0.70);
  let bright = vec3(0.16, 0.60, 0.88);
  let him = mix(dull, bright, u.p1.x);
  let her = mix(dull, bright * vec3(0.9, 0.92, 1.0), u.p1.y);
  let m = clamp(t.a * 2.0, 0.0, 1.0);
  let foot = mix(her, him, smoothstep(0.6, 0.9, t.a));
  // lit from the open top: the strip's foot in the drum's shadow
  let light = mix(0.62, 1.0, clamp(v, 0.0, 1.0)) * vec3(1.0, 0.95, 0.86);
  return t.rgb * mix(vec3(1.0), foot, m) * light;
}

// The drum's floor: one of the printed paper discs that came with it (the Whipple Museum's has seven), in
// the drum's shadow: rings, and a wreath of thirteen leaves coloured blue and ochre, turning with it.
fn floor_disc(q: vec3<f32>, th: f32) -> vec3<f32> {
  let r = length(q.xz);
  let a = wrap(ang(q) - th);
  var ink = 0.0;
  for (var k = 0; k < 3; k++) {
    let rr = array<f32, 3>(3.2, 9.0, 13.6)[k];
    ink = max(ink, 1.0 - smoothstep(0.06, 0.16, abs(r - rr)));
  }
  let leaf = a * N / TAU;
  let lf = fract(leaf) - 0.5;
  let lr = (r - 11.3) / 2.0;
  let shape = length(vec2(lf * 2.6, lr * 1.6)) - 0.4;
  ink = max(ink, 1.0 - smoothstep(0.0, 0.08, abs(shape)));
  var wash = vec3(1.0);
  if (shape < 0.0) { wash = select(vec3(0.55, 0.72, 0.85), vec3(0.85, 0.70, 0.45), fract(floor(leaf) * 0.5) > 0.25); }
  if (r < 3.2) { wash = vec3(0.35, 0.22, 0.12); }
  let paper = vec3(0.90, 0.85, 0.74) * wash * (1.0 - 0.85 * ink);
  return paper * 0.13 * vec3(1.0, 0.92, 0.8);
}

// What a ray sees once through a slit, at drum angle `th`: the strip, or the dark inside of the far wall
// with its own slits lit from the room, or the floor.
fn inside(o: vec3<f32>, d: vec3<f32>, tf: f32, th: f32) -> vec3<f32> {
  let p = o + d * tf;
  if (p.y < 0.0) { return floor_disc(o + d * (-o.y / min(d.y, -1e-4)), th); }
  let a = wrap(ang(p) - th);
  if (p.y >= STRIP_LO && p.y <= STRIP_HI) { return strip(a, p.y); }
  var c = vec3(0.02, 0.018, 0.017) * mix(0.6, 1.4, clamp(p.y / H, 0.0, 1.0));
  let k = a / (TAU / N);
  let off = abs(k - round(k)) * (TAU / N);
  // the lamp's light spilling in through each slit onto the black tin round it
  let vy = clamp((p.y - SLIT_LO + 2.5) / (SLIT_HI - SLIT_LO + 2.5), 0.0, 1.0);
  c += vec3(0.16, 0.09, 0.04) * exp(-off * off / (SLIT_HALF * SLIT_HALF * 9.0)) * vy * u.p1.w;
  if (p.y > SLIT_LO && p.y < SLIT_HI) {
    // through the slit, the parlour: its papered wall in the lamp's light
    let paper = 0.8 + 0.2 * sin(p.y * 3.0);
    let open = room(d) * 5.0 * paper + vec3(0.30, 0.18, 0.08) * u.p1.w;
    c = mix(c, open, 1.0 - smoothstep(SLIT_HALF * 0.6, SLIT_HALF * 1.1, off));
    // the slit's edges catch the light
    c += vec3(0.35, 0.26, 0.12) * (1.0 - smoothstep(0.0, SLIT_HALF * 0.25, abs(off - SLIT_HALF * 0.9)));
  }
  return c;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  if (u.p1.z > 100.0) {
    // the strip laid flat (BOOBIES_STRIP=1, for looking at the drawings themselves): a half on each half
    let q = px / u.size;
    let row = floor(q.y * 4.0);
    let s = (fract(q.y * 4.0) + 0.0);
    let x = (q.x + floor(row) ) / 4.0;
    let t = textureSampleLevel(tex, samp, vec2(x, (u.p0.w + s) * 0.5), 0.0);
    return vec4(t.rgb * mix(vec3(1.0), vec3(0.16, 0.6, 0.88), clamp(t.a * 2.0, 0.0, 1.0)), 1.0);
  }
  let d = ray(px);
  let o = EYE;
  let th = u.p0.x;
  let w = u.p0.y;
  let keep = u.p0.z;
  let blur = abs(w) / 60.0;
  let t = cyl(o, d);
  if (t.x < 0.0) { return vec4(room(d), 1.0); }
  let pn = o + d * t.x;
  if (pn.y > H || pn.y < 0.0) {
    // over the rim: the inside of the far wall from above, or the room
    let pf = o + d * t.y;
    if (pn.y > H && pf.y < H && pf.y > 0.0) { return vec4(inside(o, d, t.y, th), 1.0); }
    return vec4(room(d), 1.0);
  }
  let phi = ang(pn);
  let local = wrap(phi - th);
  var c = tin(pn, local, blur);
  if (pn.y > SLIT_LO && pn.y < SLIT_HI) {
    let sp = TAU / N;
    let k_now = round(local / sp);
    let off = local - k_now * sp;
    // the slit last past this point, how long ago, and so how much of its glimpse the eye still holds
    var k = k_now;
    var age = 0.0;
    var lit = 1.0 - smoothstep(SLIT_HALF - 0.004, SLIT_HALF + 0.004, abs(off));
    if (abs(w) > 0.05) {
      k = select(floor(local / sp), ceil(local / sp), w > 0.0);
      age = max((k * sp - local) / w - SLIT_HALF / abs(w), 0.0);
      lit = max(lit, 1.0 - smoothstep(0.6 * keep, keep, age));
      // the dark between glimpses, drawn only as deep as is safe to flicker (`u.p1.z`, lib.rs `shutter`)
      lit = 1.0 - u.p1.z * (1.0 - lit);
    }
    if (lit > 0.002) {
      // the drum's angle when that slit stood here; the far wall then
      let th_then = th - w * age;
      let seen = inside(o, d, t.y, th_then);
      c = mix(c, seen, lit);
    }
    // At speed, the near wall's slats are drawn in front as a soft shutter that travels with the drum, its
    // bars narrower and slower than the real ones (a period every 0.055 rad of wall, a period a turn), so the
    // strip is watched through moving gaps while no part of the screen darkens faster than about once a
    // second (`lib.rs` `shutter`). Held to a crawl, the real slats above are drawn instead.
    let speedy = clamp((1.0 - u.p1.z) / 0.9, 0.0, 1.0);
    if (speedy > 0.0) {
      let q = fract(phi / SLAT - th / TAU);
      let edge = 0.06;
      let slat = smoothstep(0.0, edge, q) * (1.0 - smoothstep(0.42 - edge, 0.42, q));
      // the slat's own tin, catching the lamp along its edge
      let rim = (1.0 - smoothstep(0.0, edge * 0.7, abs(q - 0.42 + edge * 0.5))) * 0.6;
      let face = tin(pn, local, 0.0) + vec3(0.30, 0.22, 0.11) * rim;
      c = mix(c, face, slat * 0.72 * speedy);
    }
  }
  return vec4(c, 1.0);
}
