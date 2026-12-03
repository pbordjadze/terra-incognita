// The cut-out pieces moved over the cloth: whale sharks painted on card in the cloth's own paint (the
// back's grey-blue, the chalk spots and pale bars, the ridges), lying in the sea as seen from the stage's
// height and sunk by depth into the painted water, with their fins and tails standing up as pieces of
// their own; the tuna's boil and the spreading slick of their eggs; and rings where something broke the
// surface. `v` is the show's uniform (stage.wgsl); `under` the painted cloth beneath.
const SHARKS: i32 = 13;
const PATCHES: i32 = 4;
const RINGS: i32 = 8;
const SH0: i32 = 4;
const PA0: i32 = 56;
const RI0: i32 = 64;
struct SU { v: array<vec4<f32>, 72> };
@group(0) @binding(0) var<uniform> su: SU;

fn fwd(h: f32) -> vec2<f32> { return vec2<f32>(cos(h), sin(h)); }

// The body's half-width at `a` (0 the nose, 1 the tail's tip), in lengths.
fn body_w(a: f32) -> f32 {
  // the broad flat head, widest just behind it, a long taper to the tail
  let nose = 0.1 * sqrt(clamp(a / 0.035, 0.0, 1.0));
  let taper = 0.112 * pow(1.0 - ss(0.2, 0.86, a), 1.1) + 0.014;
  return min(nose + 0.012 * ss(0.03, 0.15, a), taper) * step(a, 1.0) * step(0.0, a);
}
// The pectoral fin's reach beyond the body, swept back.
fn pec_w(a: f32) -> f32 {
  return 0.085 * ss(0.24, 0.34, a) * (1.0 - ss(0.34, 0.43, a));
}
fn bend(a: f32, tail: f32) -> f32 {
  return 0.06 * a * a * sin(tail * 2.4 - a * 4.5);
}

// A shark's point (along, across) to the screen.
fn on_screen(c: vec2<f32>, len: f32, h: f32, fy: f32, a: f32, v: f32) -> vec2<f32> {
  let f = fwd(h);
  let pl = (0.5 - a) * f + v * vec2<f32>(-f.y, f.x);
  return c + vec2<f32>(pl.x, -pl.y * fy) * len;
}

fn in_tri(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, c: vec2<f32>) -> f32 {
  let e0 = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
  let e1 = (c.x - b.x) * (p.y - b.y) - (c.y - b.y) * (p.x - b.x);
  let e2 = (a.x - c.x) * (p.y - c.y) - (a.y - c.y) * (p.x - c.x);
  let all_pos = e0 >= 0.0 && e1 >= 0.0 && e2 >= 0.0;
  let all_neg = e0 <= 0.0 && e1 <= 0.0 && e2 <= 0.0;
  return select(0.0, 1.0, all_pos || all_neg);
}

// The chalk spots and pale bars of a whale shark's back at (along, across).
fn markings(a: f32, v: f32, seed: f32, len: f32) -> f32 {
  let cs = mix(0.016, 0.03, ss(0.08, 0.3, a));
  let g = vec2<f32>(a / cs, v / cs) + seed * 31.0;
  let id = floor(g);
  let f = fract(g) - 0.5 + (hash22(id) - 0.5) * 0.35;
  let r = 0.2 + 0.1 * hash2(id + 5.0);
  // a pixel in the grid's units: the edge is never sharper than a pixel, and spots too small to paint
  // fade to the pale they would average to
  let pxg = 1.0 / max(len * cs, 1.0);
  let e = max(0.08, pxg * 1.2);
  let there = step(0.18, hash2(id + 2.0));
  let spot = mix(ss(r + e * 0.5, r - e * 0.5, length(f) + (noise2(g * 3.0) - 0.5) * 0.1) * there, 0.16, ss(0.22, 0.45, pxg));
  let bw = max(0.003, 1.0 / max(len, 1.0));
  let bars = ss(bw * 2.5, bw, abs(fract(a / 0.058 + seed) - 0.5) * 0.058) * step(0.24, a) * step(a, 0.86);
  let broken = step(0.35, noise2(vec2<f32>(a * 40.0, v * 60.0)));
  return max(spot, bars * broken * 0.35);
}

