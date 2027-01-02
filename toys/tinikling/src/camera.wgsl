// The camera and the projector: the pencil drawing (`tex`: white paper, the graphite grey on it) on a sheet of paper
// under a home 8 mm movie camera, photographed a frame at a time on black-and-white reversal film, and
// the film projected small in a room. What comes from the process, not a filter:
//   the sheet: each drawing a new sheet laid by hand, a little off from the last (p0.xy shift in px,
//     p0.z turn), with its own tooth (p1.x its seed); graphite catches on the tooth's peaks
//   the lens: a small lens on a frame a quarter the size of 16 mm's, so the line is soft (five taps)
//   the film: 8 mm's grain is coarse for the size it's projected at, new in every frame (p0.w), each
//     exposure a little lighter or darker than the last (p1.y), and the film weaves in the gate
//   the gate: its rounded corners, and the projector's lamp falling off toward them
// p1.z: pixels a point; p1.w: 1 for Reduce Motion (no weave, no flicker, grain held).

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.z, 1.0);
  let e = u.p0.w;
  let still = u.p1.w;
  let weave = (vec2<f32>(hash2(vec2<f32>(e, 1.7)), hash2(vec2<f32>(e, 5.3))) - 0.5) * 1.6 * ppp * (1.0 - still);
  let c = size * 0.5;
  let q = px + weave - c;
  let r = u.p0.z;
  let cs = cos(r);
  let sn = sin(r);
  let qs = vec2<f32>(cs * q.x + sn * q.y, -sn * q.x + cs * q.y) + c - u.p0.xy;
  let o = 0.9 * ppp / size;
  let uv0 = qs / size;
  let g = 1.0 - (textureSample(tex, samp, uv0).g * 0.4
        + (textureSample(tex, samp, uv0 + vec2<f32>(o.x, 0.0)).g
         + textureSample(tex, samp, uv0 - vec2<f32>(o.x, 0.0)).g
         + textureSample(tex, samp, uv0 + vec2<f32>(0.0, o.y)).g
         + textureSample(tex, samp, uv0 - vec2<f32>(0.0, o.y)).g) * 0.15);

  // the paper's tooth, fixed to this sheet
  let sd = u.p1.x;
  let tp = qs / ppp;
  let tooth = noise2(tp * 1.2 + vec2<f32>(sd * 17.0, sd * 3.0)) * 0.55
            + noise2(tp * 0.45 + vec2<f32>(sd * 5.0, sd * 11.0)) * 0.3
            + noise2(tp * 0.1 + vec2<f32>(sd, sd * 2.0)) * 0.15;
  let dep = clamp(g * (0.45 + 1.15 * tooth), 0.0, 1.0);

  let uv = px / size;
  let pool = length((uv - vec2<f32>(0.5, 0.45)) * vec2<f32>(1.0, 0.6));
  let lamp = 1.0 - 0.22 * pool * pool;
  let fibre = (noise2(tp * vec2<f32>(0.08, 0.9) + vec2<f32>(sd * 9.0, 0.0)) - 0.5) * 0.03;
  var lum = (0.93 + fibre - 0.86 * dep) * lamp;

  // the exposure, and reversal stock's curve: the blacks deep, the whites a little grey
  lum = clamp(lum * u.p1.y, 0.0, 1.0);
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.7);
  lum = 0.035 + 0.91 * lum;

  // 8 mm's grain: big clumps of silver for the screen, new each frame
  let gs = 1.9 * ppp;
  let cell = floor(px / gs);
  let ef = select(e, 0.0, still > 0.5);
  let gr = hash2(cell + vec2<f32>(ef * 7.13, ef * 3.31)) + hash2(floor(px / (gs * 0.6)) * 1.7 + vec2<f32>(ef * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.075 * (0.3 + 2.0 * lum * (1.0 - lum));

  // dirt: a dark speck in some frames, a white one where the emulsion was scratched
  for (var i = 0; i < 3; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (1.5 + 3.5 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let d = length(px - at) / rad;
    let on = select(0.0, 1.0, h > 0.8) * (1.0 - still);
    let dark = select(0.2, 1.6, i == 2);
    lum = mix(lum, lum * dark, on * clamp(1.5 - d, 0.0, 1.0));
  }
  // a scratch down the length of the film, for a stretch of frames
  let sk = floor(e / 40.0);
  let sx = hash2(vec2<f32>(sk, 9.1));
  let scratch_on = select(0.0, 1.0, hash2(vec2<f32>(sk, 2.2)) > 0.55) * (1.0 - still);
  let sxp = (sx + 0.002 * sin(uv.y * 30.0 + e * 0.2)) * size.x;
  let scr = clamp(1.0 - abs(px.x - sxp) / (0.6 * ppp), 0.0, 1.0);
  lum = mix(lum, min(lum + 0.25, 1.0), scr * scratch_on * 0.6);

  // the gate: its rounded corners, black; the lamp falls off toward them
  let ar = size.x / size.y;
  let cq = abs(uv - 0.5) * vec2<f32>(ar, 1.0);
  let half = vec2<f32>(ar * 0.5, 0.5);
  let rr = 0.09 * ar;
  let dq = max(cq - (half - vec2<f32>(rr, rr)), vec2<f32>(0.0, 0.0));
  let corner = length(dq) - rr;
  let edge = clamp(1.0 - (corner + 0.004) / (0.006), 0.0, 1.0);
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.7)) * 1.35;
  lum = lum * (1.0 - 0.38 * vig * vig * vig) * edge;
  let col = vec3<f32>(lum * 1.0, lum * 0.99, lum * 0.965);
  return vec4<f32>(col, 1.0);
}
