// The puppet set as the camera photographs it, one photograph at a time (set.rs): a painted sky cloth at
// the back with the sun a lamp behind it, painted flats of far dunes, the near dune of real sand piled on
// the table to a crest, the beetle (a carved and lacquered puppet: its body here, its legs, drops and the
// fog's drops in paint.rs's shapes), and gauze hung in front for the fog, slid along a little each
// photograph. Then the film: grain, the lamps' small differences from one photograph to the next, the
// gate's weave, the lens's falloff.
//
// u.time: the photograph's number. u.scale: the beetle's length (px). u.center: its middle (px).
// p0: its angle (radians, head down positive), its belly (0 empty .. 1 full), the sun's height (degrees),
//     the fog (0..1).
// p1: the gust (0..1), how far the fog has blown (lengths), its slip (0..1), the lamps (0 dark .. 1 up).

const CREST: f32 = 0.5;
const HORIZON: f32 = 0.37;

fn sq(x: f32) -> f32 { return x * x; }

fn fbm(p: vec2<f32>) -> f32 {
  return noise2(p) * 0.55 + noise2(p * 2.07 + vec2<f32>(3.1, 1.7)) * 0.3 + noise2(p * 4.3 + vec2<f32>(7.7, 2.3)) * 0.15;
}

// The near dune's height (px from the top) at x: a gentle windward side up from the left to the crest,
// a steep slip face down to the right.
fn dune_y(x: f32) -> f32 {
  let w = u.size.x;
  let h = u.size.y;
  let d = x - w * 0.5;
  let k = w * 0.06;
  // the windward side's gentle slope and the slip face at the sand's angle of repose, joined round
  let s1 = 0.22;
  let s2 = 0.67;
  let y = h * CREST + (s2 - s1) * 0.5 * d + (s1 + s2) * 0.5 * (sqrt(d * d + k * k) - k);
  return y;
}

fn sky(px: vec2<f32>, sun: f32, fog: f32) -> vec3<f32> {
  let h = u.size.y;
  let horizon = h * HORIZON;
  let t = clamp(px.y / horizon, 0.0, 1.2);
  let day = smoothstep(-5.0, 18.0, sun);
  let top = mix(vec3<f32>(0.16, 0.19, 0.27), vec3<f32>(0.42, 0.55, 0.68), day);
  let low = mix(vec3<f32>(0.62, 0.48, 0.44), vec3<f32>(0.86, 0.78, 0.64), day);
  var c = mix(top, low, pow(t, 1.6));
  // the lamp behind the cloth: the sun, low in the east (to the right)
  let sp = vec2<f32>(u.size.x * 0.8, horizon - sun * h * 0.012);
  let r = length(px - sp) / (u.size.x * 0.06);
  let glow = exp(-r * r * 0.35) * 0.6 + exp(-r * 0.55) * 0.3;
  let disc = smoothstep(1.02, 0.96, r);
  let warm = vec3<f32>(1.0, 0.72, 0.42);
  c += warm * glow * (0.35 + 0.65 * day) * (1.0 - 0.55 * fog) * step(-3.5, sun);
  c = max(c, vec3<f32>(1.25, 1.15, 0.95) * disc * (1.0 - 0.6 * fog) * step(-1.0, sun));
  // the cloth's weave, and its brush
  let weave = (hash2(floor(px / 2.0)) - 0.5) * 0.025 + (fbm(px / vec2<f32>(160.0, 40.0)) - 0.5) * 0.06;
  return c + weave;
}

// The painted flats of the far dunes: two profiles cut from card, each a little paler with distance.
fn flats(px: vec2<f32>, c: vec3<f32>, sun: f32) -> vec3<f32> {
  let h = u.size.y;
  let horizon = h * HORIZON;
  let x = px.x / u.size.x;
  let far = horizon - h * (0.035 + 0.03 * (sin(x * 5.0 + 1.0) * 0.5 + 0.5) + 0.015 * sin(x * 13.0));
  let near = horizon + h * 0.03 - h * (0.05 * (sin(x * 3.3 - 0.4) * 0.5 + 0.5) + 0.02 * sin(x * 9.0 + 2.0));
  let lit = smoothstep(-4.0, 16.0, sun);
  var o = c;
  let farc = mix(vec3<f32>(0.5, 0.4, 0.42), vec3<f32>(0.84, 0.6, 0.45), lit);
  let nearc = mix(vec3<f32>(0.46, 0.33, 0.3), vec3<f32>(0.88, 0.52, 0.32), lit);
  o = mix(o, farc, smoothstep(far - 0.8, far + 0.8, px.y));
  o = mix(o, nearc, smoothstep(near - 0.8, near + 0.8, px.y));
  // the painted card's edge, a darker stroke
  o *= 1.0 - 0.12 * exp(-sq((px.y - near) / 2.0));
  return o;
}

