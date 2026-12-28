// The Animation wing's Earth: an ink-and-paint cel over a painted background, shot under the camera
// (SOURCES.md › The wings' globes › Animation). As the studios' ink and paint departments made one:
// the line traced with a pen on the front of the cel, the colour laid on its back in a heavy coat of
// opaque paint (pigment, chalk, gum arabic) from a few mixed pots, the shadow side in each pot's own
// darker mix behind a coloured tone line, and under it all a background painted in watercolour. The
// Earth turns, so every frame is a new drawing traced anew, on twos: the line boils.

// ---- the pots (the colour model's swatches; a painter fills each area from one). Not a map's colours:
// a film's, keyed for a night in three-strip Technicolor, as the studios' colour stylists keyed a
// sequence (warm ground against an ultramarine sea, every shadow a cooler mix of its own pot)
const INK = 0x24161au;          // the outline: a warm aubergine black, never pure
const SEA = 0x2e46a0u;          // the sea: ultramarine
const SEA_SH = 0x171d55u;       // its shadow mix
const LEAF = 0x3e9a7eu;         // forest and field: viridian
const LEAF_SH = 0x1b4651u;
const SAND = 0xe8a547u;         // desert: gamboge orange
const SAND_SH = 0xa4553cu;
const ROCK = 0xc0583fu;         // a touch of vermilion warmed into high ground's mix
const SNOW = 0xf1eaf7u;         // ice: a lilac white
const SNOW_SH = 0x9a93c9u;
const SHADE_LINE = 0x2a1f4au;   // the tone line between lit and shadow paint
const SHINE = 0xbfe6ffu;        // the highlight crescent's pot

// the coast as the layout draws it: the coast's distance averaged over a circle `r` map pixels round
// (an island smaller than that is left out, a fjord closed, a cape rounded)
fn coast_d(uv: vec2f) -> f32 {
    let g = textureSampleLevel(geoTex, linearS, uv, 0.0);
    let fine = (g.r * 255.0 - 128.0) / 8.0;
    let coarse = (g.g * 255.0 - 128.0) * 2.0;
    return select(fine, coarse, abs(coarse) > 14.0);
}
fn drawn(G: Ground, r: f32) -> f32 {
    let px = 1.0 / vec2f(textureDimensions(geoTex));
    let sx = 1.0 / max(cos(G.lat), 0.15);
    var acc = coast_d(G.uv) * 2.0;
    for (var i = 0; i < 10; i++) {
        let a = f32(i) * 0.6283185;
        let o = vec2f(cos(a) * sx, sin(a)) * r * px;
        acc += coast_d(G.uv + o) + coast_d(G.uv + o * 0.5);
    }
    return acc / 22.0;
}

// the ice and snow as the layout blocks them in: the ground's snow read over a circle `r` map pixels
// round, so its edge is one clean shape a painter can fill and an inker trace, not the survey's ragged one
fn snow_at(uv: vec2f) -> f32 {
    let broad = mix(textureSampleLevel(landA, linearS, uv, 5.0).rgb, textureSampleLevel(landB, linearS, uv, 5.0).rgb, U.time.w);
    let lightness = dot(broad, vec3f(0.33));
    let capped = smoothstep(0.86, 0.93, lightness) * smoothstep(-0.06, 0.0, broad.b - broad.r);
    let pack = mix(textureSampleLevel(iceTex, linearS, uv, i32(U.time.y), 0.0).r,
                   textureSampleLevel(iceTex, linearS, uv, i32(U.time.z), 0.0).r, U.time.w);
    return max(capped, smoothstep(0.35, 0.6, pack));
}
fn snow_drawn(G: Ground, r: f32) -> f32 {
    let px = 1.0 / vec2f(textureDimensions(geoTex));
    let sx = 1.0 / max(cos(G.lat), 0.15);
    var acc = snow_at(G.uv) * 2.0;
    for (var i = 0; i < 6; i++) {
        let a = f32(i) * 1.0471976 + 0.3;
        acc += snow_at(G.uv + vec2f(cos(a) * sx, sin(a)) * r * px);
    }
    return max(acc / 8.0, smoothstep(-1.10, -1.18, G.lat));
}

