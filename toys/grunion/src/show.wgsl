// The sheet photographed (sheet.rs): paper, its tooth, charcoal from grey to the darkest plum-black, blue
// pastel and gold pastel, under the camera's lights (a little fall-off at the corners, and the exposure's
// flicker). Paint by Moonlight's paper, night ink, midnight and gold.
struct L { flicker: f32, scale: f32, n: f32, _p: f32 };
@group(0) @binding(0) var<uniform> l: L;
@group(0) @binding(1) var sheet: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

const PAPER = vec3<f32>(0.957, 0.937, 0.902);
const INK = vec3<f32>(0.078, 0.067, 0.090);
const INK_MID = vec3<f32>(0.165, 0.141, 0.188);
const BLUE = vec3<f32>(0.184, 0.247, 0.439);
const GOLD = vec3<f32>(0.788, 0.635, 0.290);

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.pos.xy;
  let dims = vec2<f32>(textureDimensions(sheet));
  let uv = px / (dims * l.scale);
  let s = textureSample(sheet, samp, uv).xyz;
  let t = tooth(px * 0.8);
  // charcoal sits on the tooth's peaks; the valleys stay lighter until it is pressed in
  let dark = clamp(s.x * mix(0.78, 1.14, t) + (s.x * s.x) * 0.08, 0.0, 1.0);
  let ink = mix(INK_MID, INK, smoothstep(0.35, 0.95, dark));
  var col = mix(PAPER, ink, smoothstep(0.0, 1.0, dark) * 0.97 + dark * 0.03);
  // pastel: opaque chalk over whatever is under, broken by the tooth
  col = mix(col, BLUE * (1.0 - 0.25 * dark) + 0.05, clamp(s.y * mix(0.45, 0.85, t), 0.0, 0.85));
  col = mix(col, GOLD * mix(0.95, 1.12, t), clamp(s.z * mix(0.65, 1.0, t), 0.0, 0.9));
  let c = uv - 0.5;
  col = col * (1.0 - 0.16 * dot(c, c)) * (1.0 + l.flicker);
  return vec4<f32>(col, 1.0);
}
