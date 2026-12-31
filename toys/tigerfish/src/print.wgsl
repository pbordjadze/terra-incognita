// The camera and the print: the ink drawing (`tex`: its alpha the ink) lying under a hand-cranked 35 mm
// camera, photographed a frame at a time on negative stock, printed, the print dyed amber as a day scene
// was in 1916, and the print projected. What comes from the process, not a filter:
//   the sheet: each drawing is a new sheet laid on the board by its registration marks, so it sits a little
//     differently under the lens (p0.xy: shift in px, p0.z: turn) and has its own grain of paper (p1.x)
//   the camera: cranked by hand, each exposure (p0.w) a little lighter or darker than the last (p1.y), the
//     film a little differently in the gate
//   the print: a hard, contrasty positive (line drawings were shot for black and white, nothing between),
//     its grain new every frame, then dyed: the whites amber, the blacks left black
//   the print's wear: dust in a few frames (over the sky only), a scratch running down through many
//   the projector: its arc's fall-off at the corners
//   the iris: a 1910s transition, a black circle closing on the fish and opening again (center, scale px)
//   time: a catch's bloom, the exposure a touch fuller for a few frames (kept small: flashes.rs)
//   the evening: as the round's sun goes down the print is dyed from amber towards the orange-rose the period
//     gave sunsets, and printed a little darker (a dye bath changing within one shot is ours)
// p1.z: pixels a point; p1.w: 1 for Reduce Motion (no weave, no flicker), plus twice the evening in 255ths.

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.z, 1.0);
  let e = u.p0.w;
  let q2 = floor(u.p1.w * 0.5 + 0.01);
  let still = clamp(u.p1.w - 2.0 * q2, 0.0, 1.0);
  let dusk = clamp(q2 / 255.0, 0.0, 1.0);
  let weave = (vec2<f32>(hash2(vec2<f32>(e, 1.7)), hash2(vec2<f32>(e, 5.3))) - 0.5) * 1.1 * ppp * (1.0 - still);
  let c = size * 0.5;
  let q = px + weave - c;
  let r = u.p0.z;
  let cs = cos(r);
  let sn = sin(r);
  let qs = vec2<f32>(cs * q.x + sn * q.y, -sn * q.x + cs * q.y) + c - u.p0.xy;
  // ink where the sheet is dark, paper where it was laid white over ink (premultiplied: rgb is colour × alpha)
  let s = textureSample(tex, samp, qs / size);
  let ink = clamp((s.a - s.r) / 0.95, 0.0, 1.0);

  // the paper: smooth board, a faint mottle of its own on each sheet
  let sd = u.p1.x;
  let tp = qs / ppp;
  let mottle = noise2(tp * 0.07 + vec2<f32>(sd * 5.0, sd * 11.0)) * 0.6 + noise2(tp * 0.4 + vec2<f32>(sd * 17.0, sd)) * 0.4;
  // ink lies heavier where the nib dug in, and shows the board where it ran thin
  let dep = clamp(ink * (0.85 + 0.3 * mottle), 0.0, 1.0);
  var lum = 0.93 + (mottle - 0.5) * 0.05 - 0.9 * dep;

  // the exposure, then the hard print's curve
  lum = clamp(lum * u.p1.y * (1.0 + 0.05 * u.time), 0.0, 1.0);
  lum = mix(lum, smoothstep(0.08, 0.88, lum), 0.7);

  // grain: new each frame, strongest in the middle greys
  let cell = floor(px / (1.2 * ppp));
  let gr = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.05 * (0.4 + 2.0 * lum * (1.0 - lum)) * (1.0 - 0.6 * still);

  // dust: a white speck (dirt on the negative prints white) or a dark one (on the print), in some frames
  for (var i = 0; i < 3; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    // (only over the sky and the bank: a speck on the lake read as a drop or a bird)
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), 0.56 * hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (1.0 + 2.5 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let d = length(px - at) / rad;
    let on = select(0.0, 1.0, h > 0.9) * (1.0 - still);
    let spot = on * clamp(1.5 - d, 0.0, 1.0);
    lum = select(mix(lum, lum * 0.2, spot), mix(lum, 1.0, spot), i == 1);
  }
  // a scratch down the print, wandering slowly across, there for a while then gone
  let sk = floor(e / 40.0);
  let s_on = select(0.0, 1.0, hash2(vec2<f32>(sk, 2.7)) > 0.45) * (1.0 - still);
  let sx = (0.1 + 0.8 * hash2(vec2<f32>(sk, 9.1)) + 0.004 * sin(e * 0.3)) * size.x;
  let scr = clamp(1.0 - abs(px.x - sx) / (0.7 * ppp), 0.0, 1.0) * s_on;
  lum = mix(lum, min(lum + 0.35, 1.0), scr * 0.6);

  // the projector
  let uv = px / size;
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.72)) * 1.3;
  lum = lum * (1.0 - (0.36 + 0.2 * dusk) * vig * vig * vig) * (1.0 - 0.14 * dusk);

  // the iris
  let ir = length(px - u.center) - u.scale;
  lum = lum * clamp(1.0 - ir / (3.0 * ppp), 0.0, 1.0);

  // the dye: amber in the whites, the silver's black untouched
  let amber = mix(vec3<f32>(1.0, 0.8, 0.5), vec3<f32>(1.0, 0.65, 0.42), dusk);
  let col = mix(vec3<f32>(lum * 0.9), amber * lum, 0.85) + vec3<f32>(0.01, 0.008, 0.004);
  return vec4<f32>(col, 1.0);
}