// one hand-traced line: the coverage of a pen stroke along a signed distance `d` (units of fw a
// pixel), its width swelling and thinning with the nib's pressure, and wandering by the drawing
fn pen(d: f32, fw: f32, width: f32) -> f32 {
    return 1.0 - smoothstep(width * 0.5 - 0.6, width * 0.5 + 0.6, abs(d) / max(fw, 1e-5));
}

// the watercolour background: a night sky in two washes laid wet into wet, the pigment granulating
// in the paper's tooth, a bloom where wetter paint ran back into drying paint, and the stars flicked
// on from a loaded brush (white gouache spatter)
fn background(ps: vec2f, sz: vec2f) -> vec3f {
    let uv = ps / max(sz.y, 1.0);
    let wash = vnoise(uv * 1.7) * 0.65 + vnoise(uv * 4.3 + 3.0) * 0.35;
    var c = mix(hex(0x101a44u), hex(0x2a1a4cu), smoothstep(0.15, 0.95, wash + uv.y * 0.35));
    // a third wash, dropped in wet: a teal that ran into the violet and dried with a hard, dark edge
    let w3 = vnoise(uv * 1.6 + 21.0) + 0.25 * (vnoise(uv * 7.0) - 0.5);
    c = mix(c, hex(0x175266u), smoothstep(0.52, 0.6, w3) * 0.7);
    c *= 1.0 - 0.3 * exp(-sq((w3 - 0.56) / 0.012));
    // and a warm rose bloom, dropped in last, its edge a darker cauliflower where the water crept back
    let w4 = vnoise(uv * 1.3 + 47.0) + 0.3 * (vnoise(uv * 9.0 + 2.0) - 0.5);
    c = mix(c, hex(0x4a2550u), smoothstep(0.6, 0.63, w4) * 0.45);
    c *= 1.0 - 0.25 * exp(-sq((w4 - 0.62) / 0.01));
    // the second wash, warmer, toward the foot, with its tide-line where it dried
    let w2 = smoothstep(0.55, 0.95, uv.y + 0.18 * (vnoise(uv * 3.0 + 9.0) - 0.5));
    c = mix(c, hex(0x2c1c3fu), w2 * 0.7);
    // granulation: the pigment settled in the paper's hollows
    let tooth = vnoise(ps * 0.9) * 0.5 + vnoise(ps * 2.3 + 7.0) * 0.5;
    c *= 0.8 + 0.36 * tooth;
    // a bloom: a pale cauliflower ring where water crept back
    let bc = vec2f(0.72, 0.22) * vec2f(sz.x / sz.y, 1.0);
    let br = length(uv - bc) + 0.05 * (vnoise(uv * 14.0) - 0.5);
    c = mix(c, c * 1.25, smoothstep(0.17, 0.14, br) * 0.35);
    c *= 1.0 - 0.08 * exp(-sq((br - 0.17) / 0.01));
    // the spatter: dots of white gouache of every size, a few with a tail where the drop skidded
    for (var lvl = 0; lvl < 3; lvl++) {
        let cell = select(select(9.0, 23.0, lvl == 1), 61.0, lvl == 2);
        let cp = ps / cell;
        let id = floor(cp);
        let keep = select(select(0.03, 0.09, lvl == 1), 0.22, lvl == 2);
        if (hash2(id + f32(lvl) * 13.1) < keep) {
            let at = id + vec2f(hash2(id + 1.7), hash2(id + 4.3)) * 0.8 + 0.1;
            let rad = select(select(0.35, 0.7, lvl == 1), 1.3, lvl == 2) * (0.6 + 0.8 * hash2(id + 8.8));
            let q = (cp - at) * cell;
            let skid = vec2f(hash2(id + 2.2) - 0.5, hash2(id + 6.6) - 0.5) * 2.0;
            let tail = max(0.0, dot(q, normalize(skid + 1e-3))) * 0.45 * step(0.8, hash2(id + 3.9));
            let dd = length(q) - rad - tail * 0.2;
            let dot_ = 1.0 - smoothstep(-0.4, 0.5, dd);
            c = mix(c, hex(0xf4f0e2u), dot_ * (0.75 + 0.25 * hash2(id + 5.5)));
        }
    }
    return c;
}

