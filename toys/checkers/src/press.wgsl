// The press: one impression of the linoleum block on a sheet of mulberry paper, as Hale Woodruff's Atlanta
// linocuts were printed in black. What is cut here, the same on every print, is the fixed part of the block:
//   the board, a painted plywood board: its light squares cleared to the paper (a ridge or two of lino the
//     gouge left standing, catching ink), its dark squares cut in parallel lines with a V gouge, each square's
//     lines a little differently spaced and angled, as a hand cuts them
//   the frame: a cleared band round the board with one fine line left standing
//   the table: left standing, inked black, with its grain cut out in long lines that wander and break
// and over it the sheet `tex` (print.rs: red cleared, green standing, blue lined) of the caps and the rest.
// Then the printing, new for every print: the block is laid on the paper a little differently (p0.zw, the
// register), rolled with ink by a brayer that leaves faint bands and starves a speck here and there (salt),
// and printed by hand, so an edge is never quite where the cut was. Each print is a new sheet of mulberry
// paper with its own long fibres.
// u.center: the board's middle (px); u.scale: one square (px). p0: angle, print number, register x, y (px).
// p1: pixels a point, 1 for Reduce Motion (every print the same), the lamp on White's seat, on Black's.

fn rot2(v: vec2<f32>, a: f32) -> vec2<f32> {
  let c = cos(a);
  let s = sin(a);
  return vec2<f32>(c * v.x + s * v.y, -s * v.x + c * v.y);
}

