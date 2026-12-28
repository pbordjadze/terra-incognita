// The batik (cloth.rs). fs_surface: which dye bath each thread of the cloth was last let into, read from
// the scene (scene.wgsl). fs_main: the cloth as dyed: each bath's colour where the wax kept the later ones
// out, the crackle where the wax broke and dye ran into the cracks, the weave's threads, the dye's
// unevenness and its bleed under a wax edge. p.a = (the cloth's own seed, 0, 0, 0).

@fragment fn fs_surface(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let c = (fc.xy + 0.5) * p.cell;
  return vec4<f32>(textureLoad(src, vec2<i32>(c), 0).r, 0.0, 0.0, 1.0);
}

// The baths, in the order the cloth went into them: the sky's indigo (0..5), then the tea's greens,
// painted on by brush (6..11). The first of each is the undyed cotton, waxed before any bath.
fn bath(n: i32) -> vec3<f32> {
  switch (n) {
    case 0: { return vec3<f32>(0.94, 0.90, 0.78); }
    case 1: { return vec3<f32>(0.76, 0.80, 0.80); }
    case 2: { return vec3<f32>(0.50, 0.60, 0.70); }
    case 3: { return vec3<f32>(0.28, 0.37, 0.53); }
    case 4: { return vec3<f32>(0.15, 0.20, 0.35); }
    case 5: { return vec3<f32>(0.07, 0.09, 0.17); }
    case 6: { return vec3<f32>(0.90, 0.86, 0.60); }
    case 7: { return vec3<f32>(0.70, 0.74, 0.36); }
    case 8: { return vec3<f32>(0.42, 0.57, 0.26); }
    case 9: { return vec3<f32>(0.22, 0.40, 0.19); }
    case 10: { return vec3<f32>(0.11, 0.23, 0.12); }
    default: { return vec3<f32>(0.05, 0.08, 0.06); }
  }
}

fn level(v: f32) -> i32 {
  return clamp(i32(floor(v * 12.0)), 0, 11);
}

// The crackle: where the cooled wax was bent and broke, a network of thin cells, fixed in the cloth.
fn crackle(q: vec2<f32>) -> f32 {
  let i = floor(q);
  let f = fract(q);
  var d1 = 9.0;
  var d2 = 9.0;
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let o = vec2<f32>(f32(x), f32(y));
      let h = vec2<f32>(hash(i + o + p.a.x), hash(i + o + 31.7 + p.a.x));
      let d = length(o + h - f);
      if (d < d1) { d2 = d1; d1 = d; } else if (d < d2) { d2 = d; }
    }
  }
  return d2 - d1;
}

fn vnoise(q: vec2<f32>) -> f32 {
  let i = floor(q);
  let f = fract(q);
  let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), w.x), mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), w.x), w.y);
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let cellq = fc.xy / p.cell;
  // the wax line wavers a little inside a thread, as a tjanting's does
  let wob = (vec2<f32>(vnoise(cellq * 0.35), vnoise(cellq * 0.35 + 9.1)) - 0.5) * 0.9;
  let uv = (cellq + wob) / p.grid;
  let v = textureSampleLevel(src, lin, uv, 0.0).r;
  let n = level(v);
  var c = bath(n);
  // the bath just darker than this one, which ran into the cracks and under the edge
  let darker = select(n + 1, n, n == 5 || n == 11);
  let next = bath(darker);
  // the crackle: dye in the broken wax, most where the wax lay longest (the light baths)
  let lightness = 1.0 - f32(n % 6) / 5.0;
  // (the network bent and broken: its cells warped, its lines thick and thin, some fading out)
  let q = fc.xy / (p.cell * 15.0);
  let warp = (vec2<f32>(vnoise(q * 0.8), vnoise(q * 0.8 + 4.3)) - 0.5) * 1.3;
  let k = crackle(q + warp + (vnoise(q * 4.0) - 0.5) * 0.12);
  let thick = 0.012 + 0.03 * vnoise(q * 1.7 + 2.0);
  let shows = smoothstep(0.3, 0.6, vnoise(q * 0.6 + 8.0));
  var crack = (1.0 - smoothstep(0.0, thick, k)) * shows;
  // a finer crackle where the wax lay thickest, on the first-waxed cotton
  if (n == 0 || n == 6) {
    let q2 = fc.xy / (p.cell * 5.0);
    let k2 = crackle(q2 + (vnoise(q2 * 1.1) - 0.5) * 1.0);
    crack = max(crack, (1.0 - smoothstep(0.0, 0.025, k2)) * 0.5 * smoothstep(0.4, 0.7, vnoise(q2 * 0.4)));
  }
  c = mix(c, next, clamp(crack * (0.15 + 0.85 * lightness), 0.0, 0.85));
  // bleed: the next bath creeping a thread's width under a wax edge
  let edge = fract(v * 12.0);
  c = mix(c, next, smoothstep(0.80, 1.0, edge) * 0.45);
  // the dye taken unevenly: cloudier where the cloth was folded in the bath
  let mott = vnoise(fc.xy / (p.cell * 14.0)) * 0.6 + vnoise(fc.xy / (p.cell * 4.0)) * 0.4;
  c = c * (0.92 + 0.14 * mott);
  // the weave: warp and weft, one thread a cell
  let tx = fract(cellq.x);
  let ty = fract(cellq.y);
  let over = select(ty, tx, (i32(floor(cellq.x)) + i32(floor(cellq.y))) % 2 == 0);
  let thread = 0.94 + 0.08 * sin(over * 3.14159);
  c = c * thread;
  return vec4<f32>(c, 1.0);
}
