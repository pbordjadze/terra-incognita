// The print: the set as photographed on colour negative and printed, as Gevacolor's prints of the early
// 1950s look: warm highlights, shadows that go blue-green, colours a little short of what was there; the
// grain of the emulsion, new every frame; the gate's small weave and the lamp's flicker; a soft halo
// round bright things; and the lens's falloff at the corners.
//
// p0: film frame, flicker, still (reduce motion), ppp; p1: weave x, weave y, the target is sRGB (1) or not, fade in.

fn h12(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.5453); }

fn grade(c0: vec3<f32>) -> vec3<f32> {
  var c = c0;
  let l = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  // the print's curve: a little more contrast in the middle, the toe kept
  c = mix(c, c * c * (3.0 - 2.0 * c), 0.35);
  // shadows to blue-green, highlights to warm
  c = mix(c, c * vec3<f32>(0.9, 1.0, 1.05), 1.0 - smoothstep(0.0, 0.4, l));
  c = mix(c, c * vec3<f32>(1.05, 1.0, 0.9), smoothstep(0.5, 1.0, l));
  // a little short of full colour
  c = mix(vec3<f32>(l), c, 0.9);
  // the print's black is not black
  return c * 0.96 + vec3<f32>(0.022, 0.02, 0.026);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let frame = u.p0.x;
  let still = u.p0.z;
  let ppp = max(u.p0.w, 1.0);
  let uv = px / u.size + u.p1.xy * (1.0 - still);
  var c = textureSample(tex, samp, uv).rgb;
  // the halo: the emulsion's light spreading round bright things
  let o = 3.0 * ppp / u.size;
  var halo = vec3<f32>(0.0);
  halo += textureSample(tex, samp, uv + vec2<f32>(o.x, 0.0)).rgb;
  halo += textureSample(tex, samp, uv - vec2<f32>(o.x, 0.0)).rgb;
  halo += textureSample(tex, samp, uv + vec2<f32>(0.0, o.y)).rgb;
  halo += textureSample(tex, samp, uv - vec2<f32>(0.0, o.y)).rgb;
  halo *= 0.25;
  let bright = max(halo - vec3<f32>(0.62), vec3<f32>(0.0));
  var g = grade(c) + bright * bright * vec3<f32>(1.2, 0.95, 0.75) * 0.8;
  // the lamp's flicker
  g *= u.p0.y;
  // the grain, a little coarser than a pixel, strongest in the middle tones
  let gp = floor(px / (1.4 * ppp));
  let n = h12(gp + vec2<f32>(frame * 1.37, frame * 0.71)) + h12(gp * 1.7 + frame) - 1.0;
  let l = dot(g, vec3<f32>(0.3, 0.55, 0.15));
  g += n * 0.05 * (0.35 + l * (1.2 - l)) * (1.0 - 0.6 * still);
  // a speck of dust now and then, a frame long
  let ds = h12(vec2<f32>(frame, 3.1));
  if (ds > 0.86 && still < 0.5) {
    let dp = vec2<f32>(h12(vec2<f32>(frame, 5.3)), h12(vec2<f32>(frame, 7.7))) * u.size;
    let dd = length(px - dp) / (2.2 * ppp);
    g = mix(g, vec3<f32>(0.04, 0.035, 0.03), (1.0 - smoothstep(0.6, 1.0, dd)) * 0.8);
  }
  // the lens's falloff
  let q = px / u.size - 0.5;
  g *= 1.0 - 0.55 * dot(q * vec2<f32>(1.0, 0.75), q * vec2<f32>(1.0, 0.75));
  g = clamp(g * u.p1.w, vec3<f32>(0.0), vec3<f32>(1.0));
  // a target that wants light, not what the eye sees, gets it
  if (u.p1.z > 0.5) { g = g * g; }
  return vec4<f32>(g, 1.0);
}
