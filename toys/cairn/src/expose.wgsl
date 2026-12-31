// The exposure: the negative takes the scene's light over a moment, not at once, so a stone that moves
// fast leaves the blur of its motion and what stays is drawn sharp. Each frame adds its share of the light
// to what the negative has had (the share is the frame's time over the exposure's). Over the scene, what the
// air carries: cloud on the summit drifting through, snow falling slant on the wind, and spindrift, the
// lying snow lifted by the gusts, streaming low over the summit and off the cairn's top to leeward (right).

@group(0) @binding(1) var scene: texture_2d<f32>;
@group(0) @binding(2) var before: texture_2d<f32>;

// the snow lying on a stone's bed knocked off its edges as the stone comes down on it: a breath of fine
// powder thrown out both ways along the bed and a little up, carried to leeward and thinning, gone in a
// second, big enough to be seen at a phone's size (how much of it is in front of a point 0..1, its light, and
// its shade against what is brighter behind it). (No
// grains of it: in the lens's open moment a grain flying leaves a streak, which reads as a scratch.)
fn puffed(w: vec2<f32>, behind: f32) -> vec3<f32> {
  let s = u.puff.z;
  // (a dusting on the bed is enough to throw a breath of it: the bed holds snow and rime long after the
  // summit's lying snow has thinned)
  if (s < 0.0 || s > 1.6 || u.weather.x + u.weather.y <= 0.0) { return vec3<f32>(0.0); }
  let snow = 0.6 + 0.4 * smoothstep(0.0, 0.004, u.weather.x);
  let r = max(u.puff.w, 0.03);
  // (thrown out fast, the air taking it within a quarter second, then the wind's drift to leeward)
  let out = 1.0 - exp(-s / 0.3);
  // (rising off the bed's ends into the air above them, where the stones round the bed don't stand)
  let o = u.puff.xy + vec2<f32>(0.12 * s, 0.03 + 0.12 * out);
  let d = w - o;
  let wide = r * (1.0 + 1.4 * out);
  let tall = 0.025 + 0.07 * out;
  // (two lobes, one off each end of the bed, out past the stone's ends: none over the bed itself, where it
  // would veil the stone it lands on)
  let x = abs(d.x) / wide;
  let lobe = smoothstep(1.0, 0.45, length(vec2<f32>((x - 1.05) * 1.3, d.y / tall)));
  let grain = smoothstep(0.25, 0.7, fbm(w * 45.0 + vec2<f32>(-s * 2.0, s)));
  let fade = exp(-s / 0.7) * smoothstep(0.0, 0.03, s);
  // (over the snow and the air only: a stone's face in front of it keeps its tone)
  let open = mix(0.08, 1.0, behind);
  // (its top lit, its underside and the thick of it grey with its own shade, a little darker than the bright
  // sky behind it: so it shows against the sky and the snow, not only against the stones)
  let top = smoothstep(-0.7, 0.9, d.y / tall);
  let lit = mix(0.72, 1.25, top) - 0.1 * grain;
  let shaded = mix(0.72, 0.92, top);
  return vec3<f32>(clamp(lobe * (0.45 + 0.55 * grain) * fade * snow * 1.8 * open, 0.0, 1.0), lit, shaded);
}

// how much of a stone's sifting spindrift is at a point in the air (0..1): looking upwind along the streak's
// line, the nearest stone met whose top is open to the wind (air over it), the streak thinning with the
// distance it has blown; the gusts carry it on in wisps
fn sifted(p: vec2<i32>, w: vec2<f32>, drift: f32) -> f32 {
  let size = vec2<i32>(u.res);
  let m = u.view.z * (u.res.x / u.full.x);
  var src = -1.0;
  // (sixteen steps upwind of 1.5 cm each, the streak falling a third as fast as it runs)
  for (var k = 1; k <= 16; k++) {
    let back = f32(k) * 0.015;
    let q = vec2<i32>(vec2<f32>(p) + vec2<f32>(-back, -0.33 * back) * m);
    let lid = vec2<i32>(vec2<f32>(q) + vec2<f32>(0.0, -0.02) * m);
    if (q.x < 0 || lid.y < 0 || q.y >= size.y) { break; }
    let stone = textureLoad(scene, q, 0).g < 0.5;
    if (stone) {
      if (textureLoad(scene, lid, 0).g > 0.5) { src = back; }
      break;
    }
  }
  if (src < 0.0) { return 0.0; }
  let run = drift * 60.0;
  let wisp = smoothstep(0.3, 0.62, fbm(vec2<f32>((w.x - run * 0.25) * 9.0, w.y * 55.0)));
  let thin = 1.0 - src / 0.25;
  return 0.85 * wisp * thin;
}

