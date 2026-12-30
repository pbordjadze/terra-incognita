// The print: the drawings photographed onto black-and-white 35 mm and printed, as a silent cartoon's
// positive of 1921 was: the print's curve (paper white a little grey, ink not quite black), the silver
// grain, new every frame; the gate's small weave and the lamp's flicker from frame to frame (each drawing
// lit and exposed on its own); now and then a fleck of dust or a hair of a scratch; and the lens's falloff
// at the corners.
//
// p0: film frame, flicker, still (reduce motion), ppp; p1: weave x, weave y, the target is sRGB (1) or not, fade in.

fn h12(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.5453); }

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let frame = u.p0.x;
  let still = u.p0.z;
  let ppp = max(u.p0.w, 1.0);
  let uv = px / u.size + u.p1.xy * (1.0 - still);
  let c = textureSample(tex, samp, uv).rgb;
  var l = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  // the print's curve: paper to a pale grey, ink to a deep one, the middle a little steeper
  l = mix(l, l * l * (3.0 - 2.0 * l), 0.4);
  l = 0.05 + 0.84 * l;
  // the lamp's flicker
  l *= u.p0.y;
  // the silver grain, coarser than a pixel, strongest in the middle greys
  let gp = floor(px / (1.6 * ppp));
  let n = h12(gp + vec2<f32>(frame * 1.37, frame * 0.71)) + h12(gp * 1.7 + frame) - 1.0;
  l += n * 0.07 * (0.3 + l * (1.2 - l)) * (1.0 - 0.6 * still);
  if (still < 0.5) {
    // a fleck of dust, a frame long: dark if on the print, bright if it was on the negative
    let ds = h12(vec2<f32>(frame, 3.1));
    if (ds > 0.8) {
      let dp = vec2<f32>(h12(vec2<f32>(frame, 5.3)), h12(vec2<f32>(frame, 7.7))) * u.size;
      let dd = length((px - dp) * vec2<f32>(1.0, 0.6)) / ((1.2 + 2.0 * h12(vec2<f32>(frame, 9.9))) * ppp);
      let tone = select(0.06, 0.95, ds > 0.93);
      l = mix(l, tone, (1.0 - smoothstep(0.6, 1.0, dd)) * 0.85);
    }
    // a scratch down the print, wandering, for a few frames at a time
    let run = floor(frame / 9.0);
    if (h12(vec2<f32>(run, 1.3)) > 0.7) {
      let sx = h12(vec2<f32>(run, 2.9)) * u.size.x + 6.0 * ppp * sin(px.y * 0.004 + run);
      let sd = abs(px.x - sx) / (0.6 * ppp);
      l = mix(l, 0.92, (1.0 - smoothstep(0.4, 1.0, sd)) * 0.28);
    }
  }
  // the lens's falloff
  let q = px / u.size - 0.5;
  l *= 1.0 - 0.6 * dot(q * vec2<f32>(1.0, 0.7), q * vec2<f32>(1.0, 0.7));
  l = clamp(l * u.p1.w, 0.0, 1.0);
  // a black-and-white print projected by an arc: neutral, a breath warm in the whites
  var g = vec3<f32>(l) * vec3<f32>(1.0, 0.985, 0.95);
  if (u.p1.z > 0.5) { g = g * g; }
  return vec4<f32>(g, 1.0);
}
