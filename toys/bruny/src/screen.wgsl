// The front of the screen in the dark room: each lamp's light through its own stencil, times what the
// cards leave of it (its shadow picture), added up in coloured light on the weave of the cloth.
// u[0]: width, height (px), time, light      u[1]: horizon, shadow's edge, band, wave time
// u[2]: torch x, y, radius (px; 0 off)        u[3]: still, ppp, stars, -
// u[4 + i]: lamp i's foot x, y (px), size, brightness    u[9 + i]: its colour
struct U { v: array<vec4<f32>, 16> };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var sh0: texture_2d<f32>;
@group(0) @binding(3) var sh1: texture_2d<f32>;
@group(0) @binding(4) var sh2: texture_2d<f32>;
@group(0) @binding(5) var sh3: texture_2d<f32>;
@group(0) @binding(6) var sh4: texture_2d<f32>;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

const CAMH: f32 = 4.0;
const F: f32 = 0.95;
const SHORE: f32 = 26.0;
const DUNE: f32 = 10.0;
const TAU: f32 = 6.2831853;

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), w.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), w.x), w.y);
}

// the wash up the beach, as world.rs has it (m)
fn wash(t: f32, x: f32) -> f32 {
  let ph = fract(t / 8.0 + 0.04 * sin(x * 0.37));
  var up = 0.0;
  if (ph < 0.18) { let a = ph / 0.18; up = a * (2.0 - a); }
  else { let a = (ph - 0.18) / 0.82; up = (1.0 - a) * (1.0 - a); }
  return 2.6 * up;
}