// The near dune: real sand, its grains, the wind's ripples on the windward side, the slip face lit by the
// low sun from the east.
fn sand(px: vec2<f32>, top: f32, sun: f32) -> vec3<f32> {
  let w = u.size.x;
  let d = (px.x - w * 0.5) / w;
  let lit = smoothstep(-4.0, 14.0, sun);
  // the brink runs from the crest down toward the camera: right of it is the slip face
  let bx = w * 0.5 - (px.y - u.size.y * CREST) * 0.55;
  let brink = smoothstep(-1.5, 1.5, px.x - bx);
  let base = mix(vec3<f32>(0.5, 0.33, 0.25), vec3<f32>(0.86, 0.5, 0.28), lit);
  // the slip face faces the sun; the windward side is in its own shade at dawn
  let face = mix(0.72, 1.08, brink);
  var c = base * mix(0.85, face, lit);
  // the crest's sharp line catches the light
  c += vec3<f32>(0.25, 0.18, 0.1) * exp(-sq((px.y - top) / 2.5)) * lit;
  // ripples across the windward side
  let rip = sin((px.x * 0.9 + px.y * 2.6) / (w * 0.012) + fbm(px / 60.0) * 3.0);
  c *= 1.0 + 0.06 * rip * smoothstep(0.0, 0.04, -d);
  // the grains: real sand at the set's scale is a fine dither of light and dark
  let g = hash2(floor(px)) - 0.5;
  let g2 = hash2(floor(px / 3.0) + 17.0) - 0.5;
  c *= 1.0 + g * 0.2 + g2 * 0.12;
  // the dune's foot, deeper in shade
  c *= 1.0 - 0.25 * smoothstep(u.size.y * 0.62, u.size.y * 0.95, px.y) * (1.0 - 0.5 * lit);
  return c;
}

// The beetle's body, carved and lacquered black: an ellipsoid for the wing cases, the belly under it, the
// shield behind its head, the head. Returns its colour and how much of the pixel it covers.
fn part(q: vec2<f32>, c: vec2<f32>, r: vec2<f32>) -> vec3<f32> {
  // (the part's normalised position and whether inside: xy and the edge's distance)
  let p = (q - c) / r;
  return vec3<f32>(p, 1.0 - length(p));
}

// The chisel's planes over the body: a cell of a Voronoi pattern each (its id) and how near its edge.
fn facet(q: vec2<f32>) -> vec3<f32> {
  let sp = q * vec2<f32>(8.0, 11.0);
  let i = floor(sp);
  let f = fract(sp);
  var best = 9.0;
  var second = 9.0;
  var id = vec2<f32>(0.0);
  for (var y: i32 = -1; y <= 1; y = y + 1) {
    for (var x: i32 = -1; x <= 1; x = x + 1) {
      let o = vec2<f32>(f32(x), f32(y));
      let cell = i + o;
      let r = o + vec2<f32>(hash2(cell), hash2(cell + 17.0)) - f;
      let d = dot(r, r);
      if (d < best) {
        second = best;
        best = d;
        id = cell;
      } else if (d < second) {
        second = d;
      }
    }
  }
  return vec3<f32>(id, (sqrt(second) - sqrt(best)) / 8.0);
}

