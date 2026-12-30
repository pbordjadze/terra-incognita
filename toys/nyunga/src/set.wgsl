// The set, as a junkmation set was built and shot: everything a found thing (flattened tins riveted into a
// floor, a calabash, bottle tops, a paraffin lamp made from a tin, puppet hands of rolled tin and wire), lit
// by the lamp in the middle, photographed one exposure at a time; between exposures every loose thing is a
// hair out of place, as a hand on the set leaves it. `world` is the pixel; the field holds, per key: row 0
// and 1 each instrument's keys (ring, press, unused, the exposure's phase), row 2 their places (x, width,
// tip, upper), row 3 the hands' fingers (x, y, press, there), at 6 the tops' rattle, at 7 the hosho, and at
// 8 and 9 each part's next key for the chalk arrow (x, tip, how near its pulse, there).

const BRIDGE: f32 = 0.60;
const BOARD_W: f32 = 0.34;
const BOARD_Y0: f32 = 0.08;
const BOARD_Y1: f32 = 0.92;
const GOURD_Y: f32 = 0.52;
const GOURD_R: f32 = 0.47;

fn sq(x: f32) -> f32 { return x * x; }
fn h1(x: f32) -> f32 { return fract(sin(x * 91.345) * 47453.5453); }
fn sd_box(p: vec2<f32>, b: vec2<f32>) -> f32 {
  let d = abs(p) - b;
  return length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0);
}
fn sd_seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
  let pa = p - a; let ba = b - a;
  let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
  return length(pa - ba * h);
}
// coverage of a shape at signed distance d, `aa` units a pixel
fn cover(d: f32, aa: f32) -> f32 { return clamp(0.5 - d / aa, 0.0, 1.0); }

// The light at a point of the set: the lamp's warm pool (it hangs a little above the set, in the middle of
// the screen) and a cool fill from the room, for a surface facing `n`.
fn light(n: vec3<f32>, q: vec2<f32>, lamp: vec2<f32>, flick: f32) -> vec3<f32> {
  let d = vec3(lamp - q, 0.55);
  let l = normalize(d);
  let fall = 1.0 / (0.6 + 1.6 * dot(d.xy, d.xy));
  let diff = max(dot(n, l), 0.0);
  let warm = vec3(1.0, 0.74, 0.46) * (1.15 * diff * fall * flick);
  let cool = vec3(0.16, 0.19, 0.27) * (0.55 + 0.45 * n.z);
  return warm + cool;
}
fn spec(n: vec3<f32>, q: vec2<f32>, lamp: vec2<f32>, pw: f32) -> f32 {
  let l = normalize(vec3(lamp - q, 0.55));
  let h = normalize(l + vec3(0.0, 0.0, 1.0));
  return pow(max(dot(n, h), 0.0), pw);
}

