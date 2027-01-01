// The lantern's picture: the plate (a wet-plate photograph printed as a positive on very thin glass, one of
// the wheel's pictures) projected on the hall's screen through the shutter.
// tex: the exposure (r) and the colourist's dye (g, b). u.p0: the ratchet's jerk (px), the shutter's dimming,
// the plate's place in the wheel, pixels a point; u.p1: the hour, held still (the picture), dark between
// days, unused.

fn plate_hash(q: vec2<f32>, s: f32) -> f32 { return fract(sin(dot(q, vec2<f32>(12.9898, 78.233)) + s * 17.17) * 43758.5453); }

// a soft mottle (value noise): where a brushful of dye lay thicker or thinner
fn plate_mottle(q: vec2<f32>, s: f32) -> f32 {
  let i = floor(q);
  let f = q - i;
  let w = f * f * (vec2<f32>(3.0, 3.0) - 2.0 * f);
  let a = mix(plate_hash(i, s), plate_hash(i + vec2<f32>(1.0, 0.0), s), w.x);
  let b = mix(plate_hash(i + vec2<f32>(0.0, 1.0), s), plate_hash(i + vec2<f32>(1.0, 1.0), s), w.x);
  return mix(a, b, w.y);
}

fn rbox(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
  let q = abs(p) - half + vec2<f32>(r, r);
  return length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p0.w, 1.0);
  let slot = u.p0.z;
  let still = u.p1.y;
  // each plate sits a little differently in its place in the wheel
  let weave = (vec2<f32>(plate_hash(vec2<f32>(slot, 1.0), 2.0), plate_hash(vec2<f32>(slot, 2.0), 3.0)) - 0.5) * 1.4 * ppp * (1.0 - still);
  let q = px - vec2<f32>(0.0, u.p0.x) - weave;
  // the aperture: the wheel's window, its corners rounded
  let m = 7.0 * ppp;
  let inside = rbox(q - size * 0.5, size * 0.5 - vec2<f32>(m, m), 11.0 * ppp);
  let uv = q / size;
  let tsz = vec2<f32>(textureDimensions(tex));
  let c = uv - 0.5;
  let e = dot(c * vec2<f32>(1.0, 0.6), c * vec2<f32>(1.0, 0.6)) * 4.0;
  // the lens: sharp in the middle, softer to the edges
  let r = (0.45 + 1.6 * e) / tsz;
  var s = textureSample(tex, samp, uv) * 0.4;
  s += textureSample(tex, samp, uv + vec2<f32>(r.x, r.y)) * 0.15;
  s += textureSample(tex, samp, uv + vec2<f32>(-r.x, r.y)) * 0.15;
  s += textureSample(tex, samp, uv + vec2<f32>(r.x, -r.y)) * 0.15;
  s += textureSample(tex, samp, uv + vec2<f32>(-r.x, -r.y)) * 0.15;
  // the dye laid by brush after: a little off the line it was meant for, and soft
  let reg = vec2<f32>(2.2, -1.6) / tsz;
  let br = 2.5 / tsz;
  var dy = textureSample(tex, samp, uv + reg).gb * 0.4;
  dy += textureSample(tex, samp, uv + reg + vec2<f32>(br.x, 0.0)).gb * 0.15;
  dy += textureSample(tex, samp, uv + reg - vec2<f32>(br.x, 0.0)).gb * 0.15;
  dy += textureSample(tex, samp, uv + reg + vec2<f32>(0.0, br.y)).gb * 0.15;
  dy += textureSample(tex, samp, uv + reg - vec2<f32>(0.0, br.y)).gb * 0.15;
  let dye = (dy - vec2<f32>(0.5, 0.5)) * 2.0;
  // the brush's strokes in the wash
  let streak = 0.82 + 0.18 * sin(px.x * 0.11 / ppp + px.y * 0.05 / ppp + slot);

  var x = clamp(s.r, 0.0, 1.0);
  // the collodion's own marks: where the pour ran thick at one edge, its ripples
  let edge = select(uv.x, 1.0 - uv.x, plate_hash(vec2<f32>(slot, 5.0), 1.0) > 0.5);
  let pour = smoothstep(0.1, 0.0, edge) * (0.5 + 0.5 * sin(uv.y * 60.0 + slot * 1.3 + sin(uv.y * 9.0) * 3.0));
  x = x * (1.0 - 0.13 * pour);
  // the corner the plate was held by while it was coated, bare glass
  let cn = floor(plate_hash(vec2<f32>(slot, 9.0), 4.0) * 4.0);
  let corner = vec2<f32>(select(0.0, 1.0, cn == 1.0 || cn == 3.0), select(0.0, 1.0, cn >= 2.0));
  let dc = length((uv - corner) * vec2<f32>(1.0, size.y / size.x));
  let thumb = smoothstep(0.075, 0.06, dc + 0.012 * sin(atan2(uv.y - corner.y, uv.x - corner.x) * 9.0 + slot));
  // dust and comets (a speck the developer streamed past)
  var specks = 0.0;
  for (var i = 0; i < 6; i++) {
    let fi = f32(i);
    let at = vec2<f32>(plate_hash(vec2<f32>(slot, fi), 6.0), plate_hash(vec2<f32>(fi, slot), 7.0)) * size;
    let d = px - at;
    let tail = vec2<f32>(d.x, max(d.y, 0.0) * 0.18 + min(d.y, 0.0));
    specks += smoothstep(1.8 * ppp, 0.4 * ppp, length(select(d, tail, i < 2)));
  }
  x = mix(x, 0.04, clamp(specks, 0.0, 1.0) * 0.85 * (1.0 - still * 0.6));
  // the positive's tones: a long toe in the shadows, the highlights clear
  var tone = pow(x, 1.3) * 1.06;
  tone = clamp(0.5 + (tone - 0.5) * 1.18, 0.0, 1.0);
  tone = mix(tone, 1.0, thumb * (1.0 - still));
  // silver's fine grain
  let grain = plate_hash(floor(px / (1.2 * ppp)), slot) - 0.5;
  tone = clamp(tone + grain * 0.035, 0.0, 1.0);

  // the glass positive in the lantern's light: warm blacks, the limelight's cream in the clear parts
  let dark = vec3<f32>(0.055, 0.04, 0.03);
  let light = vec3<f32>(1.0, 0.955, 0.86);
  var col = mix(dark, light, tone);
  // the dye: aniline laid on the glass, a filter in the beam (Prussian blue or gamboge on one axis, a
  // fuchsine crimson or verdigris on the other). Each passes the light as a coloured glass does (Beer's law:
  // the transmission to the power of how thick it lies), so where the brush laid it thin it is a pale wash
  // and where it pooled it goes deep, the brush's strokes and its uneven pooling showing
  let dk = clamp(abs(dye) * 2.2, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
  let fx = select(vec3<f32>(0.98, 0.72, 0.14), vec3<f32>(0.1, 0.27, 0.8), dye.x > 0.0);
  let fy = select(vec3<f32>(0.18, 0.64, 0.48), vec3<f32>(0.8, 0.22, 0.34), dye.y > 0.0);
  let pool = 0.7 + 0.6 * plate_mottle(px / (14.0 * ppp), slot + 3.0);
  let thick = smoothstep(0.08, 0.45, tone) * streak * pool;
  let filt = pow(fx, vec3<f32>(dk.x * thick)) * pow(fy, vec3<f32>(dk.y * thick * 0.85));
  col = col * filt;
  // the light falls off to the edges; dusk dims the day
  let fall = 1.0 - 0.3 * e;
  col *= fall;
  // the screen around the picture: the hall's dark, a little of the lantern's spill
  let spill = 0.035 * exp(-max(inside, 0.0) / (30.0 * ppp));
  let rim = smoothstep(1.2 * ppp, -1.2 * ppp, inside);
  col = mix(vec3<f32>(0.018, 0.015, 0.013) + spill * vec3<f32>(1.0, 0.9, 0.75), col, rim);
  col *= (1.0 - u.p0.y) * (1.0 - u.p1.z);
  return vec4<f32>(col, 1.0);
}