fn beetle(px: vec2<f32>, a: f32, belly: f32, sun: f32) -> vec4<f32> {
  let L = u.scale;
  let d = (px - u.center) / L;
  // into its frame: x toward its tail, y up through its back (the screen's y is down)
  let cs = cos(a);
  let sn = sin(a);
  let wx = d.x;
  let wy = -d.y;
  let q = vec2<f32>(wx * cs + wy * sn, -wx * sn + wy * cs);
  if (abs(q.x) > 0.75 || q.y > 0.45 || q.y < -0.7) {
    return vec4<f32>(0.0);
  }
  let px_l = 1.0 / L;
  // the wing cases: the top half of an ellipse; the belly: the bottom half of another, fuller as it drinks
  let el = part(q, vec2<f32>(0.0, 0.0), vec2<f32>(0.5, 0.26));
  let bl = part(q, vec2<f32>(0.02, 0.0), vec2<f32>(0.42 + 0.04 * belly, 0.035 + 0.5 * belly));
  let pr = part(q, vec2<f32>(-0.5, 0.01), vec2<f32>(0.12, 0.13));
  let hd = part(q, vec2<f32>(-0.63, -0.03), vec2<f32>(0.08, 0.075));
  var cover = 0.0;
  var n = vec3<f32>(0.0, 0.0, 1.0);
  var groove = 0.0;
  var membrane = 0.0;
  let edge = px_l * 3.0;
  // the belly first (under), then the cases over it, then the shield and head in front
  if (q.y < 0.0) {
    let k = smoothstep(0.0, edge / 0.1, bl.z);
    if (k > 0.0) {
      cover = k;
      n = vec3<f32>(bl.x * 0.7, bl.y, sqrt(max(1.0 - dot(bl.xy, bl.xy), 0.0)));
      // the belly's pale joints show between its plates as it fills
      membrane = min(belly * 1.1, 0.8) * smoothstep(0.8, 1.0, abs(sin(q.x * 19.0))) * smoothstep(0.05, 0.4, -bl.y);
    }
  }
  if (q.y >= -0.012) {
    let k = smoothstep(0.0, edge / 0.26, el.z);
    if (k > 0.0) {
      cover = max(cover, k);
      n = mix(n, vec3<f32>(el.x * 0.6, el.y, sqrt(max(1.0 - dot(el.xy, el.xy), 0.0))), k);
      // the grooves along the cases, carved
      groove = smoothstep(0.82, 1.0, abs(sin(el.y * 16.0))) * 0.6 * smoothstep(0.0, 0.2, el.z);
    }
  }
  let kp = smoothstep(0.0, edge / 0.11, pr.z);
  if (kp > 0.0) {
    cover = max(cover, kp);
    n = mix(n, vec3<f32>(pr.x, pr.y, sqrt(max(1.0 - dot(pr.xy, pr.xy), 0.0))), kp);
    groove *= 1.0 - kp;
  }
  let kh = smoothstep(0.0, edge / 0.07, hd.z);
  if (kh > 0.0) {
    cover = max(cover, kh);
    n = mix(n, vec3<f32>(hd.x, hd.y, sqrt(max(1.0 - dot(hd.xy, hd.xy), 0.0))), kh);
  }
  if (cover <= 0.0) {
    return vec4<f32>(0.0);
  }
  // the carver's chisel: the wood cut in small flat planes, each turned a little its own way
  // each plane flat, as the chisel left it: the carved form's normal at the plane's middle, turned a
  // little its own way; only the belly's stretched skin is smooth
  let fc = facet(q);
  let qc = (fc.xy + vec2<f32>(hash2(fc.xy), hash2(fc.xy + 17.0))) / vec2<f32>(8.0, 11.0);
  let ec = qc / vec2<f32>(0.5, 0.26);
  let pc = (qc - vec2<f32>(-0.5, 0.01)) / vec2<f32>(0.12, 0.13);
  let hc = (qc - vec2<f32>(-0.63, -0.03)) / vec2<f32>(0.08, 0.075);
  var nf = vec3<f32>(ec.x * 0.6, ec.y, sqrt(max(1.0 - dot(ec, ec), 0.05)));
  nf = mix(nf, vec3<f32>(pc, sqrt(max(1.0 - dot(pc, pc), 0.05))), kp);
  nf = mix(nf, vec3<f32>(hc, sqrt(max(1.0 - dot(hc, hc), 0.05))), kh);
  let skin = select(0.0, smoothstep(-0.012, -0.04, q.y), q.y < 0.0) * (1.0 - kp) * (1.0 - kh);
  n = mix(nf, n, skin);
  n = vec3<f32>(n.xy + (vec2<f32>(hash2(fc.xy), hash2(fc.xy + 31.0)) - 0.5) * 0.2 * (1.0 - skin), n.z);
  // its normal back to the screen's frame (x right, y up, z to the camera)
  let nn = normalize(vec3<f32>(n.x * cs - n.y * sn, n.x * sn + n.y * cs, n.z));
  // the key lamp is the sun's, low from the right; a cool fill from the left; the camera's eye
  let key = normalize(vec3<f32>(0.75, 0.3 + sun * 0.02, 0.6));
  let fill = normalize(vec3<f32>(-0.6, 0.5, 0.6));
  let eye = vec3<f32>(0.0, 0.0, 1.0);
  let lit = smoothstep(-4.0, 14.0, sun);
  let diff = max(dot(nn, key), 0.0) * (0.25 + 0.75 * lit) + max(dot(nn, fill), 0.0) * 0.25;
  let hk = normalize(key + eye);
  let hf = normalize(fill + eye);
  // black paint brushed on along the body over the wood, and varnish over it: a soft sheen on each plane,
  // broken where the brush left its ridges, and the wood's brown showing at the planes' worn edges
  let brush = fbm(vec2<f32>(q.x * 5.0, q.y * 70.0));
  let wear = smoothstep(0.012, 0.0, fc.z) * smoothstep(0.0, 0.15, el.z + kp + kh);
  // (a satin varnish: broad and soft, not a mirror's glint)
  let spec = (pow(max(dot(nn, hk), 0.0), 7.0) * (0.12 + 0.16 * lit) + pow(max(dot(nn, hf), 0.0), 6.0) * 0.06) * (0.4 + 1.1 * brush);
  var c = vec3<f32>(0.05, 0.04, 0.034) * (0.6 + diff) * (0.85 + 0.3 * brush);
  c = mix(c, vec3<f32>(0.34, 0.22, 0.13) * (0.5 + diff), wear * 0.55);
  c += vec3<f32>(1.0, 0.93, 0.82) * spec * (1.0 - groove);
  c *= 1.0 - groove * 0.7;
  // the belly's plates, browner than the cases, and between them the joints stretched pale and wet
  let under = select(0.0, smoothstep(-0.01, -0.05, q.y) * (1.0 - kp) * (1.0 - kh), q.y < 0.0);
  c = mix(c, vec3<f32>(0.1, 0.065, 0.045) * (0.7 + diff), under * 0.8);
  // a full belly is stretched thin over the water it drank: clear and cool as glass, the sand's light
  // coming through it from below, and its surface inside held level as the body tips (and swaying a little
  // after each photograph, the water settling), the skin above it empty and dark
  let full = under * min(belly, 1.0);
  let depth = 0.035 + 0.5 * belly;
  // the belly's middle and its lowest point, in the screen's frame (lengths, y up)
  let mid = vec2<f32>(0.02 * cs, 0.02 * sn);
  let low = mid.y - sqrt(sq(0.42 * sn) + sq(depth * cs));
  let sway = 0.018 * sin(u.time * 0.31) + 0.01 * sin(u.time * 0.83 + 1.3);
  let level = low + (mid.y - low) * (0.3 + 0.6 * min(belly, 1.0)) + sway * (wx - mid.x) / 0.4 + sway * 0.3;
  let wet_in = smoothstep(level + px_l * 1.5, level - px_l * 1.5, wy);
  let deep = vec3<f32>(0.09, 0.22, 0.26) * (0.6 + 0.7 * diff);
  let through = vec3<f32>(0.62, 0.88, 0.9) * smoothstep(level - 0.02, low, wy) * (0.35 + 0.45 * lit);
  let warm = vec3<f32>(0.95, 0.72, 0.45) * smoothstep(-0.55, -0.95, bl.y) * 0.35 * lit;
  let water = deep + through * 0.75 + warm;
  let empty = vec3<f32>(0.11, 0.08, 0.065) * (0.7 + diff);
  c = mix(c, mix(empty, water, wet_in), full);
  // the water's surface seen through the skin: a bright thin line, brighter where the lamp catches it
  let surface = smoothstep(px_l * 2.5, 0.0, abs(wy - level)) * smoothstep(0.02, 0.12, bl.z);
  c += vec3<f32>(0.85, 0.97, 1.0) * surface * full * 0.9;
  c = mix(c, vec3<f32>(0.8, 0.78, 0.7) * (0.55 + 0.5 * diff), membrane * 0.4 * min(belly * 1.4, 1.0));
  // the glints of the glass: a window of the lamp on its swell, and the sand's light along its rim
  let win = length((bl.xy - vec2<f32>(0.3, -0.38)) / vec2<f32>(0.2, 0.12));
  c += vec3<f32>(1.0, 0.99, 0.96) * smoothstep(1.0, 0.5, win) * full * 1.0;
  let win2 = length((bl.xy - vec2<f32>(-0.45, -0.5)) / vec2<f32>(0.08, 0.06));
  c += vec3<f32>(1.0, 0.99, 0.96) * smoothstep(1.0, 0.4, win2) * full * 0.7;
  c += vec3<f32>(0.75, 0.9, 0.95) * smoothstep(0.1, 0.0, bl.z) * smoothstep(-0.5, -0.9, bl.y) * full * 0.6;
  let wet = (pow(max(dot(nn, hk), 0.0), 24.0) + pow(max(dot(nn, hf), 0.0), 30.0) * 0.5) * under * min(belly * 1.3, 1.0);
  c += vec3<f32>(1.0, 0.97, 0.9) * wet * 1.2;
  return vec4<f32>(c, cover);
}