// The floor: tins cut open and hammered flat, riveted edge to edge, each its own print or rust.
fn floor_tin(sp: vec2<f32>, lamp: vec2<f32>, q: vec2<f32>, flick: f32) -> vec3<f32> {
  let rowh = 0.26;
  let row = floor(sp.y / rowh);
  let x = sp.x + h1(row * 3.1) * 0.4;
  let w = 0.34 + 0.12 * h1(row * 7.7);
  let col = floor(x / w);
  let id = row * 17.0 + col;
  let f = vec2(fract(x / w) * w, fract(sp.y / rowh) * rowh);
  let k = h1(id);
  var base = vec3(0.55, 0.22, 0.16);
  if (k < 0.2) { base = vec3(0.62, 0.48, 0.2); }
  else if (k < 0.4) { base = vec3(0.2, 0.42, 0.42); }
  else if (k < 0.55) { base = vec3(0.45, 0.45, 0.47); }
  else if (k < 0.7) { base = vec3(0.18, 0.27, 0.48); }
  else if (k < 0.85) { base = vec3(0.6, 0.32, 0.12); }
  // the print: bands round the old tin, faded
  let band = step(0.5, fract(sp.y * (6.0 + 6.0 * h1(id + 2.0)) + h1(id + 5.0)));
  base = mix(base, base * 0.7 + vec3(0.25, 0.23, 0.2), band * step(0.5, h1(id + 9.0)) * 0.6);
  // rust where the print wore through
  let rust = smoothstep(0.55, 0.8, noise2(sp * 23.0 + vec2(id)) * 0.7 + noise2(sp * 61.0) * 0.4);
  base = mix(base, vec3(0.42, 0.2, 0.09), rust * 0.75);
  // the hammer's dents
  let dn = vec2(noise2(sp * 40.0 + 3.0) - 0.5, noise2(sp * 40.0 + 9.0) - 0.5);
  var n = normalize(vec3(dn * 0.5, 1.0));
  // the seams, lapped and riveted
  let e = min(min(f.x, w - f.x), min(f.y, rowh - f.y));
  let seam = 1.0 - smoothstep(0.004, 0.012, e);
  let rv = step(min(f.x, w - f.x), 0.016) * step(abs(fract(sp.y / 0.06) - 0.5), 0.12)
         + step(min(f.y, rowh - f.y), 0.016) * step(abs(fract(x / 0.06) - 0.5), 0.12);
  var c = base * light(n, q, lamp, flick) * vec3(0.8, 0.82, 0.9) + vec3(0.6, 0.5, 0.4) * spec(n, q, lamp, 30.0) * 0.2;
  c *= 1.0 - 0.55 * seam;
  c = mix(c, vec3(0.75, 0.7, 0.62) * light(vec3(0.0, 0.0, 1.0), q, lamp, flick), clamp(rv, 0.0, 1.0) * 0.8);
  return c;
}

// A bottle top: a crown cork's 21 flutes round a painted disc, a hole punched through for its wire.
// `up` (0..1) is how far off the board it is caught: tilted on its wire, its shadow parted from it, blurred.
fn cap(c: vec3<f32>, q: vec2<f32>, at: vec2<f32>, r: f32, id: f32, lamp: vec2<f32>, flick: f32, aa: f32, up: f32, tilt: f32) -> vec3<f32> {
  let p0 = q - at;
  let ax = vec2(cos(tilt), sin(tilt));
  let p = p0 + ax * dot(p0, ax) * (0.45 * up);
  let a = atan2(p.y, p.x);
  let rr = r * (1.0 + 0.07 * cos(a * 21.0));
  let d = length(p) - rr;
  if (d > aa * 2.0 + 0.04) { return c; }
  // its shadow first
  let away = normalize(at - lamp + vec2(1e-4));
  let sh = cover(length(p0 - away * (0.008 + 0.022 * up)) - rr, 0.02 + 0.015 * up);
  var o = c * (1.0 - 0.45 * sh);
  let k = h1(id);
  var paint = vec3(0.7, 0.12, 0.1);
  if (k < 0.25) { paint = vec3(0.85, 0.7, 0.15); }
  else if (k < 0.5) { paint = vec3(0.1, 0.4, 0.2); }
  else if (k < 0.75) { paint = vec3(0.15, 0.25, 0.6); }
  let rim = smoothstep(0.62, 0.95, length(p) / r);
  let nz = mix(1.0, 0.35, rim);
  let n = normalize(vec3(normalize(p + vec2(1e-5)) * sqrt(max(1.0 - nz * nz, 0.0)), nz));
  var col = mix(paint, vec3(0.7, 0.68, 0.62), rim * 0.8);
  col *= 1.0 - 0.3 * smoothstep(0.4, 0.8, noise2(p * 300.0 + id));
  let hole = 1.0 - cover(length(p) - r * 0.12, aa);
  var s = col * light(n, q, lamp, flick) + vec3(1.0, 0.9, 0.75) * spec(n, q, lamp, 40.0) * (0.6 + 0.9 * up);
  s *= mix(0.15, 1.0, hole);
  return mix(o, s, cover(d, aa + 0.008 * up));
}

