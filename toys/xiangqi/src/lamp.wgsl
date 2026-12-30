// The lamp behind the screen and the cloth it shines through (`tex`: what the hide lets through, laid in
// by screen.wgsl). The troupes play to a cloth screen lit from behind; their old lamps were oil, so the light
// is warm, brightest where the flame stands and falling off to the screen's edges, and it breathes as a
// flame does. The cloth is a plain weave; a disc slapped down shakes it, and the shadows on it, for a moment.
//
// p0: the lamp's place on the screen (px), its flicker (-1 to 1), 1 for Reduce Motion
// p1: the last slap's place (px), seconds since it, pixels a point
// center: toward the side to move from the screen's middle (a unit vector) times how much it is theirs (0 even)
// scale: half the board's depth (px)
// time: the flare at a win (0 to 1)
// (SRGB, prepended: 1.0 when the target encodes for the display itself)

fn sq(x: f32) -> f32 { return x * x; }

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.w, 1.0);
  let still = u.p0.w;
  // the cloth shaken by a slap: a ring running out from it, gone in half a second
  let age = u.p1.z;
  let d = px - u.p1.xy;
  let r = length(d) + 1e-3;
  let front = age * 900.0 * ppp;
  let shake = (1.0 - still) * 1.6 * ppp * exp(-age * 7.0) * exp(-sq((r - front) / (60.0 * ppp)));
  let off = d / r * shake * sin(r / (9.0 * ppp));
  let t = textureSampleLevel(tex, samp, (px + off) / size, 0.0).rgb;
  // the lamp: a warm pool of light where it stands, the rest of the cloth lit more dimly
  let far = length(px - u.p0.xy) / max(size.x, size.y);
  let flick = 1.0 + 0.028 * u.p0.z * (1.0 - still);
  let pool = 0.62 + 0.5 * exp(-sq(far / 0.62));
  // at a win the lamp's flame leaps (u.time carries how much, 0 to 1): a warmer, brighter pool round it, not
  // the whole screen, and slowly back
  let flare = u.time * exp(-sq(far / 0.42));
  let lamp = vec3<f32>(1.0, 0.80 + 0.04 * flare, 0.53) * (pool + 0.3 * flare) * flick;
  // a plain weave: warp and weft, a few threads a point
  let w = px / ppp * 1.7;
  let weave = 1.0 - 0.045 * (0.5 + 0.5 * sin(w.x)) * (0.5 + 0.5 * sin(w.y))
            - 0.025 * noise2(vec2<f32>(px.x / ppp * 0.6, px.y / ppp * 0.05));
  // the screen's own edge, darker where the frame shades it
  let e = min(min(px.x, size.x - px.x), min(px.y, size.y - px.y)) / ppp;
  let edge = 0.86 + 0.14 * smoothstep(0.0, 22.0, e);
  // the side to move in the lamp's light, the other in the dusk: a gradient across the table, so whose turn it
  // is reads from either chair at a glance
  let lean = length(u.center);
  let along = dot(px - size * 0.5, u.center / max(lean, 1e-4)) / max(u.scale, 1.0);
  let mine = smoothstep(-1.6, 1.0, along);
  let side = mix(1.0, mix(0.42, 1.0, mine), clamp(lean, 0.0, 1.0));
  var c = lamp * weave * edge * t * side;
  c = min(c, vec3<f32>(1.0));
  if (SRGB > 0.5) {
    c = pow(c, vec3<f32>(2.2));
  }
  return vec4<f32>(c, 1.0);
}
