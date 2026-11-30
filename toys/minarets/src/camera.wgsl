// The camera and the projector: the pencil sheet (`tex`: its alpha the graphite) lying on the floor under
// a 16 mm camera, photographed one exposure at a time on black-and-white reversal film, and the film
// projected. What comes from the process, not a filter:
//   the sheet: each drawing is a new sheet of paper, laid by hand with no pegs, so it sits a little
//     differently under the lens (p0.xy: shift in px, p0.z: turn) and has its own tooth (p1.x: its seed);
//     graphite catches on the paper's tooth, densest on its peaks
//   the lamps: two lamps over the floor, a warm pool of light, fading to the corners
//   the camera: a spring-wound Cine-Kodak Special stopped a frame at a time, so each exposure (p0.w) is a
//     little lighter or darker than the last (p1.y), and the film sits a little differently in the gate
//   the film: reversal stock's S-shaped curve, its grain new in every frame, a speck of dirt now and then
//   the projector: its tungsten lamp's warmth and its fall-off at the corners
// p1.z: pixels a point; p1.w: 1 for Reduce Motion (the camera holds still: no weave, no flicker).

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.z, 1.0);
  let e = u.p0.w;
  let still = u.p1.w;
  let weave = (vec2<f32>(hash2(vec2<f32>(e, 1.7)), hash2(vec2<f32>(e, 5.3))) - 0.5) * 0.9 * ppp * (1.0 - still);
  let c = size * 0.5;
  let q = px + weave - c;
  let r = u.p0.z;
  let cs = cos(r);
  let sn = sin(r);
  let qs = vec2<f32>(cs * q.x + sn * q.y, -sn * q.x + cs * q.y) + c - u.p0.xy;
  let g = textureSample(tex, samp, qs / size).a;

  // the paper's tooth, fixed to this sheet
  let sd = u.p1.x;
  let tp = qs / ppp;
  let tooth = noise2(tp * 1.4 + vec2<f32>(sd * 17.0, sd * 3.0)) * 0.55
            + noise2(tp * 0.5 + vec2<f32>(sd * 5.0, sd * 11.0)) * 0.3
            + noise2(tp * 0.11 + vec2<f32>(sd, sd * 2.0)) * 0.15;
  let dep = clamp(g * (0.35 + 1.25 * tooth), 0.0, 1.0);

  // the paper under the lamps
  let uv = px / size;
  let pool = length((uv - vec2<f32>(0.52, 0.4)) * vec2<f32>(1.0, 0.62));
  let lamp = 1.0 - 0.3 * pool * pool;
  // the fibres of the sheet itself, faint
  let fibre = (noise2(tp * vec2<f32>(0.08, 0.9) + vec2<f32>(sd * 9.0, 0.0)) - 0.5) * 0.025;
  var lum = (0.95 + fibre - 0.82 * dep) * lamp;

  // the exposure, the stock's curve
  lum = clamp(lum * u.p1.y, 0.0, 1.0);
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.55);

  // grain: clumps of silver, new each frame, strongest in the middle greys
  let cell = floor(px / (1.15 * ppp));
  let gr = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.055 * (0.35 + 2.0 * lum * (1.0 - lum)) * (1.0 - 0.6 * still);

  // dirt on the film: a dark speck in some frames, a hair caught in the gate for a few
  for (var i = 0; i < 2; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (1.2 + 2.8 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let d = length(px - at) / rad;
    let on = select(0.0, 1.0, h > 0.82) * (1.0 - still);
    lum = mix(lum, lum * 0.25, on * clamp(1.5 - d, 0.0, 1.0));
  }
  // a hair caught at the edge of the gate for a few frames: rare, somewhere new each time, curling in
  let hk = floor(e / 9.0);
  let hair_on = select(0.0, 1.0, hash2(vec2<f32>(hk, 3.1)) > 0.93) * (1.0 - still);
  let side = select(0.0, 1.0, hash2(vec2<f32>(hk, 6.1)) > 0.5);
  let inx = mix(uv.x, 1.0 - uv.x, side);
  let y0 = 0.15 + 0.7 * hash2(vec2<f32>(hk, 1.3));
  let hy = uv.y - y0 - 0.03 * sin(inx * 40.0 + hk) - 0.25 * inx * inx;
  let hair = clamp(1.0 - abs(hy) * size.y / (0.7 * ppp), 0.0, 1.0) * select(0.0, 1.0, inx < 0.1);
  lum = mix(lum, lum * 0.3, hair * hair_on);

  // the projector
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.75)) * 1.3;
  lum = lum * (1.0 - 0.32 * vig * vig * vig);
  let col = vec3<f32>(lum, lum * 0.985, lum * 0.955) + vec3<f32>(0.012, 0.012, 0.012);
  return vec4<f32>(col, 1.0);
}