// The gourd: a calabash bowl, burnt patterns round its outside, its mouth dark round the board.
fn gourd(c: vec3<f32>, q: vec2<f32>, lamp: vec2<f32>, flick: f32, aa: f32, j: vec2<f32>) -> vec3<f32> {
  let g = vec2(0.0, GOURD_Y) + j;
  let p = q - g;
  let r = length(p);
  // its shadow on the floor, away from the lamp
  let away = normalize(g - lamp + vec2(1e-4));
  let sh = 1.0 - smoothstep(GOURD_R - 0.02, GOURD_R + 0.07, length(q - g - away * 0.05));
  var o = c * (1.0 - 0.6 * sh);
  if (r > GOURD_R + aa) { return o; }
  let u = r / GOURD_R;
  let nz = sqrt(max(1.0 - u * u * 0.85, 0.05));
  let n = normalize(vec3(p / GOURD_R * 0.92, nz));
  var skin = mix(vec3(0.82, 0.62, 0.32), vec3(0.62, 0.42, 0.18), noise2(p * 9.0));
  // the burnt band: triangles round the outside
  let a = atan2(p.y, p.x);
  let band = smoothstep(0.78, 0.8, u) * (1.0 - smoothstep(0.9, 0.92, u));
  let tri = step(fract(a * 28.0 / 6.2832), mix(0.0, 1.0, (u - 0.78) / 0.14));
  skin = mix(skin, vec3(0.13, 0.07, 0.04), band * tri * 0.9);
  skin = mix(skin, vec3(0.18, 0.1, 0.05), smoothstep(0.935, 0.95, u) * (1.0 - smoothstep(0.965, 0.98, u)));
  var s = skin * light(n, q, lamp, flick) + vec3(0.9, 0.7, 0.5) * spec(n, q, lamp, 18.0) * 0.18;
  // the mouth: a dark hollow inside the rim, round the board
  let mouth = cover(r - GOURD_R * 0.7, aa);
  s = mix(s, vec3(0.05, 0.03, 0.02) + skin * 0.12 * (1.0 - u), mouth);
  return mix(o, s, cover(r - GOURD_R, aa));
}

// The board: a hardwood plank, its grain running along the keys.
fn board(c: vec3<f32>, q: vec2<f32>, lamp: vec2<f32>, flick: f32, aa: f32, j: vec2<f32>) -> vec3<f32> {
  let mid = vec2(0.0, (BOARD_Y0 + BOARD_Y1) * 0.5) + j;
  let half_ = vec2(BOARD_W, (BOARD_Y1 - BOARD_Y0) * 0.5);
  let p = q - mid;
  let d = sd_box(p, half_ - vec2(0.03)) - 0.03;
  let away = normalize(mid - lamp + vec2(1e-4));
  let sh = 1.0 - smoothstep(-0.01, 0.05, sd_box(p - away * 0.025, half_ - vec2(0.03)) - 0.03);
  var o = c * (1.0 - 0.55 * sh);
  if (d > aa) { return o; }
  let grain = noise2(vec2(p.x * 38.0 + noise2(p * vec2(3.0, 1.5)) * 4.0, p.y * 2.0));
  var wood = mix(vec3(0.26, 0.13, 0.07), vec3(0.42, 0.23, 0.12), grain);
  wood *= 0.85 + 0.15 * noise2(p * vec2(140.0, 6.0));
  let edge = smoothstep(-0.03, 0.0, d);
  let n = normalize(vec3(normalize(p + vec2(1e-5)) * edge * 0.8, 1.0));
  let s = wood * light(n, q, lamp, flick) + vec3(0.8, 0.6, 0.4) * spec(n, q, lamp, 12.0) * 0.1;
  return mix(o, s, cover(d, aa));
}

// A steel bar across the keys (the bridge, the hold-down bar with its bolts).
fn bar(c: vec3<f32>, q: vec2<f32>, y: f32, w: f32, lamp: vec2<f32>, flick: f32, aa: f32, bolts: bool) -> vec3<f32> {
  let d = abs(q.y - y) - w;
  let inb = step(abs(q.x), BOARD_W - 0.02);
  if (inb < 0.5) { return c; }
  let sh = cover(abs(q.y - y + 0.008) - w, 0.01);
  var o = c * (1.0 - 0.5 * sh);
  let v = clamp((q.y - y) / w, -1.0, 1.0);
  let n = normalize(vec3(0.0, v * 0.8, sqrt(1.0 - v * v * 0.64)));
  var s = vec3(0.5, 0.5, 0.52) * light(n, q, lamp, flick) + vec3(1.0, 0.95, 0.85) * spec(n, q, lamp, 50.0) * 0.8;
  if (bolts) {
    let bx = abs(abs(q.x) - 0.3);
    let b = cover(length(vec2(bx, q.y - y)) - w * 1.3, aa);
    s = mix(s, vec3(0.3, 0.28, 0.25) * light(vec3(0.0, 0.0, 1.0), q, lamp, flick), b);
  }
  return mix(o, s, cover(d, aa));
}