// One shark's body over the cloth: (colour, coverage).
fn shark_body(px: vec2<f32>, k: i32, under: vec3<f32>) -> vec4<f32> {
  let a0 = su.v[SH0 + k * 4];
  let b0 = su.v[SH0 + k * 4 + 1];
  let c0 = su.v[SH0 + k * 4 + 2];
  let len = a0.z;
  let fy = max(c0.x, 0.04);
  let d = (px - a0.xy) / len;
  let pl = vec2<f32>(d.x, -d.y / fy);
  let f = fwd(a0.w);
  let u = dot(pl, f);
  let vv = dot(pl, vec2<f32>(-f.y, f.x));
  // hanging head-up to feed, the body falls away below, shortened
  let tilt = b0.w;
  let a = (0.5 - u) / max(1.0 - 0.55 * tilt, 0.3);
  let v = vv - bend(a, b0.y);
  let w = body_w(a);
  let pw = pec_w(a);
  let reach = w + pw;
  let depth = clamp(b0.x + tilt * a * 0.6, 0.0, 1.0);
  let soft = 0.006 + 0.025 * depth;
  let wob = (noise2(vec2<f32>(a * 30.0, v * 30.0) + c0.y * 9.0) - 0.5) * 0.008;
  let cover = ss(reach + soft, reach - soft * 0.3, abs(v) + wob) * step(-0.01, a) * step(a, 1.0) * step(0.002, reach);
  // the open mouth at the front: a wide dark gape rimmed with pale lips
  let gape = b0.z;
  let m = vec2<f32>((a + 0.003 + 0.007 * gape) / (0.007 + 0.013 * gape), v / 0.092);
  let mouth = ss(1.05, 0.95, length(m)) * step(0.05, gape);
  var col = mix(vec3<f32>(0.31, 0.39, 0.48), vec3<f32>(0.25, 0.31, 0.4), a);
  col = mix(col, col * 0.85, step(w, abs(v)));
  let ridge = ss(0.006, 0.0, min(abs(v), abs(abs(v) - 0.045 * (1.0 - a)))) * step(0.15, a) * step(a, 0.85);
  col = mix(col, vec3<f32>(0.44, 0.52, 0.6), ridge * 0.5);
  col = mix(col, vec3<f32>(0.87, 0.89, 0.85), markings(a, v, c0.y, len) * step(abs(v), w * 0.97));
  col = mix(col, vec3<f32>(0.56, 0.62, 0.64), ss(0.7, 1.0, abs(v) / max(w, 0.001)) * 0.35 * step(abs(v), w));
  let lips = ss(0.7, 0.95, length(m));
  col = mix(col, mix(vec3<f32>(0.17, 0.18, 0.22), vec3<f32>(0.7, 0.72, 0.74), lips * 0.8), mouth);
  let brush = bristle(px, vec2<f32>(f.x, -f.y * fy), 14.0, 2.0);
  col = col * (0.9 + 0.2 * brush);
  // sunk into the water by its depth
  col = mix(col, under * vec3<f32>(0.85, 0.97, 1.05), 0.1 + 0.62 * depth);
  var out = vec4<f32>(col, max(cover, mouth));
  // the surface breaking white round a back that is up in it
  let rim = ss(0.0, 0.02, abs(v) - reach) * ss(0.05, 0.02, abs(v) - reach);
  let foam = rim * ss(0.55, 0.75, noise2(vec2<f32>(a * 22.0, v * 40.0) + b0.y)) * (1.0 - ss(0.0, 0.2, b0.x)) * step(a, 0.75);
  let spray = gape * ss(1.6, 1.1, length(m)) * (1.0 - mouth) * step(0.6, noise2(px * 0.15 + b0.y * 3.0));
  let white = max(foam, spray) * step(-0.08, a);
  out = vec4<f32>(mix(out.rgb, vec3<f32>(0.93, 0.95, 0.94), white * (1.0 - out.a)), max(out.a, white * 0.9));
  return out;
}