// the fixed block's ink at a point of the board's frame (squares)
fn block(b: vec2<f32>, px_sq: f32) -> f32 {
  let aa = 0.8 / px_sq;
  let ab = abs(b);
  let edge = max(ab.x, ab.y);
  if (edge < 4.0) {
    let cell = floor(b + 4.0);
    let f = b + 4.0 - cell;
    let dark = (i32(cell.x + cell.y) & 1) == 1;
    let h = hash2(cell * 1.7 + vec2<f32>(3.1, 7.7));
    if (dark) {
      // parallel V-gouge cuts across the square, its own spacing and angle
      let ang = 0.785 + (h - 0.5) * 0.16;
      let d = vec2<f32>(cos(ang), sin(ang));
      let sp = 0.1 + 0.012 * hash2(cell + vec2<f32>(9.0, 1.0));
      let w = dot(f, d) / sp + 0.4 * noise2(f * 6.0 + cell * 3.0);
      let lw = 0.36 + 0.1 * (noise2(f * vec2<f32>(3.0, 11.0) + cell) - 0.5);
      let fw = fract(w);
      let ln = smoothstep(lw - 0.08, lw, fw) * (1.0 - smoothstep(0.96, 1.0, fw));
      // the square's edge: the cuts stop short, leaving a ragged standing border
      let inner = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y));
      let ragged = 0.035 + 0.025 * noise2(b * 9.0);
      let border = 1.0 - smoothstep(ragged - aa, ragged + aa, inner);
      return max(1.0 - ln, border);
    }
    // a light square: cleared, now and then a ridge the gouge left
    if (h > 0.62) {
      let a0 = vec2<f32>(hash2(cell + vec2<f32>(1.0, 2.0)), hash2(cell + vec2<f32>(5.0, 3.0))) * 0.7 + 0.15;
      let dir = normalize(vec2<f32>(hash2(cell + vec2<f32>(8.0, 8.0)) - 0.5, 0.35));
      let q = f - a0;
      let t = clamp(dot(q, dir), 0.0, 0.18 + 0.2 * h);
      let dd = length(q - dir * t);
      return 1.0 - smoothstep(0.008, 0.008 + aa, dd);
    }
    return 0.0;
  }
  if (edge < 4.3) {
    // the frame: cleared, with a fine line standing a little out from the squares
    let dl = abs(edge - 4.075 - 0.006 * (noise2(b * 7.0) - 0.5));
    return 1.0 - smoothstep(0.014, 0.014 + aa, dl);
  }
  // the table, standing and inked, its grain cut out
  // the grain bends round knots, one or two a plank
  let plank = floor(b.y / 1.7);
  let kx = (hash2(vec2<f32>(plank, 3.0)) - 0.5) * 9.0;
  let ky = (plank + 0.3 + 0.4 * hash2(vec2<f32>(plank, 5.0))) * 1.7;
  let kd = b - vec2<f32>(kx, ky);
  let knot = 0.35 * exp(-dot(kd * vec2<f32>(0.5, 2.2), kd * vec2<f32>(0.5, 2.2)));
  let y = b.y + 0.12 * sin(b.x * 0.7 + plank * 2.3) + 0.08 * noise2(vec2<f32>(b.x * 0.5, b.y * 2.0))
        + knot * sign(kd.y + 0.0001);
  let g = fract(y / 0.15);
  // the lamp over the table lights the end of the side to move (p1.z White's, p1.w Black's): there the
  // gouge cleared the grain wide, so that end prints mostly paper, its grain a few dark streaks
  // (a pool round the mover's seat, not the whole end: the cutter widens the grain's cuts toward its
  // middle, so its edge is a run of lines growing thinner, as a lamp's light is cut in wood or lino)
  let long = max(u.size.x, u.size.y);
  let margin = max((long - 8.0 * u.scale) * 0.5 / max(u.scale, 1.0), 0.5);
  let seat = 4.0 + margin * 0.55;
  let rad = vec2<f32>(6.5, max(margin * 0.95, 2.0));
  let near_w = 1.0 - smoothstep(0.55, 1.05, length((b - vec2<f32>(0.0, seat)) / rad));
  let near_b = 1.0 - smoothstep(0.55, 1.05, length((b + vec2<f32>(0.0, seat)) / rad));
  let pool = max(u.p1.z * near_w, u.p1.w * near_b);
  let row = floor(y / 0.15);
  let thick0 = 0.06 + 0.32 * noise2(vec2<f32>(b.x * 1.3, row * 0.77));
  let thick = mix(thick0, 0.7 + 0.22 * noise2(vec2<f32>(b.x * 0.9, row * 1.31 + 2.0)), pool);
  let lifted = mix(smoothstep(0.35, 0.55, noise2(vec2<f32>(b.x * 2.2, row * 1.9 + 4.0))), 1.0, pool);
  let grain = (1.0 - smoothstep(thick, thick + 0.05, abs(g - 0.5) * 2.0)) * lifted;
  // the planks' joints, cut wide
  let joint = 1.0 - smoothstep(0.02, 0.035, abs(fract(b.y / 1.7 + 0.37) - 0.5) * 1.7);
  // where the table meets the frame, cleared a little irregularly
  let rim = 1.0 - smoothstep(0.0, 0.05 + 0.05 * noise2(b * 4.0), edge - 4.3);
  return 1.0 - max(max(grain, joint), rim);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let ppp = max(u.p1.x, 1.0);
  let still = u.p1.y;
  let n = select(u.p0.y, 7.0, still > 0.5);
  // the hand-printed edge: an impression never quite where the cut was
  let warp = (vec2<f32>(noise2(px / (2.6 * ppp) + vec2<f32>(n * 3.1, 0.0)),
                        noise2(px / (2.6 * ppp) + vec2<f32>(0.0, n * 1.7 + 9.0))) - 0.5) * 1.5 * ppp;
  let q = px + warp - u.p0.zw;
  // the board's frame
  let b = rot2(q - u.center, u.p0.x) / max(u.scale, 1.0);
  var ink = block(b, u.scale);

  // the moving parts, cut for this print
  let s = textureSample(tex, samp, q / u.size);
  // a lined (hatched) tone: fine parallel cuts in screen space
  let hl = fract(dot(q, vec2<f32>(0.7071, -0.7071)) / (3.4 * ppp));
  let hatch = 1.0 - smoothstep(0.42, 0.52, hl);
  ink = ink * (1.0 - s.a) + s.g + s.b * hatch;
  ink = clamp(ink, 0.0, 1.0);

  // the brayer's inking: faint bands across its roll, a starved speck here and there
  let band = noise2(vec2<f32>(q.y / (40.0 * ppp) + n * 0.37, n * 1.3));
  let density = 0.9 + 0.08 * (band - 0.5) * 2.0;
  let cell = floor(q / (1.2 * ppp));
  let thin = smoothstep(0.35, 0.75, noise2(q / (30.0 * ppp) + vec2<f32>(n * 0.71, 2.0)));
  let salt = select(0.0, 1.0, hash2(cell + vec2<f32>(n * 13.7, n * 5.1)) < 0.006 + 0.03 * thin);
  let laid = ink * density * (1.0 - 0.85 * salt);

  // the sheet: cream mulberry paper with long fibres, new each print
  let sp = px / ppp;
  let fib1 = noise2(rot2(sp, 0.4 + n * 0.9) * vec2<f32>(0.035, 0.9) + vec2<f32>(n * 4.0, 0.0));
  let fib2 = noise2(rot2(sp, -0.9 + n * 1.7) * vec2<f32>(0.05, 1.1) + vec2<f32>(0.0, n * 2.0));
  let fibre = smoothstep(0.8, 0.95, fib1) * 0.035 + smoothstep(0.82, 0.96, fib2) * 0.025;
  let tooth = (noise2(sp * 0.9 + vec2<f32>(n, n * 2.0)) - 0.5) * 0.03;
  let paper = vec3<f32>(0.925, 0.895, 0.82) + vec3<f32>(fibre + tooth) - vec3<f32>(0.0, 0.0, fibre * 0.4);
  // the ink: a warm black, thinner where the fibres stand up through it
  let black = vec3<f32>(0.075, 0.065, 0.062) + vec3<f32>(fibre * 0.5);
  var col = mix(paper, black, clamp(laid, 0.0, 1.0));
  // the sheet seen under a lamp
  let uv = px / u.size;
  let vig = length((uv - vec2<f32>(0.5, 0.45)) * vec2<f32>(0.8, 0.6));
  col = col * (1.0 - 0.12 * vig * vig);
  return vec4<f32>(col, 1.0);
}