// One key: a flat strip of hammered steel from the back bar to its tip, sprung over the bridge. `ring` is
// how hard it rings now; the exposure catches it somewhere in its swing (`ph`).
fn key_d(q: vec2<f32>, g: vec4<f32>, v: vec4<f32>) -> f32 {
  let root = select(0.76, 0.70, g.w > 0.5);
  let along = clamp((BRIDGE - q.y) / max(BRIDGE - g.z, 0.01), 0.0, 1.0);
  let swing = v.x * 0.009 * sin(v.w * 6.2832) * along;
  let tip = g.z + v.y * 0.012;
  let mid = vec2(g.x + swing, (tip + root) * 0.5);
  return sd_box(q - mid, vec2(g.y * 0.5 - 0.006, (root - tip) * 0.5 - 0.006)) - 0.006;
}
fn key_draw(c: vec3<f32>, q: vec2<f32>, g: vec4<f32>, v: vec4<f32>, lamp: vec2<f32>, flick: f32, aa: f32, k: f32) -> vec3<f32> {
  let away = normalize(q - lamp + vec2(1e-4));
  let upper = g.w > 0.5;
  // the upper manual stands on its own higher bridge: its shadow falls well across the keys below
  let bend = v.x * sin(v.w * 6.2832);
  let lift = select(0.012, 0.045, upper) * (1.0 - 0.35 * bend);
  let ds = key_d(q - away * lift, g, v);
  var o = c * (1.0 - select(0.6, 0.75, upper) * cover(ds, select(0.014, 0.02, upper)));
  let d = key_d(q, g, v);
  if (d > aa) { return o; }
  let across = clamp((q.x - g.x) / (g.y * 0.5), -1.0, 1.0);
  let tip = g.z + v.y * 0.012;
  // a spatula's tip, turned up a little; dents from the hammer that drew it out
  let up = smoothstep(tip + 0.05, tip, q.y) * 0.5;
  let dn = vec2(noise2(q * vec2(50.0, 22.0) + k * 7.0) - 0.5, noise2(q * vec2(50.0, 22.0) + k * 3.0 + 40.0) - 0.5);
  let n = normalize(vec3(across * across * across * 0.9 + dn.x * 0.25, -up + dn.y * 0.25, 1.0));
  var steel = mix(vec3(0.5, 0.5, 0.5), vec3(0.34, 0.29, 0.25), smoothstep(0.45, 0.75, noise2(q * vec2(9.0, 3.0) + k * 1.7)));
  // drawn out under the hammer: faint lines along its length, darker at its edges
  steel *= 0.94 + 0.06 * noise2(vec2(q.x * 420.0, q.y * 6.0 + k));
  steel *= 1.0 - 0.35 * smoothstep(0.7, 1.0, abs(across));
  // the upper manual's keys are newer, brighter steel; the lower worn dark by thumbs
  steel *= select(0.7, 1.2, upper);
  // but where the thumbs land, the lower keys' tips are rubbed bright
  let worn = select(smoothstep(tip + 0.1, tip + 0.01, q.y), 0.0, upper);
  steel = mix(steel, steel * 2.0 + vec3(0.1, 0.095, 0.09), worn * 0.85);
  // pressed under a thumb, it dips into shadow
  steel *= 1.0 - 0.35 * v.y;
  var s = steel * light(n, q, lamp, flick) + vec3(1.0, 0.93, 0.8) * spec(n, q, lamp, 60.0) * (0.9 + v.x * 0.6);
  // the upper keys' edges catch the lamp, so the two ranks part
  s += vec3(0.9, 0.85, 0.75) * select(0.12 * worn, 0.25, upper) * smoothstep(0.75, 1.0, abs(across));
  // and the rubbed steel takes the room's cool light too, so the tips stand off the dark wood
  s += vec3(0.11, 0.12, 0.14) * worn;
  // ringing, the key bends to and fro over the bridge and the lamp's highlight runs along it; each
  // exposure catches it somewhere in its swing
  let along = clamp((q.y - tip) / max(BRIDGE - tip, 0.01), 0.0, 1.0);
  let hp = 0.45 - 0.4 * sin(v.w * 6.2832);
  let run = v.x * exp(-sq((along - hp) / 0.13));
  s = s * (1.0 + 0.6 * v.x) + vec3(1.0, 0.95, 0.85) * run * 0.9;
  return mix(o, s, cover(d, aa));
}

