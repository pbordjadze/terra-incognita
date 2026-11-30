// The slide: the Earth as Carpenter & Westley's astronomical rackwork slides painted it (London, c. 1850;
// SOURCES.md › The lantern): a printed outline on glass coloured by hand in transparent varnish colours,
// a lacquer over all, the disc turning in its toothed brass ring before a fixed glass, and round it the
// black ground that keeps every other ray of the lamp off the screen. This pass draws what the glass lets
// through (its transmittance, 0..1 in each of red, green and blue), as if held against white light; the
// screen pass (screen.wgsl) is the lantern: the lamp, the lens, the screen.
//
// Colour is laid as glazes are: each pigment absorbs (Beer–Lambert), and coats multiply. A painter has
// a few pots, not a photograph: the month's ground is read only to choose which pot a region gets.

@group(0) @binding(0) var<uniform> U: View;
@group(1) @binding(0) var geoTex: texture_2d<f32>;
@group(1) @binding(1) var terrainTex: texture_2d<f32>;
@group(1) @binding(2) var floorTex: texture_2d<f32>;
@group(1) @binding(3) var iceTex: texture_2d_array<f32>;
@group(1) @binding(4) var landA: texture_2d<f32>;
@group(1) @binding(5) var landB: texture_2d<f32>;
@group(1) @binding(6) var linearS: sampler;

struct Lamp {
    a: vec4f,    // seconds, the flame's flicker (0 still), the dissolver (1 open), Reduce Motion
    sun: vec4f,  // the sun's direction in the world, and the night glass's strength (0 none)
    b: vec4f,    // the aperture's radius (points), the slip glass's softness (radians), unused, unused
    c: vec4f,    // the disc's centre (points), pixels a point, the camera's longitude (degrees)
};
@group(2) @binding(0) var<uniform> L: Lamp;

// absorbances of the pots, per unit of a thick coat (red, green, blue): what each takes out of white
const PRUSSIAN = vec3f(2.10, 0.95, 0.22);   // Prussian blue: kills red, passes blue
const GAMBOGE = vec3f(0.04, 0.30, 2.30);    // gamboge: a clear yellow, kills blue
const SIENNA = vec3f(0.22, 0.80, 1.95);     // burnt sienna: a warm earth
const LAKE = vec3f(0.08, 1.60, 0.75);       // crimson lake: the rose of the rim's shading
const UMBER = vec3f(0.90, 1.10, 1.40);      // the night's glaze: a thin umber-black, warm, never opaque
const LACQUER = vec3f(0.00, 0.025, 0.11);   // the lacquer over all, yellowed a little with age
const INK = vec3f(3.4, 3.5, 3.6);           // the copper-plate's printing ink, almost opaque

fn glaze(k: vec3f, c: f32) -> vec3f { return exp(-k * max(c, 0.0)); }

// a brush's streaks: noise stretched along the stroke (the direction `dir` in the plane `p` lives in)
fn streaks(p: vec2f, dir: vec2f, len: f32, wid: f32) -> f32 {
    let q = vec2f(dot(p, dir) / len, dot(p, vec2f(-dir.y, dir.x)) / wid);
    return vnoise(q) * 0.6 + vnoise(q * 2.13 + 7.1) * 0.4;
}