// A shark's dorsal fin and tail, standing up out of the water when it is near the surface.
fn shark_fins(px: vec2<f32>, k: i32) -> vec4<f32> {
  let a0 = su.v[SH0 + k * 4];
  let b0 = su.v[SH0 + k * 4 + 1];
  let c0 = su.v[SH0 + k * 4 + 2];
  let fin = c0.z * (1.0 - b0.w);
  if (fin <= 0.02) {
    return vec4<f32>(0.0);
  }
  let len = a0.z;
  let fy = max(c0.x, 0.04);
  let t = b0.y;
  let b1 = on_screen(a0.xy, len, a0.w, fy, 0.46, bend(0.46, t));
  let b2 = on_screen(a0.xy, len, a0.w, fy, 0.6, bend(0.6, t));
  let tip = b1 + (b2 - b1) * 1.3 + vec2<f32>(0.0, -0.11 * len * fin);
  var cover = in_tri(px, b1, b2, tip);
  let t1 = on_screen(a0.xy, len, a0.w, fy, 0.88, bend(0.88, t));
  let t2 = on_screen(a0.xy, len, a0.w, fy, 0.97, bend(0.97, t));
  let ttip = t2 + (t2 - t1) * 0.6 + vec2<f32>(0.0, -0.15 * len * fin);
  cover = max(cover, in_tri(px, t1, t2, ttip) * step(0.4, fin));
  if (cover <= 0.0) {
    return vec4<f32>(0.0);
  }
  var col = vec3<f32>(0.27, 0.33, 0.41) * (0.88 + 0.24 * noise2(px * 0.2));
  let sg = px / 6.0 + c0.y * 50.0;
  let sc = fract(sg) - 0.5 - (hash22(floor(sg)) - 0.5) * 0.4;
  let spot = ss(0.3, 0.18, length(sc)) * step(0.6, hash2(floor(sg) + 3.0));
  col = mix(col, vec3<f32>(0.84, 0.86, 0.82), spot * 0.8);
  // the water line along the fin's foot
  let foot = min(abs(px.y - mix(b1.y, b2.y, 0.5)), abs(px.y - mix(t1.y, t2.y, 0.5)));
  col = mix(col, vec3<f32>(0.92, 0.94, 0.93), ss(4.0, 1.0, foot) * 0.8);
  return vec4<f32>(col, cover);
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
    // a fish's leap: a small crown of spray thrown up
    let jp = fp + vec2<f32>(0.0, 0.12);
    let crown = ss(0.06, 0.02, abs(length(jp * vec2<f32>(1.0, 1.8)) - 0.2)) * step(jp.y, 0.02);
    let jump = step(hash2(id + floor(t * 3.0 + h * 8.0)), 0.18 * boil) * crown;
    col = mix(col, vec3<f32>(0.95, 0.96, 0.95), jump);
    a = max(a, max(max(fish, jump), froth * 0.85));
  }
  return vec4<f32>(col, a);
}

fn ring(px: vec2<f32>, k: i32, yh: f32, f: f32) -> f32 {
  let rg = su.v[RI0 + k];
  if (rg.z <= 0.5 || rg.w <= 0.0) {
    return 0.0;
  }
  let fy = max((rg.y - yh) / f, 0.03);
  let d = px - rg.xy;
  let q = length(vec2<f32>(d.x, d.y / fy)) / rg.z;
  let z = (q - 1.0) / 0.05;
  let line = exp(-z * z) * ss(12.0, 40.0, rg.z);
  let broken = step(0.42, noise2(vec2<f32>(atan2(d.y / fy, d.x) * 6.0, rg.z * 0.1)));
  return line * broken * rg.w;
}