// A puppet's finger: rolled tin over a wire, a rubber band at the knuckle, a tin nail; it comes in from the
// player's edge to the key it plays.
fn finger(c: vec3<f32>, q: vec2<f32>, f: vec4<f32>, fi: f32, lamp: vec2<f32>, flick: f32, aa: f32) -> vec3<f32> {
  if (f.w < 0.01) { return c; }
  let tip = f.xy;
  let base = vec2(f.x + select(-0.22, 0.22, fi > 0.5) * select(1.0, 0.6, fi > 1.5), -0.25);
  let r = select(0.028, 0.022, fi > 1.5);
  let away = normalize(q - lamp + vec2(1e-4));
  // lifted off the keys (a hand giving its part over), its shadow falls further and softer
  let up = clamp((1.0 - f.w) / 0.3, 0.0, 1.0);
  let lift = 0.05 * (1.0 - f.z * 0.6) + 0.09 * up;
  let ds = sd_seg(q - away * lift, base, tip) - r;
  var o = c * (1.0 - (0.6 - 0.2 * up) * cover(ds, 0.03 + 0.04 * up));
  let d = sd_seg(q, base, tip) - r;
  if (d > aa) { return o; }
  let ax = normalize(tip - base);
  let side = dot(q - tip, vec2(-ax.y, ax.x)) / r;
  let along = dot(q - base, ax);
  let n = normalize(vec3(vec2(-ax.y, ax.x) * clamp(side, -1.0, 1.0) * 0.9, 0.6));
  // the tin's print: stripes round the roll, and the seam where it was rolled
  let stripe = step(0.5, fract(along * 26.0));
  var tin = mix(vec3(0.75, 0.15, 0.12), vec3(0.82, 0.78, 0.68), stripe);
  tin = mix(tin, vec3(0.4, 0.38, 0.35), step(0.85, side));
  // the knuckle's rubber band, and the nail
  let lt = length(tip - base);
  let band = 1.0 - smoothstep(0.006, 0.01, abs(along - lt + 0.07));
  tin = mix(tin, vec3(0.08, 0.07, 0.06), band);
  let nail = step(lt - 0.03, along) * step(abs(side), 0.7);
  tin = mix(tin, vec3(0.78, 0.78, 0.8), nail);
  let s = tin * light(n, q, lamp, flick) + vec3(1.0, 0.95, 0.85) * spec(n, q, lamp, 30.0) * 0.5;
  return mix(o, s, cover(d, aa));
}

