// The Science wing's Earth: a cyanotype (SOURCES.md › The wings' globes › Science), the blueprint
// process John Herschel found in 1842 and Anna Atkins made the first book of scientific photographs
// with: paper brushed with ferric ammonium citrate and potassium ferricyanide, dried in the dark, the
// specimen laid on it under glass and the sun let through; washed in water, where light reached it the
// paper turns Prussian blue, and under the specimen it stays white, paler blue wherever the specimen
// is thin enough to let some light by. Here the specimen is the Earth itself, laid on the paper as
// Atkins laid her algae: the land as a pressed frond (its rivers its veins, its mountains its thick
// parts), the sea a thinner film than the sky round it.

const BLUE = 0x163f85u;       // full exposure: deep Prussian blue
const BLUE_D = 0x0d2a63u;     // over-exposed, in the brush's heaviest coat
const PAPER = 0xeef1efu;      // the washed paper where no light came
const BRONZE = 0x5b6a4cu;     // the bronzing of the deepest blue, in raking light

fn ex(e: f32, coat: f32) -> vec3f {
    // the print's colour from its exposure 0..1 and the sensitiser's coat there (Prussian blue forms
    // in proportion; a thin coat never gets as deep)
    let deep = mix(hex(BLUE), hex(BLUE_D), smoothstep(0.85, 1.25, e * coat));
    return mix(hex(PAPER), deep, clamp(1.0 - exp(-2.6 * e * coat), 0.0, 1.0));
}

