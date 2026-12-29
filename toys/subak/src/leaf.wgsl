// The leaves on the table: lontar palm leaf, boiled and dried and pressed, the colour of old ivory
// (gading), its fibres running the length of the leaf; the drawing cut into it with the knife (`tex.r`, the
// grooves; `tex.g`, the soot caught beside them; `tex.b`, the leaf itself, its cord holes punched out).
// What comes from the process, not a filter:
//   the rubbing: burnt candlenut ground in coconut oil is rubbed over the whole leaf with a finger, then
//     wiped off with a cloth: black stays in the grooves, a grey film is left in the leaf's grain, heavier
//     where the cloth passed lightly (the wipe, new for every drawing: p0.x its seed)
//   the cut: a groove has a lit lip and a shadowed one under a lamp from the upper left; the oil darkens
//     the leaf a little at the cut's edge
//   the leaf: its fibres, a ribbed sheen along them, its edges browner, a little shadow on the table
//   p0.y: pixels a point; p0.z: 1 for Reduce Motion; p1.x: the height of the band of soot passing down
//   the book between years (0: none), p1.z: where its lower edge is down the screen (0..1): the finger
//   rubbing the soot on below it, the cloth wiping it off above; p1.y: the year's seed for the leaves' grain.
//   A cut on the bare table (a touch that missed the leaves) catches the lamp: a glint.

fn fibre(q: vec2<f32>, sd: f32) -> f32 {
  // a palm leaf's veins: fine dark threads along it at uneven spacing, each wandering a little, a few
  // stronger; between them the leaf mottled and blotched as dried palm is, never an even ribbing
  let wander = noise2(vec2<f32>(q.x * 0.003 + sd, q.y * 0.02)) * 3.0;
  let line = 0.5 + 0.5 * sin(q.y * 1.3 + wander + 2.0 * noise2(vec2<f32>(q.x * 0.001, q.y * 0.3)));
  let vein = smoothstep(0.88, 1.0, line);
  let strong = smoothstep(0.93, 1.0, 0.5 + 0.5 * sin(q.y * 0.37 + wander * 0.5 + sd));
  let mottle = noise2(vec2<f32>(q.x * 0.01 + sd * 3.0, q.y * 0.08));
  let blotch = noise2(q * 0.012 + vec2<f32>(sd, sd * 0.7));
  return clamp(0.5 + 0.3 * mottle + 0.25 * blotch - 0.3 * vein - 0.3 * strong, 0.0, 1.0);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p0.y, 1.0);
  let still = u.p0.z;
  let wiping = u.p1.x;
  let front = u.p1.z;
  let uv = px / size;
  let o = ppp / size;
  // the band of soot: ragged at both edges, rubbed on at its lower one, wiped off at its upper
  var rub = 0.0;
  if (wiping > 0.0) {
    let lo = front + 0.03 * (noise2(vec2<f32>(px.x / ppp * 0.03, front * 9.0)) - 0.5);
    let hi = front - wiping + 0.04 * (noise2(vec2<f32>(px.x / ppp * 0.021 + 5.0, front * 7.0)) - 0.5);
    rub = smoothstep(lo + 0.012, lo - 0.012, uv.y) * smoothstep(hi - 0.03, hi + 0.03, uv.y);
  }
  // the sheet, and its neighbours for the cut's lips and the leaf's shadow and edge
  let c = textureSample(tex, samp, uv);
  let lit = textureSample(tex, samp, uv - o * vec2<f32>(0.8, 0.8)).r;
  let shade = textureSample(tex, samp, uv + o * vec2<f32>(0.8, 0.8)).r;
  let sh = textureSample(tex, samp, uv - o * vec2<f32>(-1.5, 3.0)).b;
  let e1 = textureSample(tex, samp, uv + o * vec2<f32>(0.0, 1.8)).b;
  let e2 = textureSample(tex, samp, uv - o * vec2<f32>(0.0, 1.8)).b;
  let e3 = textureSample(tex, samp, uv + o * vec2<f32>(2.0, 0.0)).b;
  let e4 = textureSample(tex, samp, uv - o * vec2<f32>(2.0, 0.0)).b;

  let q = px / ppp;
  // the table: dark teak under the book, its grain across
  let tg = noise2(vec2<f32>(q.x * 0.01, q.y * 0.004)) * 0.6 + noise2(q * vec2<f32>(0.05, 0.012)) * 0.4;
  var table = vec3<f32>(0.075, 0.048, 0.03) * (0.75 + 0.5 * tg);
  table = table * (1.0 - 0.4 * clamp(sh, 0.0, 1.0));

  // the leaf
  let paper = clamp(c.b, 0.0, 1.0);
  let f = fibre(q, u.p1.y);
  // dried lontar: a pale straw, a little grey-green in its blotches, matte (no sheen to it)
  let straw = mix(vec3<f32>(0.80, 0.75, 0.60), vec3<f32>(0.87, 0.80, 0.63), f);
  var leaf = mix(straw, vec3<f32>(0.74, 0.73, 0.58), 0.25 * clamp(1.0 - 2.0 * f, 0.0, 1.0));
  // its edges browned unevenly, as a dried leaf's are
  let edge = 1.0 - min(min(e1, e2), min(e3, e4));
  let brown = 0.25 + 0.4 * noise2(q * 0.05 + vec2<f32>(u.p1.y, 0.0));
  leaf = mix(leaf, vec3<f32>(0.58, 0.45, 0.28), clamp(edge, 0.0, 1.0) * brown);

  // the rubbing and the wiping: a film of soot in the grain, swept by the cloth along the leaf
  let ws = u.p0.x;
  let wipe = noise2(vec2<f32>(q.x * 0.006 + ws * 1.7, q.y * 0.05 + ws * 0.3));
  let grain = clamp(0.62 - f, 0.0, 1.0);
  let film = (0.05 + 0.16 * wipe * wipe) * grain + 0.05 * wipe * wipe;
  let soot = vec3<f32>(0.07, 0.055, 0.045);
  leaf = mix(leaf, soot, clamp(film + c.g * 0.55, 0.0, 0.85));
  // the cut: the groove full of black, a bright lip toward the lamp, a dark one away
  let g = clamp(c.r, 0.0, 1.0);
  let lip = clamp(lit - c.r, 0.0, 1.0) - clamp(shade - c.r, 0.0, 1.0);
  // (a cut in palm leaf has no bright lip, unlike metal: only a soft shadow on its far side)
  leaf = leaf * (1.0 - 0.1 * clamp(lip, 0.0, 1.0));
  leaf = mix(leaf, soot, g * 0.93);
  // the next year's leaves: rubbed over black, before the cloth
  leaf = mix(leaf, soot * (0.8 + 0.4 * grain), rub * (0.8 + 0.2 * wipe));

  // a cut that missed the leaves glints on the table
  table = table + vec3<f32>(0.42, 0.33, 0.2) * g * (1.0 - paper);
  var col = mix(table, leaf, paper);
  // the lamp over the book
  let pool = length((uv - vec2<f32>(0.45, 0.42)) * vec2<f32>(1.0, 0.55));
  col = col * (1.0 - 0.38 * pool * pool);
  return vec4<f32>(col, 1.0);
}