// The lamp: a tin with a wick through its lid, a flame cut from orange cellophane, a fresh one each exposure.
fn lamp_draw(c: vec3<f32>, px: vec2<f32>, mid: vec2<f32>, unit: f32, seed: f32, flick: f32, aa: f32) -> vec3<f32> {
  let p = (px - mid) / unit;
  let r = length(p);
  // its glow on everything round it (steady: only the flame changes)
  var o = c + vec3(0.18, 0.09, 0.03) * flick * exp(-r * r / 0.006);
  let can = r - 0.055;
  if (can < aa) {
    let u = r / 0.055;
    let n = normalize(vec3(p / 0.055 * 0.5, 1.0));
    var tin = vec3(0.55, 0.55, 0.55) * (0.6 + 0.4 * n.z);
    tin = mix(tin, vec3(0.3, 0.3, 0.3), smoothstep(0.8, 0.86, u) * (1.0 - smoothstep(0.9, 0.96, u)));
    tin += vec3(0.6, 0.35, 0.12) * (1.0 - u) * 0.6;
    o = mix(o, tin, cover(can, aa));
  }
  // its wire handle, bent from a coat hanger, laid over to one side; soot on the lid round the wick
  let bail = abs(length(p - vec2(0.0, -0.018)) - 0.085) - 0.004;
  let bw = cover(bail, aa) * step(p.y, -0.01);
  o = mix(o, vec3(0.32, 0.3, 0.28) * (0.7 + 0.6 * flick), bw);
  o *= 1.0 - 0.5 * exp(-r * r / 0.0012) * step(r, 0.055);
  // the flame from above: a teardrop of cellophane, its cut edges a little different each time
  let a = atan2(p.y, p.x);
  let wob = 0.004 * sin(a * 5.0 + seed * 6.0) + 0.003 * sin(a * 9.0 + seed * 13.0);
  let fl = r - (0.024 + wob);
  let core = cover(r - 0.009, aa);
  let flame = mix(vec3(1.0, 0.5, 0.1), vec3(1.0, 0.9, 0.55), core);
  o = mix(o, flame * (0.92 + 0.08 * flick), cover(fl, aa) * 0.9);
  return o;
}

// A hosho: a dried gourd on its neck, seeds inside, lying on the floor by the lamp with its neck turned
// outward; shaken, it is caught off its place and turned a little, blurred at its edge, at each exposure.
fn hosho(c: vec3<f32>, px: vec2<f32>, at: vec2<f32>, unit: f32, e: f32, seed: f32, i: f32, aa: f32, flick: f32) -> vec3<f32> {
  let jit = (vec2(h1(seed + i * 9.0), h1(seed + i * 9.0 + 4.0)) - 0.5) * 0.11 * e * (1.0 - u.p1.x);
  let p = (px - at) / unit - jit;
  let r = 0.062;
  // its neck points away from the lamp, swung a little when shaken
  let out = normalize(at - u.size * 0.5 + vec2(1e-3));
  let tw = (h1(seed + i * 5.0) - 0.5) * 0.9 * e * (1.0 - u.p1.x);
  let dir = vec2(out.x * cos(tw) - out.y * sin(tw), out.x * sin(tw) + out.y * cos(tw));
  let lampq = -(at - u.size * 0.5) / unit - jit;
  let away = normalize(p - lampq + vec2(1e-4));
  let body = length(p) - r;
  let neck = sd_seg(p, dir * 0.03, dir * 0.135) - 0.019 + 0.006 * clamp(dot(p, dir) / 0.135, 0.0, 1.0);
  let d = min(body, neck);
  let ps = p - away * 0.018;
  let dsh = min(length(ps) - r, sd_seg(ps, dir * 0.03, dir * 0.135) - 0.017);
  var o = c * (1.0 - 0.55 * cover(dsh, 0.03));
  if (d > aa * 3.0 + 0.02) { return o; }
  let uu = clamp(length(p) / r, 0.0, 1.0);
  var n = normalize(vec3(p / r * 0.95, sqrt(max(1.0 - uu * uu * 0.9, 0.05))));
  if (neck < body) {
    let side = dot(p, vec2(-dir.y, dir.x)) / 0.019;
    n = normalize(vec3(vec2(-dir.y, dir.x) * clamp(side, -1.0, 1.0) * 0.9, 0.6));
  }
  var skin = mix(vec3(0.7, 0.6, 0.38), vec3(0.5, 0.4, 0.24), noise2(p * 40.0 + i * 3.0));
  // the neck's end cut off and darkened by hands; the seam of the hole the seeds went in by, plugged
  skin = mix(skin, vec3(0.36, 0.26, 0.14), smoothstep(0.09, 0.13, dot(p, dir)));
  skin = mix(skin, vec3(0.2, 0.12, 0.05), cover(length(p + dir * 0.03 - vec2(-dir.y, dir.x) * 0.015) - 0.008, aa));
  let s = skin * light(n, p, lampq, flick) + vec3(1.0, 0.9, 0.7) * spec(n, p, lampq, 12.0) * 0.12;
  // shaken: a little blur round its edge, as a moving thing exposes
  let soft = aa + 0.05 * e;
  return mix(o, s, cover(d, soft));
}

