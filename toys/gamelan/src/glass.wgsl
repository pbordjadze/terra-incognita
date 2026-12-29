// The front of the glass: the painting (`tex`) seen through the pane it was painted on the back of.
// What comes from the process, not a filter:
//   the enamel: laid against the glass, its face is the glass's own smoothness, but brushed thick or thin
//     it is a little darker or lighter in broad patches, and thin enough here and there for a pinprick of
//     the backing board to show
//   its age: on old panes the paint lifts off the glass (the source says after 50 to 60 years), first at
//     the edges, showing the board behind in ragged flakes
//   the glass: a faint green in its body, deepest at its edges, and the room's lamp reflected in it as a
//     broad soft band
// p0.x: pixels a point; p0.y: 1 for Reduce Motion; p0.z: the lamp's slow sway (radians).
fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p0.x, 1.0);
  let uv = px / size;
  var col = textureSample(tex, samp, uv).rgb;
  let q = px / ppp;
  // the enamel's thickness, in broad patches and the brush's long strokes
  let thick = noise2(q * 0.03) * 0.6 + noise2(vec2<f32>(q.x * 0.11, q.y * 0.02) + 7.0) * 0.4;
  col = col * (0.95 + 0.09 * thick);
  // pinpricks where the enamel is thin
  let pin = step(0.985, hash2(floor(q * 0.9)));
  let board = vec3<f32>(0.42, 0.36, 0.28);
  col = mix(col, board, pin * 0.35 * step(0.6, thick));
  // the old paint lifting from the glass at the edges
  let edge = min(min(q.x, size.x / ppp - q.x), min(q.y, size.y / ppp - q.y));
  let lift = noise2(q * 0.09) * 0.7 + noise2(q * 0.35) * 0.3;
  let flake = step(lift + edge * 0.045, 0.62);
  col = mix(col, board * (0.8 + 0.4 * noise2(q * 0.6)), flake);
  // the glass's body: faintly green, deeper at its edges
  let rim = 1.0 - smoothstep(0.0, 26.0, edge);
  col = col * mix(vec3<f32>(0.985, 1.0, 0.985), vec3<f32>(0.8, 0.9, 0.84), rim);
  // the lamp reflected in it: a broad soft band across, swaying slowly
  let a = 0.7 + u.p0.z;
  let d = dot(uv - vec2<f32>(0.5, 0.42), vec2<f32>(cos(a), sin(a)) * vec2<f32>(1.0, size.y / size.x));
  let band = exp(-d * d * 22.0) * 0.06 + exp(-(d - 0.18) * (d - 0.18) * 300.0) * 0.035;
  col = col + vec3<f32>(band * 0.95, band, band * 0.9);
  return vec4<f32>(col, 1.0);
}