@fragment fn fs_main(in: FsIn) -> @location(0) vec4f {
    let k = U.frame.z;
    let n0 = H.a.w;
    // the camera's gate: each frame of the film sits a hair off the last (weave), as a print does
    let weave = (1.0 - H.a.z) * vec2f(hash2(vec2f(n0, 1.3)) - 0.5, hash2(vec2f(n0, 7.9)) - 0.5) * 0.7 * k;
    let pix = in.position.xy + weave;
    let ps = pix / k;
    let alpha = H.a.y;
    let n = H.a.w;                                   // this drawing's number
    let still = H.a.z;
    let G = ground_at(U, pix);
    let F = facts(G);
    let cover = disc_cover(G);
    let zoom = U.disc.w;

    // ---- the layout: an animator draws the Earth, not a survey: the coast simplified to what a pen
    // says in one stroke (the map read smoothed, the smaller islands and lakes left out), and more of it
    // drawn as the camera comes closer
    // (the Arctic's thousand islands drawn broader still: an animator blocks an archipelago in as a few shapes)
    let arctic = 1.0 + 1.2 * smoothstep(1.05, 1.22, abs(G.lat));
    let ds = drawn(G, 11.0 * arctic / pow(max(zoom, 1.0), 0.85));    // map pixels, land positive
    let fwds = max(fwidth(ds), 1e-4);
    // ---- the trace: each drawing's line wanders off the drawn coast by up to a pixel, its own way
    let boil = (1.0 - still) * (vnoise3(G.g * 60.0 + vec3f(n * 7.31, n * 3.17, 0.0)) - 0.5) * 1.6;
    let dpx = ds / fwds + boil;                  // the coast, in screen pixels, as this drawing has it
    let nib = 0.75 + 0.5 * vnoise3(G.g * 25.0 + vec3f(0.0, n * 1.3, 0.0));     // pressure along the line
    let lw = (2.4 + 1.8 * nib) * k / 3.0 * clamp(sqrt(zoom), 1.0, 1.6);
    let coast = pen(dpx, 1.0, lw);
    // the painter fills to the line from behind: the paint's edge is under the ink, a hair inside it
    let land = smoothstep(-0.5, 0.5, dpx);

    // ---- light and shadow, as a cel is painted: the light from the upper left, hard-edged
    let L = normalize(vec3f(-0.55, 0.55, 0.63));
    let ndl = dot(G.v, L);
    let wob = (1.0 - still) * (vnoise3(G.g * 9.0 + vec3f(n * 2.1, 0.0, n)) - 0.5) * 0.03;
    let shade_d = ndl - 0.08 + wob;                   // the shadow's edge as the drawing has it
    let fwS = max(fwidth(shade_d), 1e-5);
    let lit = smoothstep(-0.5, 0.5, shade_d / fwS);
    let tone_line = pen(shade_d / fwS, 1.0, lw * 0.55);
    // the highlight crescent: a lighter pot laid on the lit limb, between the outline and the same
    // circle drawn again a little toward the shadow
    let hl_d = length(G.v.xy + normalize(L.xy) * 0.06) - 1.0;
    let fwH = max(fwidth(hl_d), 1e-5);
    let shine = smoothstep(-0.5, 0.5, hl_d / fwH) * smoothstep(0.35, 0.6, ndl);

    // ---- the pots: which one each area takes (the ground's broad colour chooses, as a colour model does)
    // the sea one pot, as a cel's is: the shallows aren't a chart's to show
    var sea = mix(hex(SEA_SH), hex(SEA), lit);
    // (high ground as the layout blocks it in: the terrain read broad, so its shapes are a few large ones)
    let tb = textureSampleLevel(terrainTex, linearS, G.uv, 4.0).g * 255.0 - 128.0;
    let hd = tb * 50.0 - 1600.0;
    let fwh = max(fwidth(hd), 1e-3);
    let high = smoothstep(-0.5, 0.5, hd / fwh);
    let high_line = pen(hd / fwh, 1.0, lw * 0.45);
    var ground = mix(mix(hex(LEAF_SH), hex(LEAF), lit), mix(hex(SAND_SH), hex(SAND), lit), step(0.5, F.dry));
    // high ground in the same pot as the ground round it, mixed darker and warmer, as a colour model gives
    // a character's second tone, its edge traced in that tone's own line
    let tone = ground * vec3f(0.78, 0.7, 0.74) + hex(ROCK) * 0.08;
    ground = mix(ground, tone, high);
    ground = mix(ground, ground * 0.62, high_line * 0.8);
    let sd = snow_drawn(G, 14.0 / pow(max(zoom, 1.0), 0.85)) - 0.5;
    let fwsn = max(fwidth(sd), 1e-4);
    let snow = smoothstep(-0.5, 0.5, sd / fwsn);
    let snow_line = pen(sd / fwsn + boil, 1.0, lw * 0.9);
    ground = mix(ground, mix(hex(SNOW_SH), hex(SNOW), lit), snow);
    sea = mix(sea, mix(hex(SNOW_SH), hex(SNOW), lit), snow);
    var col = mix(sea, ground, land);
    col = mix(col, mix(col, hex(SHINE), 0.45), shine * (1.0 - land * 0.5));

    // the paint itself: a heavy, even coat, but a mixed colour mottles a little, and each pot a shade apart
    let mottle = vnoise(ps * 0.35 + vec2f(G.lon, G.lat) * 40.0) - 0.5;
    col *= 1.0 + 0.035 * mottle * (0.6 + land);
    // the tone line between light and shadow, in the shadow's own colour, and the ink over everything
    col = mix(col, hex(SHADE_LINE), tone_line * 0.55);
    // (under the ice no coast is traced: the ice is one painted shape, its own outline all the ink it has)
    let under_ice = smoothstep(-1.5, 1.0, sd / fwsn);
    col = mix(col, hex(INK), max(coast * (1.0 - under_ice), snow_line * 0.85));

    // ---- the silhouette: the outline round the whole Earth, thicker, as a character's outside line is
    let rp = rim_px(G) + boil * 0.6;
    let outline = pen(rp + lw * 0.9, 1.0, lw * 2.0) ;
    let inside = 1.0 - smoothstep(-0.5, 0.5, rp);
    var outc = background(ps, U.frame.xy / k);
    outc = mix(outc, col, inside);
    outc = mix(outc, hex(INK), outline * max(inside, 1.0 - smoothstep(0.0, 1.5 * lw, rp)));

    // ---- under the camera: the cel's own faint grey over the background, and this frame's dust
    outc *= 0.965;
    let dcell = floor(ps / 140.0);
    let dseed = hash2(dcell + vec2f(n * 0.37, n * 0.11));
    if (dseed < 0.05 && still < 0.5) {
        let at = (dcell + vec2f(hash2(dcell + n), hash2(dcell - n)) ) * 140.0;
        let dd = length(ps - at);
        outc *= 1.0 - 0.5 * (1.0 - smoothstep(0.3, 0.9, dd));
    }
    // ---- the print: grain that is new each frame, and the lens's fall-off toward the corners
    let grain = (hash2(pix + vec2f(n0 * 17.0, n0 * 5.0)) - 0.5) * 0.1 * (1.0 - H.a.z * 0.5);
    let vig = length((pix / U.frame.xy - 0.5) * vec2f(1.0, U.frame.y / U.frame.x * 0.6));
    outc = outc * (1.0 + grain) * (1.0 - 0.35 * smoothstep(0.35, 0.95, vig));
    let _cover = cover;
    return vec4f(outc * alpha, alpha);
}
