// The phenakistiscope in use: the painted card disc (`tex`, its pictures as the hand left them,
// premultiplied on nothing) spun on its handle before a mirror, and seen in the mirror through its slits.
// What comes from the device, not a filter:
//   the card: cream pasteboard with its fibres; between two looks the disc has turned one picture on, so
//     the card's own grain is never in the same place twice (p1.x, the turn) while the pictures stand
//   the slits: spinning past the eye too fast to see, the rim is a grey smear, darker where the slits are
//     wider; through them the whole picture is dim and warm, and a little darker toward the rim
//   the mirror: old silvering, a little clouded and foxed, and dark round the disc's reflection
//   the looks: one a picture, each the same light within a little (p1.y), never a flash
// p0.xy: the disc's centre (px), p0.z: its radius (px), p0.w: the picture's number; p1.z: pixels a point;
// p1.w: 1 for Reduce Motion (no flutter, the smear held).

fn card(q: vec2<f32>, ppp: f32) -> f32 {
  // pasteboard: long fibres one way, a coarser cloud under them
  let f = noise2(q * vec2<f32>(0.9, 0.12) / ppp) * 0.5 + noise2(q * 0.35 / ppp) * 0.3 + noise2(q * 0.05 / ppp) * 0.2;
  return f;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let c = u.p0.xy;
  let rad = max(u.p0.z, 1.0);
  let ppp = max(u.p1.z, 1.0);
  let still = u.p1.w;
  let d = px - c;
  let r = length(d) / rad;

  // the mirror's glass round the disc: dark, the silvering clouded
  let mq = px / ppp;
  let cloud = noise2(mq * 0.012) * 0.6 + noise2(mq * 0.05) * 0.4;
  let fox = smoothstep(0.82, 0.9, noise2(mq * 0.09 + vec2<f32>(7.0, 3.0)));
  var room = vec3<f32>(0.035, 0.03, 0.028) * (0.7 + 0.6 * cloud) + vec3<f32>(0.02, 0.014, 0.008) * fox;
  // the disc's black back close to the eye, a soft shadow just outside the card's edge
  room = room * (0.55 + 0.45 * smoothstep(1.0, 1.08, r));
  // the lamp the disc is spun by, behind you, faint in the old glass round the disc
  let halo = exp(-max(r - 1.0, 0.0) * 1.6);
  room = room + vec3<f32>(0.075, 0.042, 0.018) * halo * (0.7 + 0.3 * cloud);

  // the card, turned one picture on since the last look
  let t = u.p1.x;
  let cs = cos(t);
  let sn = sin(t);
  let qd = vec2<f32>(cs * d.x - sn * d.y, sn * d.x + cs * d.y);
  let g = card(qd + vec2<f32>(500.0, 300.0), ppp);
  var paper = vec3<f32>(0.9, 0.84, 0.71) * (0.93 + 0.1 * g);

  // the picture on it (its edges found here, before any branch: derivatives need uniform control flow)
  let p = textureSample(tex, samp, px / size);
  let edge = clamp(fwidth(p.a) * 2.2, 0.0, 1.0);
  // watercolour on card: the pigment settles in the card's tooth (granulation), dries unevenly in
  // blooms, and pools darker at the edge of each wash where it dried last
  let qc = qd / ppp;
  let gran = noise2(qc * 0.9 + vec2<f32>(31.0, 17.0));
  let bloom = noise2(qc * 0.045 + vec2<f32>(u.p0.w * 0.37, 5.0)) * 0.6 + noise2(qc * 0.12) * 0.4;
  let sink = (0.86 + 0.12 * g + 0.1 * gran) * (0.9 + 0.2 * bloom) * (1.0 - 0.3 * edge);
  var col = paper * (1.0 - p.a) + p.rgb * sink;

  // the slits' band, spinning: a smear of card and dark
  let band = smoothstep(0.925, 0.932, r) * (1.0 - smoothstep(0.988, 0.995, r));
  let streak = noise2(vec2<f32>(r * rad / ppp * 0.25, u.time * 40.0 * (1.0 - still)));
  let smear = paper * (0.42 + 0.06 * streak);
  col = mix(col, smear, band);

  // through the slits: dim, warm, darker toward the rim
  let look = 0.86 * (1.0 - 0.18 * smoothstep(0.55, 1.0, r)) * u.p1.y;
  col = col * look * vec3<f32>(1.0, 0.97, 0.9);

  // the card's edge
  let inside = 1.0 - smoothstep(0.998, 1.0 + 1.5 / rad, r);
  var out = mix(room, col, inside);

  // the old mirror over it all: its cloud and a faint cool sheen
  out = out * (0.94 + 0.08 * cloud) + vec3<f32>(0.006, 0.008, 0.01) * cloud;
  // a little vignette of the room
  let uv = px / size;
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.8));
  out = out * (1.0 - 0.25 * vig * vig);
  return vec4<f32>(clamp(out, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