// The gauze hung for the fog: a fine net, slid along with the wind, thick where it was gathered.
fn gauze(px: vec2<f32>, fog: f32, blown: f32, depth: f32) -> f32 {
  let L = max(u.scale, 1.0);
  let s = vec2<f32>(px.x - blown * L * depth * 0.9, px.y) / (u.size.x * vec2<f32>(0.55, 0.14) * depth);
  let gathered = fbm(s + vec2<f32>(depth * 13.0, 0.0)) * 0.7 + fbm(s * 0.35 + vec2<f32>(depth * 5.0, 3.0)) * 0.3;
  let net = 0.85 + 0.15 * step(0.5, fract(px.x / 3.0 + px.y / 3.0)) * step(0.5, fract(px.x / 3.0 - px.y / 3.0));
  return clamp(smoothstep(0.3, 0.72, gathered) * fog, 0.0, 1.0) * net;
}

fn backdrop(px0: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let frame = u.time;
  // the gate's weave: each photograph a little off the last
  let weave = vec2<f32>(hash2(vec2<f32>(frame, 1.0)) - 0.5, hash2(vec2<f32>(frame, 2.0)) - 0.5) * 1.2;
  let px = px0 + weave;
  let a = u.p0.x;
  let belly = u.p0.y;
  let sun = u.p0.z;
  let fog = u.p0.w;
  let blown = u.p1.y;
  let lamps = u.p1.w;
  var c = flats(px, sky(px, sun, fog), sun);
  // the far gauze veils the sky and the flats
  let veil = vec3<f32>(0.8, 0.79, 0.8) * (0.62 + 0.38 * smoothstep(-5.0, 14.0, sun));
  c = mix(c, veil, min(gauze(px, fog, blown, 1.6) * 0.85 + fog * 0.45, 1.0));
  let top = dune_y(px.x);
  if (px.y > top - 0.7) {
    let s = sand(px, top, sun);
    c = mix(c, s, smoothstep(top - 0.7, top + 0.7, px.y));
  }
  // the beetle's shadow on the sand, thrown left by the lamp low on the right, then the beetle
  let sh = (px - vec2<f32>(u.center.x - u.scale * 0.2, dune_y(u.center.x - u.scale * 0.2))) / (u.scale * vec2<f32>(0.6, 0.07));
  c *= 1.0 - 0.45 * exp(-dot(sh, sh)) * smoothstep(-4.0, 12.0, sun) * step(top, px.y);
  let b = beetle(px, a, belly, sun);
  c = mix(c, b.rgb, b.a);
  // the near gauze, in front of everything, thinner
  c = mix(c, veil * 1.08, gauze(px, fog, blown, 1.0) * 0.55);
  // the key lamp's pool on the set, round the puppet
  let pool = (px - u.center) / (u.size.x * vec2<f32>(0.9, 1.1));
  c *= 0.78 + 0.3 * exp(-dot(pool, pool));
  // the film: grain, the lamps a touch different each photograph, the lens's falloff
  let g = (hash2(floor(px0 / 1.5) + vec2<f32>(frame * 7.0, frame * 3.0)) - 0.5) * 0.07;
  let flicker = 1.0 + (hash2(vec2<f32>(frame, 9.0)) - 0.5) * 0.05;
  let v = (px0 - u.size * 0.5) / u.size;
  let fall = 1.0 - 0.45 * dot(v, v) * 1.6;
  c = (c + g) * flicker * fall * lamps;
  // the stock: blacks a little warm, highs a little cream
  c = pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.08, 1.0, 0.95));
  return vec4<f32>(c, 1.0);
}
