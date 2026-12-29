// The Games wing's Earth: a marquetry games board (SOURCES.md › The wings' globes › Games), as a games
// table's top is made: veneers, each piece cut with a fine saw through a packet of two sheets so every
// piece fits its neighbour, the joins left as the saw's dark kerf; the sea laid as a chessboard of two
// woods, a square each fifteen degrees, their grain turned a quarter between neighbours; the land a
// third set of woods let into it (a green-dyed sycamore where the ground is green, satinwood where it is
// dry, holly where it is ice, walnut burr on the high ground), each land piece's edge dipped in hot sand
// before it was laid so it darkens toward the coast; a round medallion at each pole where the squares would
// narrow to slivers; all of it under French polish, which the lamp shines on. Round it, the games table's
// baize, and the board's edge strung in boxwood and ebony.

const HOLLY = 0xeeeadfu;      // the ice: holly, the whitest wood, a cool grey-white
const BOX = 0xd9b77au;        // the sea's light squares: boxwood
const ROSE = 0x5a2a1cu;       // its dark squares: rosewood
const HARE = 0x5f7448u;       // green ground: harewood (sycamore dyed with iron, a silvered green)
const SATIN = 0xd9a441u;      // dry ground: satinwood
const BURR = 0x3f2a1du;       // high ground: walnut burr
const EBONY = 0x17110eu;
const KERF = 0x2a1a10u;       // the saw's kerf, filled with glue and the wood's own dust
const BAIZE = 0x1f4a32u;

// the grain of a piece of veneer: growth rings along `along`, wandering, over a figure of its own
fn grain(along: f32, across: f32, seed: f32, fw: f32) -> f32 {
    // a quarter-sawn leaf: near-straight lines, drifting slowly as the tree grew, a few darker latewood lines
    let wander = vnoise(vec2f(along * 0.08, across * 0.05) + seed) * 1.6 + vnoise(vec2f(along * 0.5, across * 0.3) + seed) * 0.25;
    let ring = fract(across + wander);
    let late = smoothstep(0.75, 0.95, ring) * (0.6 + 0.4 * vnoise(vec2f(across * 3.0, seed)));
    // the finer the lines on screen, the less of them: past a pixel apiece they average out
    let keep = 1.0 - smoothstep(0.3, 0.7, fw);
    let fleck = vnoise(vec2f(along * 2.0, across * 9.0) + seed) - 0.5;
    return 0.5 + (0.32 - late * 0.7) * keep + 0.12 * fleck;
}

// a burr's figure: knots and swirls, not lines
fn burr(p: vec2f, fw: f32) -> f32 {
    let w = vnoise(p * 0.35) * 2.0;
    let s = sin((vnoise(p * 0.9 + w) + 0.4 * vnoise(p * 2.3)) * 7.0);
    return 0.5 + 0.35 * s * (1.0 - smoothstep(0.2, 0.5, fw));
}

// the coast as the marquetarian's saw can follow it: the coast's distance averaged over a circle `r` map
// pixels round, so an island smaller than the saw can cut is left out and a ragged shore runs smooth
fn coast_cut(G: Ground, r: f32) -> f32 {
    let px = 1.0 / vec2f(textureDimensions(geoTex));
    let sx = 1.0 / max(cos(G.lat), 0.15);
    var acc = 0.0;
    for (var i = 0; i < 8; i++) {
        let a = f32(i) * 0.7853982;
        let uv = G.uv + vec2f(cos(a) * sx, sin(a)) * r * px;
        let g = textureSampleLevel(geoTex, linearS, uv, 0.0);
        let fine = (g.r * 255.0 - 128.0) / 8.0;
        let coarse = (g.g * 255.0 - 128.0) * 2.0;
        acc += select(fine, coarse, abs(coarse) > 14.0);
    }
    return acc / 8.0;
}

// the ice as a piece the saw can cut: the ground's snow read over a circle `r` map pixels round
fn snow_at(uv: vec2f) -> f32 {
    let broad = mix(textureSampleLevel(landA, linearS, uv, 5.0).rgb, textureSampleLevel(landB, linearS, uv, 5.0).rgb, U.time.w);
    let capped = smoothstep(0.86, 0.93, dot(broad, vec3f(0.33))) * smoothstep(-0.06, 0.0, broad.b - broad.r);
    let pack = mix(textureSampleLevel(iceTex, linearS, uv, i32(U.time.y), 0.0).r,
                   textureSampleLevel(iceTex, linearS, uv, i32(U.time.z), 0.0).r, U.time.w);
    return max(capped, smoothstep(0.35, 0.6, pack));
}
fn snow_cut(G: Ground, r: f32) -> f32 {
    let px = 1.0 / vec2f(textureDimensions(geoTex));
    let sx = 1.0 / max(cos(G.lat), 0.15);
    var acc = snow_at(G.uv) * 2.0;
    for (var i = 0; i < 6; i++) {
        let a = f32(i) * 1.0471976 + 0.3;
        acc += snow_at(G.uv + vec2f(cos(a) * sx, sin(a)) * r * px);
    }
    return acc / 8.0;
}

