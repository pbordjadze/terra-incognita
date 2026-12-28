// The camera and the print, as two-colour Cinecolor made them (1932 on): a bipack in the camera, the front
// film orthochromatic (it records only the blue and green), its orange-red dyed face passing only the red
// to the panchromatic film behind it; the two negatives printed on duplitized stock, an emulsion on each
// side of the base, one toned blue-green and the other red-orange. So the picture is two records laid
// together through the base: no true blue, no true green, a little out of register and softer on one side.
// Then the projection: the gate's weave, the lamp's flicker, the grain of each emulsion, a fleck of dust.
//
// u.p0: the gate's weave (px, x and y), the lamp's flicker, the frame's number. u.p1: points a pixel,
// whether Reduce Motion holds it still, how far the second side is out of register (px).

fn hash3(p: vec3<f32>) -> f32 { return fract(sin(dot(p, vec3<f32>(127.1, 311.7, 74.7))) * 43758.5453); }

fn scene(uv: vec2<f32>) -> vec3<f32> {
  return textureSample(tex, samp, clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0))).rgb;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let still = u.p1.y;
  let size = u.size;
  let q = (px + u.p0.xy) / size;
  // side one: the blue-green record (what the ortho film saw), sharp
  let a = scene(q);
  // side two: the red record, printed through the base: a hair out of register, a little soft
  let o = vec2<f32>(u.p1.z, -0.5 * u.p1.z) / size;
  let s = 1.1 * u.p1.x / size;
  let b = (scene(q + o) * 2.0 + scene(q + o + vec2<f32>(s.x, 0.0)) + scene(q + o - vec2<f32>(s.x, 0.0))
    + scene(q + o + vec2<f32>(0.0, s.y)) + scene(q + o - vec2<f32>(0.0, s.y))) / 6.0;
  var bg = clamp(0.5 * a.g + 0.5 * a.b, 0.0, 1.0);
  var r = clamp(b.r, 0.0, 1.0);
  // each emulsion's own grain, new every frame
  let f = u.p0.w * (1.0 - still);
  let g = floor(px / (1.4 * u.p1.x));
  bg = bg + (hash3(vec3<f32>(g, f)) - 0.5) * 0.07;
  r = r + (hash3(vec3<f32>(g + 31.0, f + 7.0)) - 0.5) * 0.07;
  // the positives' densities, then the toners' colours through them
  let dc = 1.55 * pow(clamp(1.0 - r, 0.0, 1.0), 1.1);
  let dor = 1.55 * pow(clamp(1.0 - bg, 0.0, 1.0), 1.1);
  let cyan = vec3<f32>(0.10, 0.66, 0.84);
  let orange = vec3<f32>(0.95, 0.40, 0.24);
  var c = vec3<f32>(1.0, 0.97, 0.92) * pow(cyan, vec3<f32>(dc)) * pow(orange, vec3<f32>(dor));
  // the lamp: its flicker, brighter at the middle of the screen
  let m = (px - size * 0.5) / size.y;
  c = c * u.p0.z * (1.0 - 0.55 * dot(m, m));
  // dust in the gate now and then: a dark fleck for a frame
  let dust = hash3(vec3<f32>(floor(f), 3.0, 9.0));
  if (dust > 0.7 && still < 0.5) {
    let at = vec2<f32>(hash3(vec3<f32>(f, 1.0, 2.0)), hash3(vec3<f32>(f, 5.0, 4.0))) * size;
    let d = length(px - at) / (2.0 * u.p1.x);
    c = c * (0.35 + 0.65 * smoothstep(0.6, 1.4, d + 0.4 * noise2(px / (2.0 * u.p1.x))));
  }
  return vec4<f32>(c, 1.0);
}