// The part's next key, for whoever follows it: a chalk arrow on the board below the key's tip, as a teacher
// marks a key, climbing to touch the tip as its pulse comes and thickest on the pulse. Pale and cool where a
// ringing key is lamplit cream, and a point, not a ring: it says "play this", the light says "this rang".
fn chevron(p: vec2<f32>, at: vec2<f32>, s: f32) -> f32 {
  let a = at + vec2(-s, -s * 0.85);
  let b = at + vec2(s, -s * 0.85);
  return min(sd_seg(p, a, at), sd_seg(p, b, at));
}
fn chalk(c: vec3<f32>, q: vec2<f32>, cue: vec4<f32>, aa: f32, seed: f32) -> vec3<f32> {
  if (cue.w < 0.5) { return c; }
  let near = cue.z * cue.z;
  let gap = mix(0.06, 0.01, near);
  let at = vec2(cue.x, cue.y - gap);
  let p = q;
  if (abs(p.x - at.x) > 0.06 || p.y > at.y + 0.02 || p.y < at.y - 0.11) { return c; }
  let wide = mix(0.005, 0.009, near * cue.z);
  let d1 = chevron(p, at, 0.036) - wide;
  let d2 = chevron(p, at - vec2(0.0, 0.04), 0.03) - wide * 0.8;
  // chalk: dragged on, broken where the grain of the board skipped it
  let grit = smoothstep(0.25, 0.6, noise2(vec2(p.x * 260.0 + seed * 0.01, p.y * 90.0)));
  let w = max(cover(d1, aa), cover(d2, aa) * 0.55) * mix(0.45, 1.0, grit) * (0.6 + 0.4 * cue.z);
  return mix(c, vec3(0.86, 0.9, 0.96), w);
}