// a lamp's beam on the screen: brightest round its foot, falling off, never quite to nothing
fn beam(i: i32, px: vec2<f32>, h: f32) -> f32 {
  let l = u.v[4 + i];
  let d = length(px - l.xy) / h;
  return l.w * (0.42 + 0.58 * exp(-d * d * 4.0));
}
fn col(i: i32) -> vec3<f32> { return u.v[9 + i].xyz; }
// a card's edge as cut: the shadow picture's soft edge drawn back to a crisp one
fn crisp(s: f32) -> f32 { return smoothstep(0.12, 0.88, s); }

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let size = u.v[0].xy;
  let px = i.uv * size;
  let h = size.y;
  let y = px.y / h;
  let yh = u.v[1].x;
  let edge = u.v[1].y;
  let band = u.v[1].z;
  let t = u.v[1].w;
  let still = u.v[3].x;
  let ppp = u.v[3].y;
  let stars = u.v[3].z;
  let px1 = 1.0 / h;
  // the shadow pictures: what each lamp's light gets through the cards
  let s0 = crisp(textureSampleLevel(sh0, samp, i.uv, 0.0).r);
  let s1 = crisp(textureSampleLevel(sh1, samp, i.uv, 0.0).r);
  let s2 = crisp(textureSampleLevel(sh2, samp, i.uv, 0.0).r);
  let s3 = crisp(textureSampleLevel(sh3, samp, i.uv, 0.0).r);
  let s4 = crisp(textureSampleLevel(sh4, samp, i.uv, 0.0).r);

  // where the stencils' edges fall on this column
  let xm = (px.x - size.x * 0.5) / h;            // across, in heights
  let wt = select(t, 0.0, still > 0.5);
  let wl = wash(wt, xm * SHORE / F);
  let yw = yh + F * CAMH / (SHORE - wl);          // the water's edge
  let ydune = yh + F * CAMH / DUNE + 0.004 * sin(xm * 19.0 + 1.3) + 0.003 * sin(xm * 47.0);
  let sky = 1.0 - smoothstep(yh - 0.6 * px1, yh + 0.6 * px1, y);
  let land = smoothstep(yw - 1.0 * px1, yw + 1.0 * px1, y);
  let sea = (1.0 - sky) * (1.0 - land);
  let dune = smoothstep(ydune - 1.2 * px1, ydune + 1.2 * px1, y);
  let beach = land * (1.0 - dune);

  var c = vec3<f32>(0.0);
  // each lamp's light here as it comes through its cards: no lamp lights one stencil alone, so every card
  // throws a shadow for each lamp, each filled by the others' colours, and black only where they overlap
  let L0 = col(0) * beam(0, px, h) * s0;
  let L1 = col(1) * beam(1, px, h) * s1;
  let L2 = col(2) * beam(2, px, h) * s2;
  let L3 = col(3) * beam(3, px, h) * s3;

  // the sky's lamp through the sky's card; the Earth's shadow a second card rising over it, its edge cut
  // by hand, and the pink band's lamp through the slot above that card's edge
  let cut = 0.006 * sin(xm * 5.3 + 0.7) + 0.004 * (vnoise(vec2(xm * 9.0, 2.0)) - 0.5);
  let ye = yh - edge + cut;
  // one graded wash, laid wet: the deep blue at the top paling toward the horizon, the rose rising into
  // it with no edge of its own, the Earth's shadow a cooler grey-violet blended in below
  let under = smoothstep(ye - 0.035, ye + 0.035, y);
  let low = smoothstep(0.0, yh, y);
  c += sky * L0 * mix(1.0, 0.66, under) * (0.62 + 0.5 * low * low);
  c += sky * L1 * band * under * 0.18;
  let ry = (y - (ye - 0.05)) / 0.085;
  let rose = exp(-ry * ry) * (1.0 - smoothstep(ye - 0.01, ye + 0.04, y) * 0.75);
  c += sky * L1 * rose * band;
  c += sky * L1 * band * 0.12 * low;
  c += sky * (L2 * 0.26 + L3 * 0.16);
  // pinholes in the night's card
  let cell = floor(px / (14.0 * ppp));
  let r = hash(cell);
  if (r > 0.955 && stars > 0.0) {
    let ctr = (cell + vec2(0.25 + 0.5 * hash(cell + 3.1), 0.25 + 0.5 * hash(cell + 7.7))) * 14.0 * ppp;
    let d = length(px - ctr) / ppp;
    let st = exp(-d * d * 1.6) * stars * (0.5 + 0.5 * hash(cell + 1.9)) * (1.0 - under * 0.7);
    c += sky * vec3(0.85, 0.88, 1.0) * st * s0 * 1.4;
  }

  // the sea's lamp through a slatted card sliding shoreward: the swells, each slat cut by hand and broken
  let dy = max(y - yh, 0.2 * px1);
  let d = F * CAMH / dy;
  let ph = (d + 0.875 * wt) / 7.0 + 0.15 * sin(xm * 3.0 + d * 0.05) + 0.3 * vnoise(vec2(xm * 2.2, d * 0.05))
    + 0.07 * sin(xm * 11.0 + d * 0.4) * (0.5 + vnoise(vec2(xm * 4.0, d * 0.2)));
  let crest = 0.5 + 0.5 * cos(TAU * ph);
  let spacing = 7.0 * F * CAMH / (d * d) * h;     // px between swells here
  let sharp = clamp((spacing - 3.0) / 8.0, 0.0, 1.0);
  let gap = smoothstep(0.38, 0.72, vnoise(vec2(xm * 9.0 + d * 0.11, floor(ph) * 1.7)));
  let slats = mix(0.3, smoothstep(0.72, 0.9, crest) * (0.25 + 0.75 * gap), sharp);
  let breaking = smoothstep(SHORE + 9.0, SHORE + 1.0, d);
  c += sea * L2 * (0.34 + 0.8 * slats * (0.4 + 0.6 * breaking));
  // the far water holds the sky: the band's pink and the sky's blue laid on it toward the horizon
  let sheen = 1.0 - smoothstep(0.0, 0.11, y - yh);
  let glint = 0.6 + 0.4 * vnoise(vec2(xm * 30.0, d * 0.6));
  c += sea * sheen * glint * (L1 * band * 0.5 + L0 * 0.35);
  c += sea * L1 * band * slats * 0.4 * (1.0 - sheen);
  c += sea * (L0 * 0.22 + L3 * 0.12);
  // the foam where the wash turns
  let foam = (1.0 - smoothstep(0.0, 3.0 * px1 + 0.004, abs(y - yw))) * (0.4 + 0.6 * vnoise(vec2(px.x / (9.0 * ppp), wt * 0.7)));
  c += foam * (L2 * 0.8 + L3 * 0.7);

  // the sand's lamp on the beach, the wet sand by the water holding a little of the sky
  let grain = 0.92 + 0.08 * vnoise(px / (3.0 * ppp));
  let wet = 1.0 - smoothstep(0.0, 0.045, y - yw);
  let bd = F * CAMH / max(y - yh, px1);
  let ribs = 0.86 + 0.14 * smoothstep(0.35, 0.75, vnoise(vec2(xm * 40.0 / max(bd, 1.0) * 6.0, bd * 2.2)));
  c += beach * L3 * (0.55 + 0.1 * vnoise(px / (40.0 * ppp))) * grain * ribs;
  // the sky's blue and the sea's green on the sand: with the sand's warm lamp, every card on the beach
  // throws a warm shadow, a cold one and a green one
  c += beach * (L0 * 0.34 + L2 * 0.2);
  c += beach * wet * (L0 * 0.3 + L1 * band * 0.3);
  // the dune: the same lamp, lower, through a card scored with the wind's ripples
  let ripple = 0.7 + 0.3 * smoothstep(0.3, 0.7, vnoise(vec2(px.x / (60.0 * ppp), px.y / (7.0 * ppp))));
  c += dune * L3 * 0.52 * ripple * grain;
  c += dune * (L0 * 0.16 + L2 * 0.1);

  // the torch: one more lamp behind the screen, small and near, the one with no gel: a pool of white light
  let tr = u.v[2].z;
  if (tr > 0.0) {
    // the beam lies along the sand, so its pool is wider than it is deep, hottest in the middle
    let tv = (px - u.v[2].xy) / tr;
    let td = length(vec2(tv.x * 0.8, tv.y * 1.35));
    // no lens edge: a glow through the cloth, hot at its heart and spreading wide and faint
    let pool = exp(-td * td * 1.8) * 0.85;
    let halo = exp(-td * td * 0.25) * 0.28;
    // what the torch shows is what its light falls on: the sand's ribs, the swells, the dune's ripples
    let under_t = beach * ribs * grain + sea * (0.35 + 0.9 * slats) + dune * ripple * grain + sky * 0.6;
    let on = u.v[8].w;
    c += col(4) * on * s4 * (pool + halo) * under_t;
    // the light round the cards' edges that face the lamp: a white rim where the card is dark and its
    // neighbour toward the torch is lit
    let toward = normalize(u.v[2].xy - px + vec2(0.001, 0.0)) * 2.5 * ppp / size;
    let lit_there = crisp(textureSampleLevel(sh4, samp, i.uv + toward, 0.0).r);
    let rim = max(lit_there - s4, 0.0) * exp(-td * td * 0.5);
    c += col(4) * on * rim * 1.3;
  }

  // the cloth: a fine plain weave the light comes through, and the room's dark round the frame
  let wx = sin(px.x * 1.9 / ppp);
  let wy = sin(px.y * 1.9 / ppp);
  let weave = 0.955 + 0.045 * wx * wy;
  let vig = 1.0 - 0.35 * pow(length((i.uv - 0.5) * vec2(1.2, 1.0)), 2.2);
  c = max(c, vec3(0.0)) * weave * vig;
  // the eye's adaptation to a bright screen: highlights roll off, colours keep
  c = c / (1.0 + 0.28 * c);
  return vec4<f32>(c, 1.0);
}
