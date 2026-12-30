// The Kinetoscope: the sheet as a 35 mm positive on a loop of nitrate film, run past a lamp under a
// magnifying lens and seen through the peephole. The emulsion's grain new each frame (40 a second); the
// film's characteristic curve, hard in the shadows; the incandescent lamp's warm light through the print;
// the loop's own dirt (the same specks come round every loop, as on an endless band), its scratches, a
// gentle unsteadiness in the gate, the lens's falling-off to the edge, and the splice going by once a loop.
// u.p0: gate weave (px x, y), the frame's place in the loop, its density; u.p1: points' pixels, reduce
// motion, the splice (0..1 as it passes), 0.

fn h1(x: f32) -> f32 { return fract(sin(x * 91.3458) * 47453.5453); }

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let ppp = u.p1.x;
  let still = u.p1.y;
  let frame = u.p0.z;
  let uv = (px + u.p0.xy) / u.size;
  var e = textureSampleLevel(tex, samp, clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).r;
  // halation: the film of 1894 had no backing to stop it, so light that went through the emulsion
  // reflected back off the far side of the nitrate base (about 0.13 mm thick) and exposed it again in a
  // ring round every bright place: totally reflected beyond 42 degrees (glass-like base, n 1.5), a ring
  // 2 x 0.13 mm x tan 42 = 0.23 mm out. The frame's short side (3/4 in, 19 mm) is the screen's width.
  let ring = 0.0119 * u.size.x;
  var halo = 0.0;
  let spin = h1(dot(px, vec2<f32>(0.173, 0.311)) + frame * 0.37) * 6.2831853;
  for (var k = 0; k < 12; k = k + 1) {
    let a = spin + f32(k) * 0.5235988;
    let r = ring * select(1.0, 1.7, (k & 1) == 1);
    let w = select(1.0, 0.55, (k & 1) == 1);
    let q = (px + u.p0.xy + vec2<f32>(cos(a), sin(a)) * r) / u.size;
    halo = halo + w * textureSampleLevel(tex, samp, clamp(q, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).r;
  }
  e = e + 0.085 * halo / 9.3;
  // the print's curve: a deep toe, a soft shoulder
  e = clamp(e * u.p0.w, 0.0, 1.0);
  // a toe that holds the deep gaps black, a shoulder that rolls the sky off to the clear base
  e = 1.0 - pow(1.0 - e, 1.6);
  e = smoothstep(0.03, 1.02, e);
  // grain at the film's own size: silver clumps of 12 to 20 microns in a fast emulsion, on a frame
  // 19 mm across, are about the screen's width / 1270 (a pixel, near enough, on a phone), clumping
  // again at a few times that; new every frame, strongest in the middle tones
  let grain = max(u.size.x / 1270.0, 0.75);
  let g = px / grain;
  let n = noise2(g + vec2<f32>(frame * 17.31, frame * 7.77)) - 0.5;
  let n2 = noise2(g * 0.38 + vec2<f32>(frame * 3.1, frame * 11.9)) - 0.5;
  e = e + (n * 0.13 + n2 * 0.08) * (0.35 + 0.65 * (1.0 - abs(e - 0.45) * 1.4)) * (1.0 - still * 0.6);
  // the loop's dirt: on a positive, dust prints white; a few specks and a hair a frame, the same each loop
  let pt = px / ppp;
  let w = u.size / ppp;
  for (var k = 0; k < 5; k = k + 1) {
    let s = frame * 13.0 + f32(k) * 3.7;
    let c = vec2<f32>(h1(s), h1(s + 1.3)) * w;
    let r = 0.6 + 2.2 * h1(s + 2.1) * h1(s + 2.9);
    let d = length(pt - c);
    if (h1(s + 4.4) < 0.45) {
      e = mix(e, 0.96, smoothstep(r + 0.6, r, d) * 0.85);
    }
  }
  let hs = frame * 5.0 + 0.5;
  if (h1(hs) < 0.08) {
    // a hair across the gate: a dark curl (it lies on the print)
    let c = vec2<f32>(h1(hs + 1.0), h1(hs + 2.0)) * w;
    let a = h1(hs + 3.0) * 6.28;
    let dir = vec2<f32>(cos(a), sin(a));
    let rel = pt - c;
    let along = dot(rel, dir);
    let side = dot(rel, vec2<f32>(-dir.y, dir.x)) - 6.0 * sin(along * 0.08);
    if (abs(along) < 40.0) {
      e = mix(e, 0.05, smoothstep(0.9, 0.2, abs(side)) * 0.7);
    }
  }
  // scratches the loop has worn, running down the film, wandering a little
  for (var k = 0; k < 2; k = k + 1) {
    let x = (0.2 + 0.6 * h1(f32(k) * 9.1)) * w.x + 3.0 * sin(pt.y * 0.01 + f32(k) + frame * 0.002);
    let on = smoothstep(0.8, 0.15, abs(pt.x - x)) * step(0.35, h1(floor(frame / 9.0) + f32(k) * 3.0));
    e = mix(e, 0.85, on * 0.12);
  }
  // the splice: a band of thicker film crossing once a loop
  let sp = u.p1.z;
  if (sp > 0.0) {
    let y = (1.0 - sp) * w.y;
    e = e * (1.0 - 0.45 * smoothstep(5.0, 0.0, abs(pt.y - y)));
  }
  // the lens and the peephole: the light falls off toward the edges, and the corners go dark
  let c = (uv - vec2<f32>(0.5)) * vec2<f32>(u.size.x / u.size.y, 1.0) * 2.0;
  let v = 1.0 - 0.16 * dot(c, c);
  e = clamp(e, 0.0, 1.0) * clamp(v, 0.0, 1.0);
  // the lamp's warm light through the silver
  let warm = vec3<f32>(1.0, 0.95, 0.86);
  let col = pow(vec3<f32>(e), vec3<f32>(1.0, 1.03, 1.1)) * warm;
  return vec4<f32>(col, 1.0);
}