@fragment fn fs_main(in: FsIn) -> @location(0) vec4f {
    let pix = in.position.xy;
    let k = U.frame.z;
    let ps = pix / k;
    let alpha = H.a.y;
    let G = ground_at(U, pix);
    let F = facts(G);
    let inside = 1.0 - smoothstep(-0.5, 0.5, rim_px(G));
    let zoom = U.disc.w;

    // ---- the sensitiser, brushed on: long horizontal strokes, the coat heavier where a stroke began
    let sz = U.frame.xy / k;
    // (each stroke wet into the last, so one runs into the next with no seam between)
    let sy = ps.y / 38.0 + 0.6 * vnoise(vec2f(ps.x / 160.0, ps.y / 90.0));
    let along = ps.x / sz.x + vnoise(vec2f(3.0, sy)) * 0.3;
    var coat = 0.92 + 0.10 * vnoise(vec2f(ps.x / 7.0, ps.y / 2.2)) + 0.08 * (1.0 - smoothstep(0.0, 0.5, along));
    coat *= 0.95 + 0.1 * vnoise(vec2f(9.0 + ps.x / 400.0, sy));
    // the paper's fibres: a fine tooth where blue sits in the hollows
    let fibre = vnoise(ps * 1.6) * 0.5 + vnoise(ps * vec2f(4.0, 0.9) + 5.0) * 0.5;

    // ---- the specimen: how much light each part of the Earth let through to the paper
    // the land: a frond, thick and opaque where it is high, thinner in the lowlands, its rivers letting
    // light through as a leaf's veins do; its edge lifted off the paper a little in places, so the
    // light crept under it and the edge is soft there, sharp where the glass pressed it flat
    let lift = smoothstep(0.35, 0.8, vnoise3(G.g * 11.0)) * 2.6 + 0.5;
    let dpx = F.d / F.fwD;
    let land = smoothstep(-lift, lift, dpx);
    // (a pressed frond has no relief: only its thickness, which here is the ground's height, broadly)
    let thick = 0.72 + 0.16 * smoothstep(200.0, 3000.0, F.height);
    let vein = (1.0 - smoothstep(0.4, 1.4, abs(F.river) / F.fwR)) * smoothstep(0.6, 2.0, zoom * 1.3);
    var through_land = clamp(1.0 - thick, 0.02, 0.6);
    through_land = mix(through_land, 0.55, vein * 0.8);
    // the frond's own cells: the light comes through unevenly
    let cells = vnoise3(G.g * vec3f(28.0, 70.0, 28.0)) * 0.6 + vnoise3(G.g * 60.0 + 3.0) * 0.4;
    through_land *= 0.85 + 0.3 * cells;
    // the ice: opaque, the whitest
    // the ice: the thickest of the specimen, but not uniform: pressed unevenly, its crevassed surface lets a
    // little light by in a mottle, as a frond's thickest rib does
    let ice_cells = vnoise3(G.g * 40.0) * 0.6 + vnoise3(G.g * 130.0) * 0.4;
    through_land = mix(through_land, 0.04 + 0.16 * ice_cells, F.snow);
    // the sea: a thin film, darker over the deep water; the shelves paler, as a frond's margins are
    let through_sea = 0.5 + 0.18 * smoothstep(150.0, 3500.0, F.depth) - 0.25 * F.snow;
    var e = mix(through_sea, through_land, land);
    // the sphere is not flat on the paper: toward the limb it stood off the glass, and the light
    // reached under it (a soft paler-blue rim), and its edge cast a hard white line where it touched
    let rim = 1.0 - G.v.z;
    e = mix(e, 0.9, smoothstep(0.6, 1.0, rim) * 0.18);
    // where it touched the glass at its edge, a soft paler shadow rather than a drawn line
    let edge_line = 0.12 * (1.0 - smoothstep(0.0, 9.0 * k, abs(rim_px(G) + 2.0 * k)));
    // the washing: the water ran off downward, carrying a little loose blue in long tide marks
    let wash = smoothstep(0.62, 0.9, vnoise(vec2f(ps.x / 60.0, ps.y / 400.0))) * 0.12;
    var col = ex(e * (0.95 + 0.1 * fibre), coat);
    col = mix(col, ex(1.0, coat), wash * (1.0 - land));
    col = mix(col, hex(PAPER), edge_line);

    // ---- round the Earth: the paper's full exposure, with the sensitiser's ragged brushed edge
    // showing white paper at the screen's margin, and the bronzing of the heaviest coat
    // (the sheet is cut big enough for the Earth: no margin on a side the Earth runs past, so nothing of the
    // print lies beyond its paper)
    let R = U.disc.z;
    let mx = select(1e4, min(ps.x, sz.x - ps.x), U.disc.x - R > 40.0 && U.disc.x + R < sz.x - 40.0);
    let my = select(1e4, min(ps.y, sz.y - ps.y), U.disc.y - R > 40.0 && U.disc.y + R < sz.y - 40.0);
    let margin = min(mx, my);
    // (a brush's edge, not a pattern: a broad wander, the bristles' fine splay, and here and there a dry skip)
    let m = vec2f(ps.x + ps.y, ps.y - ps.x);
    let ragged = 8.0 + 14.0 * vnoise(m / 90.0) + 6.0 * vnoise(m / 17.0) + 3.0 * vnoise(m / 4.0)
        + 9.0 * smoothstep(0.8, 0.95, vnoise(m / 41.0 + 7.0));
    let coated = smoothstep(ragged - 1.0, ragged + 1.0, margin);
    var bg = ex(1.0 * (0.92 + 0.12 * fibre), coat);
    let bronze = smoothstep(1.05, 1.2, coat) * smoothstep(0.5, 0.9, fibre);
    bg = mix(bg, hex(BRONZE), bronze * 0.25);
    bg = mix(hex(PAPER) * (0.94 + 0.06 * fibre), bg, coated);

    // just outside the Earth, the paper it shaded as it stood off the glass: a soft, paler fringe
    let fringe = (1.0 - smoothstep(0.0, 14.0 * k, rim_px(G))) * (1.0 - inside);
    bg = mix(bg, ex(0.7 * (0.92 + 0.12 * fibre), coat), fringe * coated * 0.7);
    let out = mix(bg, col, inside);
    return vec4f(out * alpha, alpha);
}
