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

// how much of a card's time its flip takes (the crank's snap is quick, but the eye catches it)
const FLIP: f32 = 0.34;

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
  b = b + max(textureSample(tex, samp, uv + vec2<f32>(h.x, h.y)).r - 0.88, 0.0);
  b = b + max(textureSample(tex, samp, uv + vec2<f32>(-h.x, h.y)).r - 0.88, 0.0);
  b = b + max(textureSample(tex, samp, uv + vec2<f32>(h.x, -h.y)).r - 0.88, 0.0);
  b = b + max(textureSample(tex, samp, uv + vec2<f32>(-h.x, -h.y)).r - 0.88, 0.0);
  return v + b * 0.2;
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
  // the new card falls onto the stop and settles: a jump down that springs back (the judder of the reel)
  let since = max(flip - FLIP * 0.7, 0.0);
  let fall = (1.0 - still) * 6.0 * ppp * exp(-since * 9.0) * cos(since * 20.0);
  var q = vec2<f32>(cs * q0.x + sn * q0.y, -sn * q0.x + cs * q0.y) + c - u.p0.xy * (1.0 - still)
    - vec2<f32>(0.0, fall);

  // the flip: the last card's top let go of the stop, sweeping down out of view; above its edge, the new card
  // (its edge bowed, as a card bent round a drum is, and a little askew, so it reads as a card's edge)
  let ux = px.x / size.x - 0.5;
  let edge = smoothstep(0.0, FLIP, flip) * size.y * 1.05 + (14.0 * (1.0 - 4.0 * ux * ux) + 10.0 * ux * sin(card)) * ppp;
  let old = select(0.0, 1.0, px.y > edge && flip < FLIP);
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
  // its back is dark and its edge throws a soft shadow up onto the new one; the edge itself, the card's
  // cut core, catches the lamp as a fine bright line
  let flipping = select(0.0, 1.0, flip < FLIP);
  let shade = select(1.0, 0.93 + 0.05 * k, old > 0.5);
  let above = max(edge - px.y, 0.0);
  let thrown = 1.0 - 0.3 * exp(-above / (9.0 * ppp)) * select(1.0, 0.0, old > 0.5) * flipping;
  lum = lum * shade * thrown;
  lum = lum + 0.35 * exp(-sq((px.y - edge) / (0.7 * ppp))) * flipping;

  // the card's own print: dust that lay on the negative printing as white specks, and a hairline scratch
  // down the emulsion on some cards, each card its own (the mounted reel was printed card by card)
  let cell_d = floor(q / (9.0 * ppp));
  let dh = hash2(cell_d + vec2<f32>(card * 0.37, card * 0.53));
  let dc = (cell_d + vec2<f32>(0.5 + 0.4 * (hash2(cell_d + card) - 0.5), 0.5)) * 9.0 * ppp;
  let speck = smoothstep(1.2 * ppp, 0.4 * ppp, length(q - dc)) * select(0.0, 1.0, dh > 0.9988);
  lum = lum + speck * 0.55;
  let sc = hash2(vec2<f32>(card * 0.71, 4.0));
  let sx = size.x * (0.12 + 0.76 * hash2(vec2<f32>(card * 1.13, 9.0)));
  let wav = sx + 6.0 * ppp * sin(q.y / (90.0 * ppp) + card);
  let scratch = exp(-sq((q.x - wav) / (0.45 * ppp))) * select(0.0, 1.0, sc > 0.9);
  lum = lum + scratch * 0.16 * (0.6 + 0.4 * noise2(vec2<f32>(q.y / (14.0 * ppp), card)));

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

  // the card's sides: cut a little narrower than the lens's view, the dark of the drum beyond, its cut
  // edge catching the lamp; it shifts with the card as it sits on the drum
  let side = min(q.x, size.x - q.x) - size.x * 0.035;
  let edge_side = exp(-sq(side / (0.9 * ppp))) * 0.3;
  lum = select(lum + edge_side, 0.05 + 0.04 * hash2(vec2<f32>(floor(px.y / (2.3 * ppp)), 1.0)), side < 0.0);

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
