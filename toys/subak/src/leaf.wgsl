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
//   p0.y: pixels a point; p0.z: 1 for Reduce Motion; p1.x: 0 while the finger of soot rubs the old year
//   over, top to bottom, 1 while the cloth wipes the new year clean, top to bottom; p1.z: where that
//   pass's edge is down the screen (0..1); p1.y: the year's seed for the leaves' own grain.

fn fibre(q: vec2<f32>, sd: f32) -> f32 {
  // a palm leaf's veins: fine parallel lines along it, each wandering a little, a few stronger ones
  let wander = noise2(vec2<f32>(q.x * 0.003 + sd, q.y * 0.02)) * 3.0;
  let vein = 0.5 + 0.5 * sin(q.y * 2.1 + wander);
  let strong = smoothstep(0.82, 1.0, 0.5 + 0.5 * sin(q.y * 0.37 + wander * 0.5 + sd));
  let mottle = noise2(vec2<f32>(q.x * 0.02 + sd * 3.0, q.y * 0.15));
  return 0.35 * vein + 0.25 * mottle + 0.4 * (1.0 - strong);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p0.y, 1.0);
  let still = u.p0.z;
  let wiping = u.p1.x;
  let front = u.p1.z;
  let uv = px / size;
  let o = ppp / size;
  // the pass of soot or cloth: a ragged edge running down the leaves
  let ragged = front + 0.025 * (noise2(vec2<f32>(px.x / ppp * 0.03, front * 9.0)) - 0.5);
  let above = smoothstep(ragged + 0.02, ragged - 0.02, uv.y);
  let rub = mix(above, 1.0 - above, wiping);
  // the sheet, and its neighbours for the cut's lips and the leaf's shadow and edge
  let c = textureSample(tex, samp, uv);
  let lit = textureSample(tex, samp, uv - o * vec2<f32>(0.8, 0.8)).r;
  let shade = textureSample(tex, samp, uv + o * vec2<f32>(0.8, 0.8)).r;
  let sh = textureSample(tex, samp, uv - o * vec2<f32>(-3.0, 6.0)).b;
  let e1 = textureSample(tex, samp, uv + o * vec2<f32>(0.0, 3.5)).b;
  let e2 = textureSample(tex, samp, uv - o * vec2<f32>(0.0, 3.5)).b;
  let e3 = textureSample(tex, samp, uv + o * vec2<f32>(4.0, 0.0)).b;
  let e4 = textureSample(tex, samp, uv - o * vec2<f32>(4.0, 0.0)).b;

  let q = px / ppp;
  // the table: dark teak under the book, its grain across
  let tg = noise2(vec2<f32>(q.x * 0.01, q.y * 0.004)) * 0.6 + noise2(q * vec2<f32>(0.05, 0.012)) * 0.4;
  var table = vec3<f32>(0.075, 0.048, 0.03) * (0.75 + 0.5 * tg);
  table = table * (1.0 - 0.55 * clamp(sh, 0.0, 1.0));

  // the leaf
  let paper = clamp(c.b, 0.0, 1.0);
  let f = fibre(q, u.p1.y);
  var leaf = vec3<f32>(0.86, 0.74, 0.52) * (0.9 + 0.14 * f);
  // its edges browned and a touch translucent
  let edge = 1.0 - min(min(e1, e2), min(e3, e4));
  leaf = mix(leaf, vec3<f32>(0.55, 0.38, 0.2), clamp(edge, 0.0, 1.0) * 0.55);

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
  leaf = leaf * (1.0 + 0.12 * clamp(-lip, 0.0, 1.0)) * (1.0 - 0.15 * clamp(lip, 0.0, 1.0));
  leaf = mix(leaf, soot, g * 0.93);
  // the next year's leaves: rubbed over black, before the cloth
  leaf = mix(leaf, soot * (0.8 + 0.4 * grain), rub * (0.75 + 0.25 * wipe));

  var col = mix(table, leaf, paper);
  // the lamp over the book
  let pool = length((uv - vec2<f32>(0.45, 0.42)) * vec2<f32>(1.0, 0.55));
  col = col * (1.0 - 0.38 * pool * pool);
  return vec4<f32>(col, 1.0);
}