@fragment fn fs_expose(i: VO) -> @location(0) vec4<f32> {
  let p = vec2<i32>(i.pos.xy);
  var e = textureLoad(scene, p, 0).r;
  let w = world_of(i.pos.xy);
  let drift = u.more.y;
  // cloud on the summit: torn banks of it blowing through, the far land going first
  let fog = u.weather.z;
  let bank = smoothstep(0.45, 0.8, fbm(vec2<f32>(w.x * 0.5 - drift * 5.0, w.y * 0.8 + drift * 0.6)));
  e = mix(e, 1.15, fog * (0.04 + 0.35 * bank));
  // spindrift: wisps a hand's height over the snow, racing right on the gusts, seen where the ground is
  // (behind the cairn, not through it) or in front of the cairn's foot
  let spin = u.more.z;
  let h = u.view.w;
  let behind = textureLoad(scene, p, 0).g;
  if (spin > 0.01) {
    let run = drift * 60.0;
    if (w.y < h - 0.27 && (behind > 0.5 || w.y < ground(w.x) + 0.05)) {
      let dist = 4.2 * (h - ground(w.x)) / max(h - w.y, 0.02);
      let g = vec2<f32>(w.x * dist / 4.2, dist);
      let n = fbm(vec2<f32>((g.x - run) * 0.3 - 0.2 * g.y, g.y * 1.1));
      let wisp = smoothstep(0.55, 0.85, n) * smoothstep(10.0, 5.0, dist);
      e = mix(e, 1.25, wisp * spin * 0.5);
    }
    // and across the cairn's foot, a knee high, thinning upward
    let above = w.y - ground(w.x);
    if (behind < 0.5 && above > -0.05 && above < 0.5) {
      let n3 = fbm(vec2<f32>((w.x - run * 0.9) * 1.6, above * 6.0 + run * 0.1));
      let veil = smoothstep(0.5, 0.8, n3) * smoothstep(0.5, 0.05, above);
      e = mix(e, 1.1, veil * spin * 0.7);
    }
    // off the cairn's top: a plume leaning down to leeward, widening and thinning as it goes
    let lee = w.x + 0.15;
    if (lee > 0.0 && behind > 0.5) {
      let mid = u.more.x - 0.06 - 0.12 * lee;
      let wide = 0.04 + 0.1 * lee;
      let band = smoothstep(wide, 0.0, abs(w.y - mid));
      let n2 = fbm(vec2<f32>((w.x - run) * 2.0, w.y * 3.0 - run * 0.2));
      let plume = band * smoothstep(0.38, 0.72, n2) * exp(-lee * 0.8);
      e = mix(e, 1.3, plume * spin * 0.8);
    }
  }
  // and sifting off the stones' tops: where a stone's top stands in the wind, the snow on it is
  // lifted off its lee edge in a thin streak, the exposure smearing it into a soft line leaning down to
  // leeward, coming and going with the gusts (over the air beyond it only: never a veil over a stone's face)
  let inside = abs(w.x) < 0.98 && w.y < core_top(w.x) - 0.03 && w.y > ground(w.x) - 0.05;
  let sky = textureLoad(scene, p, 0).b < 1e-4;
  if (spin > 0.01 && behind > 0.5 && sky && !inside) {
    // (against the sky only, its crystals in their own shade a little greyer than the bright sky behind
    // them, as the knocked-off puff is: white on the white sky would not show. Not over the snow, where a
    // grey streak reads as a smear on the print)
    e = mix(e, 0.7 * e, sifted(p, w, drift) * smoothstep(0.0, 0.3, spin));
  }
  let pf = puffed(w, behind);
  e = mix(e, max(e * pf.z, pf.y), pf.x);
  // snow falling: over the seconds the lens was open the flakes leave no mark of their own, only the air
  // between the camera and the cairn grown paler, alike over the sky, the stones and the snow
  let fall = u.weather.w;
  e = mix(e, 1.12, 0.14 * fall);
  // the exposure, given for the day's light: the stones take the same light whatever the day. (Not the sky
  // and the far land, which keep their own brightness whatever the sun on the summit: a shorter exposure
  // there thins the negative's sky, and its paper's mottle prints through it as a grey stain.)
  let far = step(0.5, behind) * step(textureLoad(scene, p, 0).b, 1e-4);
  e *= mix(u.print.y, max(u.print.y, 1.0), far);
  // (and how near it is, in green, gathered the same way: the print's lens focuses by it)
  let old = textureLoad(before, p, 0).rg;
  // (a stone drawn to be taken whole is there solid at once, not faded in: light.wgsl's green below 0)
  let k = select(u.t.w, 1.0, behind < -0.5);
  let v = mix(old, vec2<f32>(e, textureLoad(scene, p, 0).b), k);
  return vec4<f32>(v, 0.0, 1.0);
}
