// The light box and the film it was shot on. Dwi Koendoro and I Santosa's light box was an old wooden dish
// rack with a kerosene lamp under it (there was no mains power in the house), the drawings on kertas buram
// over it, and the camera an 8 mm one (SOURCES.md). What comes from that, not a filter over a picture:
//   the light: one kerosene flame under the middle of the box, warm and falling off toward the corners,
//     a little brighter or dimmer from one exposure to the next (p1.z), and the rack's slats under the
//     paper (drawn: their spacing is a guess) as faint soft bars
//   the paper: newsprint seen with the light through it: its cloudy formation and fibres and the specks
//     of what it was made from, a new sheet for every drawing (p0.w), so the paper's grain boils
//   the drawing (`tex`): a filter on that light. Ink stops it, tone dims it, plastic colours it; pen ink
//     feathers a little into the fibres
//   the film: a frame 4.8 by 3.5 mm, so its grain is coarse on a screen; each frame a hair off the last
//     in the gate (p1.xy); a cheap lens, soft and darker at its edges; dust on the film shows dark
// p0.xy: the lamp's place (px), p0.z: the ring's short half-axis (px), p0.w: the drawing's number;
// p1.xy: the gate's weave (px); p1.z: the exposure (about 1); p1.w: pixels a point.

fn drawn(q: vec2<f32>) -> vec4<f32> {
  return textureSample(tex, samp, q / u.size);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let c = u.p0.xy;
  let rmin = max(u.p0.z, 1.0);
  let pic = u.p0.w;
  let ppp = max(u.p1.w, 1.0);
  // the frame in the gate, a hair off
  let q = px + u.p1.xy;
  let qp = q / ppp;

  // the drawing, through a soft lens
  let o = 0.75 * ppp;
  let s0 = drawn(q);
  let around = drawn(q + vec2<f32>(o, 0.0)) + drawn(q - vec2<f32>(o, 0.0)) + drawn(q + vec2<f32>(0.0, o)) + drawn(q - vec2<f32>(0.0, o));
  let soft = s0 * 0.4 + around * 0.15;

  // a new sheet of newsprint for each drawing
  let seed = vec2<f32>(fract(pic * 0.1031) * 397.0, fract(pic * 0.0717) * 311.0);
  let cloud = noise2(qp * 0.05 + seed) * 0.5 + noise2(qp * 0.16 + seed * 1.3) * 0.32 + noise2(qp * 0.55 + seed * 0.7) * 0.18;
  let fibre = noise2(vec2<f32>(qp.x * 1.6, qp.y * 0.22) + seed * 2.1);
  let speck = step(0.992, hash2(floor(qp * 0.7) + seed));
  let paper = vec3<f32>(0.93, 0.9, 0.8) * (0.83 + 0.2 * cloud + 0.06 * fibre) * (1.0 - 0.45 * speck);

  // what the drawing lets through: ink stops the light, tone dims it, plastic colours it
  let f_sharp = vec3<f32>(1.0 - s0.a) + s0.rgb;
  let f_soft = vec3<f32>(1.0 - soft.a) + soft.rgb;
  // pen ink spreads a little into the fibres round its line
  let bleed = clamp((soft.a - s0.a) * (0.6 + 0.8 * fibre), 0.0, 1.0);
  let filt = mix(f_sharp, f_soft, 0.55) * (1.0 - 0.35 * bleed);

  // the kerosene lamp under the box, and the rack's slats between it and the paper
  let r = length(px - c) / (rmin * 2.2);
  let hot = 1.15 * exp(-r * r * 1.6) + 0.06;
  let slat = 0.5 + 0.5 * sin(qp.y / (rmin / ppp * 0.21) * 6.2832);
  let bars = 1.0 - 0.07 * smoothstep(0.55, 1.0, slat);
  let flame = vec3<f32>(1.0, 0.74, 0.46);
  var img = flame * hot * bars * paper * filt * u.p1.z;

  // the reversal film: its curve, its colour, its grain
  img = img * 1.35 / (img + vec3<f32>(0.35));
  let grain = hash2(floor(px / (ppp * 0.85)) + vec2<f32>(pic * 13.1, pic * 7.7)) - 0.5;
  let mid = 4.0 * img.g * (1.0 - img.g);
  img = img * (1.0 + 0.16 * grain * (0.4 + mid));
  // dust on the frame, dark
  var dust = 1.0;
  for (var k = 0; k < 3; k = k + 1) {
    let h = vec2<f32>(pic * 0.37 + f32(k) * 11.0, f32(k) * 5.3 + pic * 0.11);
    let at = vec2<f32>(hash2(h), hash2(h + 3.1)) * u.size;
    let size = (0.6 + 2.2 * hash2(h + 7.7)) * ppp;
    let show = step(0.6, hash2(h + 1.9));
    dust = dust * (1.0 - show * 0.75 * (1.0 - smoothstep(size * 0.5, size, length(px - at))));
  }
  img = img * dust;
  // the lens: darker toward its edges
  let uv = px / u.size - vec2<f32>(0.5);
  let vig = dot(uv * vec2<f32>(1.0, 0.85), uv * vec2<f32>(1.0, 0.85));
  img = img * (1.0 - 0.55 * vig);
  return vec4<f32>(clamp(img, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