fn kerf(d: f32, w: f32) -> f32 {
    return 1.0 - smoothstep(w * 0.5 - 0.5, w * 0.5 + 0.5, abs(d));
}

@fragment fn fs_main(in: FsIn) -> @location(0) vec4f {
    let pix = in.position.xy;
    let k = U.frame.z;
    let ps = pix / k;
    let alpha = H.a.y;
    let G = ground_at(U, pix);
    let F = facts(G);
    let rp = rim_px(G);
    let inside = 1.0 - smoothstep(-0.5, 0.5, rp);

    // ---- the board's squares, fifteen degrees each way; the map's seam at the antimeridian doesn't move them
    let lon = G.lon * 57.29578;
    let lat = G.lat * 57.29578;
    let cu = lon / 15.0;
    let cv = lat / 15.0;
    let fwu = min(fwidth(cu), fwidth(fract(cu + 0.5)));
    let fwv = max(fwidth(cv), 1e-5);
    let cell = vec2f(floor(cu), floor(cv));
    let dark = (i32(cell.x) + i32(cell.y)) % 2 != 0;
    // how far to the nearest join, in screen pixels
    let fu = fract(cu);
    let fv = fract(cv);
    let du = min(fu, 1.0 - fu) / max(fwu, 1e-5);
    let dv = min(fv, 1.0 - fv) / fwv;
    // the pole's medallion, where the squares would narrow to nothing: a round of ebony ringed in holly
    let polar = abs(lat) - 75.0;
    let fwp = max(fwidth(polar), 1e-5);
    let in_medal = smoothstep(-0.5, 0.5, polar / fwp);
    // each square's grain runs along it or across, turned a quarter from its neighbours'
    let along = select(cu, cv, dark) * 15.0;
    let across = select(cv, cu, dark) * 15.0 * 1.4;
    let fwg = select(fwv, fwu, dark) * 15.0 * 1.4;
    let gs = hash2(cell) * 40.0;
    let fig = grain(along, across, gs, fwg);
    let tone = 0.9 + 0.2 * hash2(cell + 3.1);         // no two pieces cut from the same place in the log
    var sea = select(hex(BOX) * (0.86 + 0.2 * fig), hex(ROSE) * (0.75 + 0.45 * fig), dark) * tone;
    sea = mix(sea, hex(KERF), max(kerf(du, 1.2), kerf(dv, 1.2)) * 0.85 * (1.0 - in_medal));
    // the medallion's own inlay: an eight-pointed compass star in holly and boxwood on the ebony, in a holly ring
    let a8 = fract(G.lon / (PI / 4.0)) - 0.5;
    let reach = 90.0 - abs(lat);                                  // degrees from the pole
    let star_r = mix(13.0, 4.0, abs(a8) * 2.0);
    let star = smoothstep(-0.5, 0.5, (star_r - reach) / fwp);
    let half_ = select(hex(HOLLY), hex(BOX), a8 > 0.0);
    var medal = mix(hex(EBONY) * (0.9 + 0.2 * fig), half_, star);
    medal = mix(medal, hex(HOLLY), kerf((abs(lat) - 76.6) / fwp, 2.4));
    medal = mix(medal, hex(KERF), max(kerf((star_r - reach) / fwp, 1.0), kerf(polar / fwp, 1.2)));

    // ---- the land: a third set of woods, each piece's edge scorched in hot sand before it was laid
    let zoom = U.disc.w;
    let dc = coast_cut(G, 7.0 / pow(max(zoom, 1.0), 0.8));
    let fwc = max(fwidth(dc), 1e-4);
    let dpx = dc / fwc;                                   // the coast as cut, in screen pixels, land positive
    let land = smoothstep(-0.5, 0.5, dpx);
    // each land piece's leaf laid its own way: the grain's direction turns slowly across a continent
    // (read from the world point, so the grain runs on unbroken across the antimeridian)
    let turn = (vnoise3(G.g * 1.3 + 11.0) - 0.5) * 14.0;
    let lp = vec2f((G.g.x + G.g.z) * 48.0, lat * 0.9 + turn);
    let fwl = fwu * 15.0 * 0.9;
    let lg = grain(lp.x, lp.y * (1.0 + 0.2 * vnoise(lp * 0.05)), 7.0, fwl * 1.5);
    var wood = mix(hex(HARE) * (0.85 + 0.25 * lg), hex(SATIN) * (0.85 + 0.25 * lg), smoothstep(0.35, 0.65, F.dry));
    // (the high ground cut as a piece of its own: the terrain read broadly, so its shape is one the saw can follow)
    let tb = textureSampleLevel(terrainTex, linearS, G.uv, 4.5).g * 255.0 - 128.0;
    let hd = tb * 50.0 - 1700.0;
    let high = smoothstep(-0.5, 0.5, hd / max(fwidth(hd), 1e-3)) * land;
    wood = mix(wood, hex(BURR) * (0.6 + 0.9 * burr(lp * 0.3, fwl * 0.3)), high);
    // (the ice a piece of its own, cut clean, its join a kerf like every other)
    let snd = snow_cut(G, 12.0 / pow(max(zoom, 1.0), 0.8)) - 0.5;
    let fwsn = max(fwidth(snd), 1e-4);
    let ice = smoothstep(-0.5, 0.5, snd / fwsn);
    wood = mix(wood, hex(HOLLY) * (0.94 + 0.08 * lg), ice);
    // the sand's shading: darkest at the edge that sat deepest in the pan, fading inward over a few map pixels
    // (only along the cut edge itself: a few map pixels in, fading fast)
    let scorch = (1.0 - smoothstep(0.0, 3.5, dc)) * (1.0 - ice) * land;
    wood = mix(wood, wood * vec3f(0.5, 0.36, 0.26), scorch * 0.8);
    var col = mix(sea, wood, land);
    let in_medal_l = in_medal;
    col = mix(col, hex(KERF), kerf(dpx, 0.8 * k) * 0.95);
    col = mix(col, hex(KERF), kerf(snd / fwsn, 1.0) * 0.7 * land);
    col = mix(col, hex(KERF), kerf(hd / max(fwidth(hd), 1e-3), 0.6 * k) * 0.9 * land);
    // the medallion is one piece over everything: land, ice and their joins stop at its border
    col = mix(col, medal, in_medal_l);

    // ---- French polish: shellac rubbed on in many thin coats, a warm depth, and the lamp's gloss on the curve
    let n = G.v;
    let L = normalize(vec3f(-0.5, 0.6, 0.62));
    let diff = 0.55 + 0.55 * max(dot(n, L), 0.0);
    let Hh = normalize(L + vec3f(0.0, 0.0, 1.0));
    // (shellac's gloss is broad and soft, a sheen along the curve, with only a faint point of the lamp in it)
    let gloss = pow(max(dot(n, Hh), 0.0), 220.0) * 0.16 + pow(max(dot(n, Hh), 0.0), 18.0) * 0.1;
    col = col * vec3f(1.0, 0.94, 0.84) * diff + vec3f(1.0, 0.95, 0.86) * gloss;
    col *= 0.7 + 0.3 * pow(max(n.z, 0.0), 0.4);

    // ---- round the board: its edge strung in boxwood between ebony, and the table's baize beyond
    let felt = hex(BAIZE) * (0.82 + 0.18 * vnoise(ps * 1.3) + 0.08 * vnoise(ps * 0.07));
    let R = U.disc.z;
    let rad = length(ps - U.disc.xy) / R;
    var bg = felt * (1.0 - 0.35 * smoothstep(1.0, 2.4, rad));
    let band = rp - 1.0 * k;
    let ring = smoothstep(-0.5, 0.5, -band + 9.0 * k) * (1.0 - smoothstep(-0.5, 0.5, -band));
    let string_ = kerf(band - 4.5 * k, 1.6 * k);
    var edge = mix(hex(EBONY) * diff, hex(BOX) * diff, string_);
    edge += vec3f(0.9, 0.85, 0.75) * gloss;
    bg = mix(bg, edge, ring);
    bg *= 1.0 - 0.5 * (1.0 - smoothstep(0.0, 14.0 * k, rp - 9.0 * k)) * step(9.0 * k, rp);

    let out = mix(bg, col, inside);
    return vec4f(out * alpha, alpha);
}
