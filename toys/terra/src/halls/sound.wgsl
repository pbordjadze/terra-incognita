// The Sound wing's Earth: a gramophone record (SOURCES.md › The wings' globes › Sound). One groove,
// cut by a stylus swinging side to side as the sound drives it (a lateral cut), wound round the face the
// reader sees, from the label at its middle out to its rim, and turning slowly as a record on its
// platter does, while the Earth stands still under it as the music pressed in it. Where the
// Earth is sea the cutter was silent and the groove runs straight; where it is land it swings, more
// for higher ground. Nothing is printed: the continents show only as a record's loud passages do, by
// how its walls throw back the lamp. Between the grooves is the flat surface the trade calls the land.

const GROOVES = 110.0;        // turns of the spiral from the label to the rim
const LABEL0 = 0.15;          // the label's radius at the Earth's own size, radians from the face's middle
// the label's radius as drawn: the same on the screen however close the camera comes, so it never hides
// the land and lights it would cover if it grew with the Earth (set at the top of fs_main)
var<private> LABEL: f32 = 0.15;
const RUN = 0.04;             // the run-out: wider turns just outside the label
const SPIN = 0.05;            // its turns a second (far slower than 78 a minute, so the eye can follow)

@fragment fn fs_main(in: FsIn) -> @location(0) vec4f {
    let pix = in.position.xy;
    let k = U.frame.z;
    let ps = pix / k;
    let alpha = H.a.y;
    let G = ground_at(U, pix);
    let F = facts(G);
    let inside = 1.0 - smoothstep(-0.5, 0.5, rim_px(G));

    // ---- the face: the spiral's grooves, and closer in, more of them (a finer cut, an octave at a time)
    LABEL = LABEL0 / max(U.disc.w, 1.0);
    let colat = acos(clamp(G.v.z, -1.0, 1.0));          // 0 at the face's middle, a right angle at its rim
    let spin = (1.0 - H.a.z) * fract(H.a.x * SPIN);
    let phi = fract(atan2(G.v.y, G.v.x) / (2.0 * PI) + 0.5 - spin);   // 0..1 round the turn, as the record turns
    let x = (colat - LABEL) / (PI * 0.5 - LABEL);       // 0 at the label's edge, 1 at the rim
    // (a lake too small to hear is left in: the music doesn't fall silent for a pond)
    let land = smoothstep(-8.0, 10.0, F.d);
    let loud = land * (0.5 + 0.5 * smoothstep(0.0, 2500.0, F.height)) * (1.0 - 0.6 * F.snow);
    let oct = max(log2(max(U.disc.w, 1.0)) - 1.0, 0.0);
    let o0 = floor(oct);
    let w1 = smoothstep(0.2, 0.8, oct - o0);
    let n0 = GROOVES * exp2(o0);
    var col = face(G, x, phi, loud, n0) * (1.0 - w1) + face(G, x, phi, loud, n0 * 2.0) * w1;
    let n = G.v;
    let V = vec3f(0.0, 0.0, 1.0);
    let Ld = normalize(vec3f(-0.62, 0.58, 0.53));
    let diff = max(dot(n, Ld), 0.0);
    let black = hex(0x0b0908u);

    // ---- the run-in and run-out: the spiral's turns spaced wide where it leaves and meets each label
    let dn = colat - LABEL;
    let runz = (1.0 - smoothstep(0.0, RUN, dn)) * step(0.0, dn);
    let rr = fract(dn / RUN * 4.0 - phi);
    let run = (1.0 - smoothstep(0.0, 0.12, rr)) * runz;
    col = mix(col, black * 0.4, run * 0.8);

    // ---- the label: paper, printed in gold on red
    let lab = colat;
    let north = 1.0;
    let lfw = max(fwidth(lab), 1e-5);
    let on_label = 1.0 - smoothstep(-0.5, 0.5, (lab - LABEL) / lfw);
    let paper = mix(hex(0x161212u), hex(0x7a1820u), north);
    let gold = hex(0xc9a24au);
    let rings = max(pen_ring(lab, LABEL - 0.012, lfw, 1.2), pen_ring(lab, LABEL - 0.03, lfw, 0.7));
    let hole = 1.0 - smoothstep(-0.5, 0.5, (lab - 0.018) / lfw);
    // the label's paper is a hair proud of the shellac: a lit lip on the lamp's side, a shadow off the other
    let lip = (lab - LABEL) / lfw;
    let toward = dot(normalize(G.v.xy + vec2f(1e-4)), normalize(vec2f(-0.62, 0.58)));
    let fibres = 0.93 + 0.07 * vnoise3(G.g * 300.0);
    var labc = paper * fibres * (0.55 + 0.45 * diff);
    labc = mix(labc, gold * (0.6 + 0.6 * diff), rings);
    // the gold ring round the spindle, and the hole through to the turntable's dark
    labc = mix(labc, gold * (0.6 + 0.6 * diff), pen_ring(lab, 0.035, lfw, 1.0));
    // the spindle through the hole: steel, with the lamp's point on it
    let steel = vec3f(0.42, 0.43, 0.45) * (0.5 + 0.8 * pow(diff, 3.0));
    labc = mix(labc, steel, hole);
    labc = mix(labc, vec3f(0.0), pen_ring(lab, 0.018, lfw, 0.8) * 0.8);
    col = mix(col, labc, on_label);
    col = mix(col, col * 1.6 + 0.04, (1.0 - smoothstep(0.0, 1.5, abs(lip + 0.8))) * max(toward, 0.0) * 0.8);
    col *= 1.0 - 0.55 * (1.0 - smoothstep(0.0, 2.5, lip)) * step(0.0, lip) * max(-toward, 0.2);

    // ---- round it, the turntable: a felt mat, and the platter's rim with its strobe dots under a neon lamp
    let R = U.disc.z;
    let cpt = ps - U.disc.xy;
    let rad = length(cpt) / R;
    let felt = hex(0x0d0f0cu) * (0.85 + 0.3 * (vnoise(ps * 1.7) * 0.5 + vnoise(ps * 0.31) * 0.5));
    // the plinth past the platter: a walnut case, its grain run lengthwise, dim beyond the lamp's reach
    let wq = ps * vec2f(0.012, 0.15) + vec2f(0.0, 3.0 * vnoise(ps * vec2f(0.004, 0.02)));
    let grain = 0.5 + 0.5 * sin(wq.y * 6.0 + 4.0 * vnoise(wq * vec2f(1.0, 0.3)));
    let walnut = mix(hex(0x2a160bu), hex(0x4a2814u), grain * 0.7 + 0.3 * vnoise(ps * 0.08));
    var bg = felt * (1.0 - 0.3 * smoothstep(0.9, 2.2, rad));
    let ang = atan2(cpt.y, cpt.x);
    // the dots: four rows, each for a speed; the lamp flickers at the mains' rate and only the row that
    // matches the turn stands still (the Earth's turn matches none: they drift with the camera)
    let rp = (rad - 1.0) * R;                          // points out from the rim
    var strobe = 0.0;
    for (var row = 0; row < 2; row++) {
        let r0 = 7.0 + f32(row) * 6.0;
        let count = 180.0 + f32(row) * 12.0;
        let ph = fract(ang / (2.0 * PI) * count + spin * count * (1.0 + 0.013 * f32(row)));
        let dotm = (1.0 - smoothstep(0.32, 0.42, abs(ph - 0.5))) * (1.0 - smoothstep(1.4, 2.0, abs(rp - r0)));
        strobe = max(strobe, dotm);
    }
    // the neon lamp sits at the platter's upper left, as on a DJ's deck: brightest beside it, never dark
    let neon = exp(-sq((ang - 2.36) / 1.3)) * 0.5 + 0.5;
    // (the dots are the platter's own, pressed in its rim: lit by the lamp, quieter than the record)
    bg = mix(bg, hex(0xd9824au) * neon * 0.55, strobe * 0.8 * smoothstep(-0.5, 0.5, rp - 3.0));
    // the platter's chrome edge, catching the same lamp
    let chrome = pen(rp - 2.0, 1.0, 1.6 * k / 3.0 * 3.0);
    bg = mix(bg, vec3f(0.55, 0.56, 0.58) * (0.4 + 0.6 * max(dot(normalize(vec2f(cpt.x, -cpt.y)), normalize(vec2f(-0.62, 0.58))), 0.0)), chrome * 0.6);

    // the platter's outer edge, and the case beyond it, lit by the same lamp from the upper left
    let edge = rp - 24.0 * k / 3.0;
    let lampside = 0.35 + 0.65 * max(dot(normalize(vec2f(cpt.x, -cpt.y)), normalize(vec2f(-0.62, 0.58))), 0.0);
    bg = mix(bg, walnut * (0.55 + 0.6 * lampside) * (1.0 - 0.35 * smoothstep(1.4, 2.6, rad)), smoothstep(-0.5, 0.5, edge - 1.5));
    bg = mix(bg, vec3f(0.5, 0.51, 0.53) * lampside, pen(edge, 1.0, 1.4 * k) * 0.55);
    let out = mix(bg, col, inside);
    return vec4f(out * alpha, alpha);
}

