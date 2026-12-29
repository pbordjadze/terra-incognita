// The projector: the painted strip, printed and run at 24 frames a second, the lamp shining through its
// dyes (exp(-density) of the light gets through each), with the print's weave in the gate, its flicker,
// grain, dust and the light's halation round the brightest paint.
// p0: the frame, the drawing, pixels a point, motion (0 with Reduce Motion). `tex` is the strip's density.

const DMAX: f32 = 6.0;

fn dens_at(p: vec2<f32>) -> vec3<f32> {
  // (the paint's densities as the eye takes the projected light: a little denser than written)
  return textureSampleLevel(tex, samp, p / u.size, 0.0).rgb * DMAX * 1.6;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let f = u.p0.x;
  let d = u.p0.y;
  let k = u.p0.z;
  let m = u.p0.w;
  // the weave: no frame sits quite where the last did
  let weave = vec2<f32>(hash2(vec2<f32>(f, 1.0)) - 0.5, hash2(vec2<f32>(f, 2.0)) - 0.5) * vec2<f32>(1.0, 1.6) * k * m;
  let p = px + weave;
  var dn = dens_at(p);
  // the print's grain, a new grain each frame
  let g = hash2(floor(px / (1.4 * k)) + vec2<f32>(f * 1.7, f * 0.9)) - 0.5;
  dn = dn + vec3<f32>(g * 0.16);
  let lamp = vec3<f32>(1.0, 0.95, 0.88) * (1.0 + (hash2(vec2<f32>(f, 7.0)) - 0.5) * 0.05 * m);
  var c = exp(-dn) * lamp * 1.15;
  // halation: the brightest paint spreads a little light round it
  var glow = vec3<f32>(0.0);
  let r = 7.0 * k;
  glow = glow + exp(-dens_at(p + vec2<f32>(r, 0.0)));
  glow = glow + exp(-dens_at(p - vec2<f32>(r, 0.0)));
  glow = glow + exp(-dens_at(p + vec2<f32>(0.0, r * 1.4)));
  glow = glow + exp(-dens_at(p - vec2<f32>(0.0, r * 1.4)));
  c = c + glow * lamp * 0.07;
  // dust on the print: dark specks, and pale ones where the emulsion is pitted, a new few each frame
  let cell = floor(px / (90.0 * k));
  let hd = hash2(cell + vec2<f32>(f * 0.37, f * 0.11));
  if (hd > 0.988 && m > 0.5) {
    let o = (vec2<f32>(hash2(cell + f), hash2(cell - f)) + cell) * 90.0 * k;
    let rr = (0.7 + 1.8 * hash2(cell * 1.3 + f)) * k;
    if (length(px - o) < rr) {
      if (hash2(cell + 9.0 + f) > 0.5) { c = c * 0.3; } else { c = c + vec3<f32>(0.35); }
    }
  }
  // the light falls off toward the corners
  let vg = (px / u.size - 0.5) * vec2<f32>(1.0, 0.7);
  c = c * (1.0 - dot(vg, vg) * 0.45);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
