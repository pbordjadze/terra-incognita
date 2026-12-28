// The Mutoscope: each picture a silver print on a card, contact-printed from a frame of the camera's wide
// film, the cards mounted round a drum and flipped past a stop by a hand crank, seen lit by the machine's
// lamp through one lens in a hood. What comes from the process, not a filter:
//   the print: a contact print keeps the wide negative's fine grain; a silver print's warm black and the
//     card's cream; its curve, the shadows blocked a little and the highlights spread (halation round the
//     glints)
//   the card: mounted on the drum by hand, each sits a little differently (p0.xy shift in px, p0.z turn)
//     and was printed a little lighter or darker (p1.y); bent against the stop, its top nearer the lamp
//   the flip: as the crank turns, the card in view lets go of the stop and snaps away, the next one
//     falling into its place from the top (p1.x: how far through its time the card is, 0..1)
//   the lamp and the hood: a pool of light on the card, dark round the edge of the lens's view
// p0.w: the card's number; p1.z: pixels a point; p1.w: 1 for Reduce Motion (no flip, no shift).

fn sq(x: f32) -> f32 { return x * x; }

fn print_of(q: vec2<f32>, size: vec2<f32>, ppp: f32) -> f32 {
  let uv = q / size;
  let d = 0.9 * ppp / size;
  // the lens: a little soft
  var v = textureSample(tex, samp, uv).r * 0.4;
  v = v + textureSample(tex, samp, uv + vec2<f32>(d.x, 0.0)).r * 0.15;
  v = v + textureSample(tex, samp, uv - vec2<f32>(d.x, 0.0)).r * 0.15;
  v = v + textureSample(tex, samp, uv + vec2<f32>(0.0, d.y)).r * 0.15;
  v = v + textureSample(tex, samp, uv - vec2<f32>(0.0, d.y)).r * 0.15;
  // halation: light spreading in the emulsion round what is brightest
  let h = 5.0 * ppp / size;
  var b = 0.0;
  b = b + max(textureSample(tex, samp, uv + vec2<f32>(h.x, h.y)).r - 0.8, 0.0);
  b = b + max(textureSample(tex, samp, uv + vec2<f32>(-h.x, h.y)).r - 0.8, 0.0);
  b = b + max(textureSample(tex, samp, uv + vec2<f32>(h.x, -h.y)).r - 0.8, 0.0);
  b = b + max(textureSample(tex, samp, uv + vec2<f32>(-h.x, -h.y)).r - 0.8, 0.0);
  return v + b * 0.35;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.z, 1.0);
  let still = u.p1.w;
  let card = u.p0.w;
  let flip = mix(u.p1.x, 1.0, still);
  let c = size * 0.5;

  // the card in view, as it sits on the drum
  let q0 = px - c;
  let r = u.p0.z * (1.0 - still);
  let cs = cos(r);
  let sn = sin(r);
  var q = vec2<f32>(cs * q0.x + sn * q0.y, -sn * q0.x + cs * q0.y) + c - u.p0.xy * (1.0 - still);

  // the flip: the last card's top let go of the stop, sweeping down out of view; above its edge, the new card
  let edge = smoothstep(0.0, 0.22, flip) * size.y * 1.05;
  let old = select(0.0, 1.0, px.y > edge && flip < 0.22);
  // the leaving card, bent away: what is left of it squeezed toward its foot
  let k = clamp((px.y - edge) / max(size.y - edge, 1.0), 0.0, 1.0);
  let q_old = vec2<f32>(q.x, mix(edge * 0.85, size.y, k));
  q = mix(q, q_old, old);
  var lum = print_of(q, size, ppp);
  // what the scene says of the surface here: its grit (sand, rock, wool) and its sparkle (gold, wet steel,
  // water): a photograph's detail at the scale of the grain the lens resolves
  let mat = textureSample(tex, samp, q / size);
  let fine = hash2(floor(q / (1.1 * ppp)) + vec2<f32>(3.7, 1.1));
  let clump = noise2(q / (3.5 * ppp) + vec2<f32>(9.0, 2.0));
  lum = lum + (fine * 0.6 + clump * 0.4 - 0.5) * mat.g * 0.32;
  let tw = hash2(floor(q / (1.4 * ppp)) + vec2<f32>(card * 0.61, card * 1.27));
  lum = lum + smoothstep(0.35, 1.0, mat.b) * smoothstep(0.93, 0.995, tw) * 0.9;
  // its back is dark and its edge throws a shadow on the new one
  let shade = select(1.0, 0.93 + 0.05 * k, old > 0.5);
  let lip = 1.0 - 0.5 * exp(-abs(px.y - edge) / (2.0 * ppp)) * select(0.0, 1.0, flip < 0.22);
  lum = lum * shade * lip;

  // the print's exposure and curve: blacks blocked a little, the middle opened
  lum = clamp(lum * u.p1.y * 1.1, 0.0, 1.2);
  lum = smoothstep(0.03, 1.02, lum);
  lum = pow(lum, 0.9);

  // the card's paper and the print's fine grain, fixed to this card
  let tp = q / ppp;
  let fibre = (noise2(tp * vec2<f32>(0.06, 0.7) + vec2<f32>(card * 3.1, 0.0)) - 0.5) * 0.03;
  let cell = floor(q / (0.8 * ppp));
  let grain = (hash2(cell + vec2<f32>(card * 1.37, card * 0.71)) - 0.5) * 0.07 * (0.3 + 2.0 * lum * (1.0 - lum));
  lum = lum + fibre + grain * (1.0 - 0.5 * still);

  // the card bent against the stop: its top a little nearer the lamp; the lamp's pool
  let uv = px / size;
  let bend = 1.06 - 0.12 * uv.y;
  let pool = length((uv - vec2<f32>(0.5, 0.42)) * vec2<f32>(1.0, 0.6));
  lum = lum * bend * (1.0 - 0.35 * pool * pool);

  // above the card in view, the edges of the cards waiting behind it on the drum, fanned where it is bent
  // away from them; and the brass stop that holds its top edge until the crank lets it go
  let bow = 1.0 - sq((uv.x - 0.5) * 2.0);
  let top = size.y * 0.052 + 5.0 * ppp * bow + u.p0.y * (1.0 - still);
  let behind = (top - px.y) / (2.3 * ppp);
  let edge_lit = select(0.1, 0.62 - 0.03 * behind, fract(behind + 0.15 * uv.x) < 0.45);
  let stack = max(edge_lit, 0.06) * (0.85 + 0.15 * hash2(vec2<f32>(floor(behind), card)));
  lum = select(lum, stack, px.y < top);
  // the card's own top edge, cut and a little worn, catching the lamp
  lum = lum + 0.25 * exp(-sq((px.y - top) / (0.8 * ppp)));
  let stop_x = abs(px.x - size.x * 0.5) / (16.0 * ppp);
  let in_stop = stop_x < 1.0 && px.y < top + 6.0 * ppp;
  let stop_lum = 0.32 + 0.4 * exp(-sq((stop_x + 0.35) * 3.0)) - 0.15 * smoothstep(0.7, 1.0, stop_x);
  lum = select(lum, stop_lum, in_stop);

  // the hood: the lens's view rounds off into the dark of the machine
  let e = abs(uv - 0.5) * 2.0;
  let corner = pow(pow(e.x, 6.0) + pow(e.y * 0.98, 6.0), 1.0 / 6.0);
  let hood = 1.0 - smoothstep(0.86, 1.02, corner);
  lum = lum * hood;

  // a silver print: warm black, cream paper
  let ink = vec3<f32>(0.075, 0.058, 0.045);
  let paper = vec3<f32>(0.95, 0.91, 0.82);
  let l = clamp(lum, 0.0, 1.1);
  let col = mix(ink, paper, l) * (0.15 + 0.85 * hood) + vec3<f32>(0.004, 0.003, 0.002);
  return vec4<f32>(col, 1.0);
}