// the record's face at a point with `N` turns from pole to pole: shellac, its grooves and the flat land
// between them, as the lamp and the room's window light them
fn face(G: Ground, x: f32, phi: f32, loud: f32, N: f32) -> vec3f {
    let s0 = x * N - phi;                               // across the grooves (each turn one further down)
    // the cutter's swing: two partials under a slow envelope, as an instrument's sound (in groove widths)
    // (the swing's phase runs along the groove: this turn's index and how far round it, at the turn's own
    // radius, so a wiggle is as long in the middle as at the rim)
    let s_turn = floor(x * N - phi);
    let r_turn = sin(LABEL + (s_turn + 0.5 + phi) / N * (PI * 0.5 - LABEL));
    let theta = (s_turn + phi) * 2.0 * PI * r_turn;
    let a1 = theta * 520.0;
    let a2 = theta * 1310.0 + 1.7;
    let sw = 0.42 * loud * (sin(a1) * 0.65 + sin(a2) * 0.35);
    let s = s0 + sw;
    let fs = max(fwidth(s0), 1e-5);                     // grooves a pixel
    let f = fract(s);
    // the groove: a V, its flanks at 45 degrees, 0.62 of a turn's width; the land between is flat
    let gw = 0.62;
    let across = (f - (1.0 - gw) * 0.5) / gw;
    let in_groove = step(0.0, across) * step(across, 1.0);
    let side = select(-1.0, 1.0, across > 0.5);
    let n = G.v;
    let tdir = normalize(cross(vec3f(0.0, 0.0, 1.0), n) + vec3f(1e-5, 0.0, 0.0));   // along the groove
    let b = normalize(cross(n, tdir));                  // across the groove, in the surface
    // the swing tilts the flanks along the run: its own slope, which is what scatters a loud passage
    let slope = 0.42 * loud * (cos(a1) * 520.0 * 0.65 + cos(a2) * 1310.0 * 0.35) / (N * 2.0 * PI);
    let bw = normalize(b + tdir * clamp(slope * 1.3, -1.2, 1.2));
    let nA = normalize(n * 0.7071 + bw * 0.7071);
    let nB = normalize(n * 0.7071 - bw * 0.7071);
    let nw = select(nB, nA, side > 0.0);
    let V = vec3f(0.0, 0.0, 1.0);
    let resolve = 1.0 - smoothstep(0.22, 0.45, fs);     // whether each groove can be seen
    // the lamp: a bulb above and to the left
    let Hl = normalize(normalize(vec3f(-0.62, 0.58, 0.53)) + V);
    // the room's window, high and wide behind the reader
    let Hw = normalize(normalize(vec3f(0.1, 0.85, 0.52)) + V);
    var light = vec3f(0.0);
    for (var j = 0; j < 2; j++) {
        let Hh = select(Hw, Hl, j == 0);
        let pw = select(9.0, 90.0, j == 0);
        let pl = select(24.0, 220.0, j == 0);
        let wall = pow(max(dot(nw, Hh), 0.0), pw);
        let flat = pow(max(dot(n, Hh), 0.0), pl);
        let mean = (pow(max(dot(nA, Hh), 0.0), pw) + pow(max(dot(nB, Hh), 0.0), pw)) * 0.5;
        let sp = mix(gw * mean + (1.0 - gw) * flat, mix(flat, wall, in_groove), resolve);
        // the grooves are a grating: the bulb's glint splits a little into colours along them
        let hue = fract(dot(Hh, bw) * 3.0 + 0.5 * side);
        let rainbow = 0.5 + 0.5 * cos(2.0 * PI * (hue + vec3f(0.0, 0.33, 0.67)));
        let tint = select(vec3f(0.16, 0.16, 0.18), mix(vec3f(1.0, 0.96, 0.9), rainbow, 0.25 * resolve * in_groove) * (1.0 - 0.45 * loud), j == 0);
        light += tint * sp;
    }
    // the groove's floor in shadow, deepest at its bottom
    let floor_ = in_groove * (1.0 - abs(across - 0.5) * 2.0);
    let shade = mix(1.0 - gw * 0.3, 1.0 - 0.6 * floor_, resolve);
    let diff = max(dot(n, normalize(vec3f(-0.62, 0.58, 0.53))), 0.0);
    var c = hex(0x0d0b0au) * (0.7 + 0.5 * diff) * shade + light;
    // a loud passage, from arm's length, reads paler: its swinging walls catch the light at every angle
    c += vec3f(0.26, 0.245, 0.23) * loud * (0.45 + 0.55 * diff) * (1.0 - 0.15 * resolve);
    // the limb: the lacquer glosses toward the edge
    c *= 0.6 + 0.4 * pow(G.v.z, 0.35);
    return c;
}

// a ring at distance r0 (radians) from a pole, `w` pixels wide
fn pen_ring(d: f32, r0: f32, fw: f32, w: f32) -> f32 {
    return pen(d - r0, fw, w * U.frame.z / 2.0);
}

fn pen(d: f32, fw: f32, width: f32) -> f32 {
    return 1.0 - smoothstep(width * 0.5 - 0.6, width * 0.5 + 0.6, abs(d) / max(fw, 1e-5));
}