// One seat's whole instrument, in its frame: `q` units from its middle and its edge; `m` its row.
fn seat(c0: vec3<f32>, q: vec2<f32>, m: f32, lamp: vec2<f32>, flick: f32, aa: f32, seed: f32, gourd_on: f32) -> vec3<f32> {
  var c = c0;
  // a hand on the set between exposures: the gourd and the board never sit exactly where they did
  let knock = fld(vec2(6.5, 3.5));
  let jolt = select(knock.z, knock.w, m > 0.5);
  let j = (vec2(h1(seed + m * 3.0), h1(seed + m * 3.0 + 1.0)) - 0.5) * (0.003 + 0.02 * jolt) * (1.0 - u.p1.x);
  if (gourd_on > 0.5) { c = gourd(c, q, lamp, flick, aa, j); }
  if (abs(q.x) > 0.5 || q.y > 1.05) { return c; }
  c = board(c, q, lamp, flick, aa, j);
  // the tops on the board's far end, and on the gourd's rim near the player
  let rat = fld(vec2(6.5, 3.5));
  // buzzing, each top is caught somewhere on its wire: some flying, tilted, some landed
  let rattle = select(rat.x, rat.y, m > 0.5) * (1.0 - u.p1.x);
  let shake = rattle * 0.03;
  for (var i = 0; i < 2; i = i + 1) {
    let fi = f32(i);
    let at = vec2(select(-0.2, 0.2, i == 1), 0.84) + (vec2(h1(seed * 1.3 + fi + m * 5.0), h1(seed * 2.1 + fi + m)) - 0.5) * shake;
    let up = rattle * smoothstep(0.2, 0.8, h1(seed * 3.7 + fi + m * 11.0));
    c = cap(c, q, at, 0.032, fi + m * 10.0, lamp, flick, aa, up, h1(seed * 5.3 + fi) * 6.28);
  }
  if (gourd_on > 0.5) {
    for (var i = 0; i < 4; i = i + 1) {
      let fi = f32(i);
      let ang = 3.6 + fi * 0.75;
      let at = vec2(0.0, GOURD_Y) + vec2(cos(ang), sin(ang)) * (GOURD_R * 0.86)
        + (vec2(h1(seed * 1.7 + fi + m * 7.0), h1(seed * 2.9 + fi + m * 2.0)) - 0.5) * shake;
      let up = rattle * smoothstep(0.2, 0.8, h1(seed * 4.1 + fi * 1.9 + m * 13.0));
      c = cap(c, q, at, 0.03, fi + 2.0 + m * 10.0, lamp, flick, aa, up, h1(seed * 6.1 + fi * 2.3) * 6.28);
    }
  }
  c = bar(c, q, 0.68, 0.012, lamp, flick, aa, true);
  // the lower manual, then the bridge, then the upper manual over it
  for (var k = 0; k < 15; k = k + 1) {
    let g = fld(vec2(f32(k) + 0.5, 2.5));
    if (g.w < 0.5 && abs(q.x - g.x) < 0.11) {
      c = key_draw(c, q, g, fld(vec2(f32(k) + 0.5, m + 0.5)), lamp, flick, aa, f32(k));
    }
  }
  c = bar(c, q, BRIDGE, 0.009, lamp, flick, aa, false);
  for (var k = 0; k < 15; k = k + 1) {
    let g = fld(vec2(f32(k) + 0.5, 2.5));
    if (g.w > 0.5 && abs(q.x - g.x) < 0.11) {
      c = key_draw(c, q, g, fld(vec2(f32(k) + 0.5, m + 0.5)), lamp, flick, aa, f32(k));
    }
  }
  for (var f = 0; f < 3; f = f + 1) {
    c = finger(c, q, fld(vec2(f32(f) + m * 3.0 + 0.5, 3.5)), f32(f), lamp, flick, aa);
  }
  c = chalk(c, q, fld(vec2(8.5 + m, 3.5)), aa, seed);
  return c;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let upright = u.p0.y > 0.5;
  let seed = u.p0.z;
  let flick = u.p0.w;
  let gourd_on = u.p1.y;
  // the seats: near (row 0) and far (row 1), each in its own frame, in pixels
  var across = size.x;
  var deep = size.y * 0.5;
  var lp = vec2(px.x, size.y - px.y);
  var m = 0.0;
  if (upright) {
    if (px.y < size.y * 0.5) { lp = vec2(size.x - px.x, px.y); m = 1.0; }
  } else {
    across = size.y;
    deep = size.x * 0.5;
    lp = vec2(size.y - px.y, size.x - px.x);
    if (px.x < size.x * 0.5) { lp = vec2(px.y, px.x); m = 1.0; }
  }
  let unit = max(min(across, deep), 1.0);
  let q = vec2((lp.x - across * 0.5) / unit, lp.y / unit);
  let aa = 1.2 / unit;
  let lamp = vec2(0.0, deep / unit);
  // the floor runs on under both seats, so it is laid in the screen's own frame
  let sp = px / unit + vec2(0.37, 0.11);
  var c = floor_tin(sp, lamp, q, flick);
  c = seat(c, q, m, lamp, flick, aa, seed, gourd_on);
  let hs = fld(vec2(7.5, 3.5));
  // dropped where they were last put down, not in a row with the lamp
  var off = vec2(0.3 * unit, 0.0);
  var side = vec2(0.0, 0.07 * unit);
  if (!upright) { off = vec2(0.0, 0.3 * unit); side = vec2(0.07 * unit, 0.0); }
  c = hosho(c, px, size * 0.5 - off * 1.08 + side, unit, hs.x, seed, 0.0, aa, flick);
  c = hosho(c, px, size * 0.5 + off * 0.9 - side * 0.8, unit, hs.y, seed, 1.0, aa, flick);
  c = lamp_draw(c, px, size * 0.5, unit, seed, flick, aa);
  // the lens's fall-off at the frame's corners
  let e = (px / size - 0.5) * 2.0;
  c *= 1.0 - 0.18 * dot(e, e) * 0.5;
  return vec4(clamp(c, vec3(0.0), vec3(1.0)), 1.0);
}
