// The paint drying on the strip, before it is printed: a wet wipe's edge creeps along the strip's own
// unevenness, its dye pools there into a darker rim as it dries (as a drop dries to a ring), and thin
// dye granulates into specks. Reads the wet strip (`tex`, density over DMAX) and writes it dried.
// p0: the drawing's number, pixels a point (the strip's).

fn wet(p: vec2<f32>) -> vec3<f32> {
  return textureSampleLevel(tex, samp, p / u.size, 0.0).rgb;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let d = u.p0.x;
  let k = u.p0.y;
  // the edge creeps: each place on the strip takes its paint from a little to one side
  let n = vec2<f32>(noise2(px / (5.0 * k) + vec2<f32>(d * 1.7, 3.1)), noise2(px / (5.0 * k) + vec2<f32>(7.9, d * 2.3))) - 0.5;
  let q = px + n * 4.0 * k;
  var dn = wet(q);
  // the rim: where the density changes fast, the dye has pooled
  let e = 1.2 * k;
  let gx = wet(q + vec2<f32>(e, 0.0)) - wet(q - vec2<f32>(e, 0.0));
  let gy = wet(q + vec2<f32>(0.0, e)) - wet(q - vec2<f32>(0.0, e));
  let edge = min(length(gx) + length(gy), 0.25);
  dn = dn + vec3<f32>(edge * 0.35);
  // granulation: the thin dye settles into specks, the thick lies even
  let g = noise2(px / (1.3 * k) + vec2<f32>(d * 5.3, d * 1.1)) - 0.5;
  let thin = vec3<f32>(1.0) - smoothstep(vec3<f32>(0.1), vec3<f32>(0.5), dn);
  dn = dn * (1.0 + g * 0.35 * thin);
  return vec4<f32>(max(dn, vec3<f32>(0.0)), 1.0);
}