@fragment fn fs_main(in: FsIn) -> @location(0) vec4f {
    let pix = in.position.xy;
    let k = U.frame.z;
    let R = U.disc.z * k;
    let zoom = U.disc.w;
    let G = ground_at(U, pix);
    let rr = sqrt(G.r2);
    let ringpx = (rr - 1.0) * R;
    let fwRing = fwidth(ringpx);
    let gr = uv_grad(G.uv);
    // ---- the map's facts (every derivative first)
    let g = textureSampleGrad(geoTex, linearS, G.uv, gr.dx, gr.dy);
    let t = textureSampleGrad(terrainTex, linearS, G.uv, gr.dx, gr.dy);
    var fine = (g.r * 255.0 - 128.0) / 8.0;
    let coarse = (g.g * 255.0 - 128.0) * 2.0;
    let gdims = vec2f(textureDimensions(geoTex));
    let glod = log2(max(max(length(gr.dx * gdims), length(gr.dy * gdims)), 1e-5));
    let wob = smoothstep(-1.6, -3.0, glod);
    let o = vec2f(0.6) / gdims;
    let f4 = (textureSampleLevel(geoTex, linearS, G.uv + vec2f(o.x, o.y), 0.0).r + textureSampleLevel(geoTex, linearS, G.uv + vec2f(-o.x, o.y), 0.0).r
            + textureSampleLevel(geoTex, linearS, G.uv + vec2f(o.x, -o.y), 0.0).r + textureSampleLevel(geoTex, linearS, G.uv + vec2f(-o.x, -o.y), 0.0).r) * 0.25;
    fine = mix(fine, (f4 * 255.0 - 128.0) / 8.0 + 0.45 * (vnoise3(G.g * 700.0) - 0.5), wob);
    let d = select(fine, coarse, abs(coarse) > 14.0);
    let fwD = max(fwidth(d), 1e-5);
    let hill = (t.r * 255.0 - 128.0) / 127.0;
    let height = t.g * 255.0 - 128.0;
    // the painter's eye: the ground's broad colour only (a coarse mip), to choose the pot
    let broad = mix(textureSampleLevel(landA, linearS, G.uv, 5.5).rgb, textureSampleLevel(landB, linearS, G.uv, 5.5).rgb, U.time.w);
    let ice = mix(textureSampleLevel(iceTex, linearS, G.uv, i32(U.time.y), 0.0).r,
                  textureSampleLevel(iceTex, linearS, G.uv, i32(U.time.z), 0.0).r, U.time.w);
    let fl = (textureSampleGrad(floorTex, linearS, G.uv, gr.dx, gr.dy).r * 255.0 - 128.0) / 127.0;
    // the coast's distance in pixels on the screen, and on the glass (scaled with the slide)
    let dpx = d / fwD;

    // ---- the hand colouring. It never sits exactly in the print: the wash's own edge wanders off the
    // printed coast by a little, in places short of it, in places over it (registration by eye)
    let wander = (vnoise3(G.g * 38.0) - 0.5) * 2.2 + (vnoise3(G.g * 160.0 + 3.0) - 0.5) * 0.9;
    let dw = d - wander * fwD * k * 0.9 / max(sqrt(zoom), 1.0);       // the wash's edge, in d's units
    let landw = smoothstep(-0.6, 0.6, dw / fwD);
    // brushwork: the sea laid in long strokes east–west (the disc turned under the brush), the land in
    // shorter dabs; both in the glass's own coordinates, so they turn with it
    let east = normalize(vec2f(cos(G.lat), 0.0001));
    let pg = vec2f(G.lon * cos(G.lat), G.lat) * 180.0 / PI;           // degrees on the glass
    let sea_streak = streaks(pg + vec2f(vnoise(pg * 0.05) * 6.0, 0.0), vec2f(1.0, 0.08), 9.0, 0.55);
    let land_dab = streaks(pg, normalize(vec2f(1.0, 0.6)), 2.2, 0.9);
    // where a wash pools: the varnish colour runs to its own edge and dries darker there
    let pool_sea = exp(-max(-dw, 0.0) / (0.9 * fwD * k / max(sqrt(zoom), 1.0)));
    let pool_land = exp(-max(dw, 0.0) / (0.7 * fwD * k / max(sqrt(zoom), 1.0)));

    // the sea: Prussian blue, a second coat over the deep water (the floor's depth only grades it)
    let depthM = -min(height, 0.0) * 87.0;
    var c_sea = 0.42 + 0.28 * smoothstep(200.0, 4200.0, depthM) + 0.05 * fl;
    c_sea = c_sea * (0.82 + 0.36 * sea_streak) + 0.30 * pool_sea;
    // the land: a pot by the ground's broad colour (forest, plain, desert), mixed on the glass
    let greenness = clamp((broad.g - 0.5 * (broad.r + broad.b)) * 9.0, 0.0, 1.0);
    let dry = clamp((broad.r - broad.b) * 7.0 - 0.4, 0.0, 1.0) * (1.0 - greenness);
    let lightness = dot(broad, vec3f(0.33));
    let snow = max(smoothstep(0.86, 0.93, lightness) * smoothstep(-0.06, 0.0, broad.b - broad.r), smoothstep(-1.10, -1.18, G.lat));
    let coat = (0.80 + 0.40 * land_dab) + 0.35 * pool_land;
    var a_land = GAMBOGE * 0.75 * coat;
    a_land += PRUSSIAN * 0.42 * greenness * coat;
    a_land += SIENNA * 0.55 * dry * coat;
    // mountains: the colour laid heavier where the ground is high (not shading: a thicker coat)
    a_land += SIENNA * 0.25 * smoothstep(800.0, 3000.0, max(height, 0.0) * 87.0);
    a_land *= 1.0 - snow;                                                  // the ice caps left bare glass
    let a_sea = PRUSSIAN * c_sea * (1.0 - smoothstep(0.35, 0.6, ice));   // the pack ice left bare too
    // (the night is painted as night: on its glass the land's day colours are left off, so the dark side
    // is the glaze's own deep blue-black, not yellow under blue)
    let sunp = L.sun.xyz;
    let nightp = (1.0 - smoothstep(-L.b.y, L.b.y, dot(G.g, sunp))) * L.sun.w;
    var A = mix(a_sea, a_land * (1.0 - 0.75 * nightp), landw);

    // the sphere: the rim shaded in a ring of crimson lake and umber, as the slides round a planet
    let z = G.v.z;
    A += (LAKE * 0.35 + UMBER * 0.55) * pow(1.0 - z, 2.2);

    // the slip glass before the disc: the night side washed in umber, its edge a soft brushed band
    let sun = L.sun.xyz;
    let cosz = dot(G.g, sun);
    let soft = L.b.y;
    let band = (vnoise3(G.g * 9.0) - 0.5) * 0.06 + (vnoise3(G.g * 40.0) - 0.5) * 0.02;
    let nightw = (1.0 - smoothstep(-soft, soft, cosz + band)) * L.sun.w;
    A += (UMBER * 2.5 + PRUSSIAN * 1.1) * nightw * (0.95 + 0.1 * streaks(pix / k, normalize(vec2f(1.0, -0.3)), 40.0, 3.0));

    // the lacquer over all, with its seeds of air
    A += LACQUER * (0.9 + 0.2 * vnoise(pix / 60.0));
    var T = exp(-A);

    // ---- the copper plate: the coast and the hour lines, printed in black before the colour
    // (its line swells and thins as a graver's does)
    let graver = 0.75 + 0.5 * vnoise3(G.g * 90.0);
    let kk = clamp(zoom, 1.0, 6.0);
    let coastw = 0.62 * k * (0.55 + 0.9 * (graver - 0.75) / 0.5) * min(pow(kk, 0.25), 1.4);
    let coast = stroke(d, coastw, fwD);
    // the meridians every fifteen degrees, an hour of the Earth's turning apart, and the equator and
    // tropics, printed finer
    let mer = abs(fract(G.lon / (PI / 12.0) + 0.5) - 0.5) * (PI / 12.0) * cos(G.lat);
    let par = abs(G.lat);
    let trop = abs(abs(G.lat) - 23.44 * PI / 180.0);
    let fwm = max(fwidth(G.lon) * cos(G.lat), 1e-6);
    let fwp = max(fwidth(G.lat), 1e-6);
    let hair = 0.55 * k;
    var lines = stroke(mer, hair, fwm) * 0.75 * (1.0 - smoothstep(1.30, 1.40, abs(G.lat)));
    lines = max(lines, stroke(par, hair * 1.3, fwp) * 0.85);
    // the tropics dotted, as the engraved globes dot them
    let dots = step(0.5, fract(G.lon * 180.0 / PI / 1.5));
    lines = max(lines, stroke(trop, hair, fwp) * 0.75 * dots);
    lines *= 1.0 - 0.5 * nightw;
    let ink = max(coast * 0.95, lines * 0.6);
    T *= mix(vec3f(1.0), glaze(INK, 1.0), ink);

    // ---- the disc's own edge: the glass ends a hair outside the Earth (the brass ring holds it), and
    // round it is the fixed glass's black ground: lamp black in varnish, never perfectly opaque,
    // brushed on, with a few scratches and pin-holes where the light gets through
    let edge = smoothstep(-0.5, 0.5, -ringpx / max(fwRing, 1e-5));
    let ps = pix / k;                                                       // points, fixed to the glass
    let black_streak = streaks(ps, normalize(vec2f(1.0, 0.35)), 120.0, 7.0) * 0.6 + vnoise(ps / 90.0) * 0.4;
    // (the lamp black is laid thin enough that the limelight glows through it a deep umber: the
    // projected disc of light shows round the Earth, as a lantern's does in a dark hall)
    var ground = vec3f(0.0085, 0.0074, 0.0066) * (0.75 + 0.5 * black_streak);
    // the stars, pricked through the black with needles of different sizes (Fell): a few large, many
    // fine, fixed to the glass; a needle's hole lets the lamp straight through
    for (var lvl = 0; lvl < 2; lvl++) {
        let cellsz = select(26.0, 11.0, lvl == 1);
        let cp = ps / cellsz;
        let cell = floor(cp);
        let hsel = hash2(cell + vec2f(f32(lvl) * 17.0, 3.0));
        let at = cell + vec2f(hash2(cell + 5.1), hash2(cell + 9.7)) * 0.8 + 0.1;
        let dist = length(cp - at) * cellsz;                          // points
        let needle = select(0.55 + 0.7 * pow(hash2(cell + 2.3), 3.0), 0.32, lvl == 1);
        let keep = select(0.55, 0.35, lvl == 1);
        let hole = exp(-sq(dist / max(needle, 0.5))) * step(hsel, keep);
        ground = max(ground, vec3f(hole * select(1.0, 0.55, lvl == 1)));
    }
    // scratches: a few long faint lines across the black (a slide handled for years)
    for (var i = 0; i < 5; i++) {
        let fi = f32(i);
        let a0 = hash2(vec2f(fi, 3.1)) * PI;
        let dir = vec2f(cos(a0), sin(a0));
        let c0 = vec2f(hash2(vec2f(fi, 7.7)), hash2(vec2f(fi, 9.3))) * U.frame.xy / k;
        let dd = abs(dot(ps - c0, vec2f(-dir.y, dir.x)));
        let along = dot(ps - c0, dir);
        let len = 30.0 + 90.0 * hash2(vec2f(fi, 1.9));
        let s = (1.0 - smoothstep(0.15, 0.55, dd)) * (1.0 - smoothstep(len * 0.6, len, abs(along)));
        ground += vec3f(0.05, 0.045, 0.04) * s * hash2(vec2f(fi, 2.2));
    }
    // the toothed brass ring that holds the Earth's glass and turns it: opaque, so on the screen a
    // silhouette, its teeth (one every three degrees of the turn) moving as the Earth turns
    let rp = ringpx / k;                                                    // points out from the Earth's edge
    let ang = atan2(pix.y - U.disc.y * k, pix.x - U.disc.x * k);
    let teeth = 120.0;
    let ph = fract(ang / (2.0 * PI) * teeth + L.c.w / 3.0);
    let tooth = smoothstep(0.18, 0.26, ph) * (1.0 - smoothstep(0.62, 0.70, ph));
    let body = smoothstep(0.6, 1.4, rp) * (1.0 - smoothstep(5.6, 6.4, rp));
    let tip = smoothstep(5.6, 6.4, rp) * (1.0 - smoothstep(8.6, 9.4, rp)) * tooth;
    let brass = max(body, tip);
    ground *= 1.0 - brass;
    // the bare glass between the Earth's paint and the ring: a hair of the lamp itself
    ground += vec3f(0.55, 0.5, 0.42) * (1.0 - smoothstep(0.0, 0.9, rp)) * step(0.0, rp);
    let out = mix(ground, T, edge);
    return vec4f(out, 1.0);
}
