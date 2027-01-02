#!/usr/bin/env node
// The web page's pace while the toy is calm (toy-kit's Toy::calm: the bare Earth's slow turn; index.html's
// `pace`), played at every common screen's rate with no browser: at most 60 frames a second on a screen of 100 Hz
// or more, every frame on a slower one. Before steam press reading 5 the page let go every callback sooner than
// a 60th after the last frame drawn, so a 75 Hz monitor drew 37 frames a second and a 90 Hz phone 45.
// Also: a toy that isn't calm draws every callback, and a rate that changes midway (a window dragged to another
// screen) settles to the new one.
//
//     node tools/toys/web_pace_check.cjs [index.html]
//
// Reads `pace` out of the page (from `function pace(` to the first line that is only `}`), so it checks the
// page as shipped. Exits 1 on any failure. Run by ci/lint.sh.
'use strict';
const fs = require('fs');
const path = require('path');

const file = process.argv[2] || path.join(__dirname, '../../toys/terra-web/index.html');
const src = fs.readFileSync(file, 'utf8');
const m = src.match(/^function pace\([\s\S]*?\n\}\n/m);
if (!m) { console.log(`FAIL ${file}: no \`function pace(\` in the page`); process.exit(1); }
const pace = new Function(`${m[0]}; return pace;`)();
// (and the page's own frames ask it: `tick` lets a callback go when `pace(pacer, ...)` says so)
if (!/^function tick\(at\) \{[\s\S]*?if \(!pace\(pacer, at, /m.test(src)) { console.log(`FAIL ${file}: \`tick\` doesn't ask \`pace(pacer, ...)\``); process.exit(1); }

// `hz` callbacks a second for `seconds`, with a browser's jitter of up to 0.3 ms: the frames drawn a second in
// the last half, and the longest wait between two drawn
function play(hz, seconds, calm, from = { gap: 1000 / 60, last: -1, next: 0 }, t0 = 0, whole = false) {
  const s = from, drawn = [];
  let r = 12345;
  const jitter = () => { r = (r * 1103515245 + 12345) % 2147483648; return (r / 2147483648 - 0.5) * 0.6; };
  const n = Math.round(hz * seconds);
  for (let i = 0; i < n; i++) {
    const at = t0 + (1000 * i) / hz + jitter();
    if (pace(s, at, calm)) drawn.push(at);
  }
  const half = whole ? t0 : t0 + 500 * seconds, late = drawn.filter(t => t >= half);
  let gap = 0;
  for (let i = 1; i < late.length; i++) gap = Math.max(gap, late[i] - late[i - 1]);
  return { fps: (late.length - 1) / ((late[late.length - 1] - late[0]) / 1000), gap, s, end: t0 + (1000 * n) / hz };
}

const bad = [];
const near = (a, b, tol) => Math.abs(a - b) <= tol;
for (const hz of [50, 60, 75, 90, 100, 120, 144, 165, 240]) {
  const calm = play(hz, 6, true);
  const want = hz >= 100 ? 60 : hz;
  if (!near(calm.fps, want, 1.5)) bad.push(`${hz} Hz, calm: ${calm.fps.toFixed(1)} frames a second, not ${want}`);
  // (a fast screen's wait as few of its callbacks as a 60th takes, rounded up; a slow one's, one)
  const most = (hz >= 100 ? Math.ceil(hz / 60) : 1) * 1000 / hz + 1;
  if (calm.gap > most) bad.push(`${hz} Hz, calm: a wait of ${calm.gap.toFixed(1)} ms between frames (at most ${most.toFixed(1)})`);
  const busy = play(hz, 3, false);
  if (!near(busy.fps, hz, 1.5)) bad.push(`${hz} Hz, not calm: ${busy.fps.toFixed(1)} frames a second, not every one of ${hz}`);
}
// a window dragged from a 120 Hz screen to a 75 Hz one, and back
const a = play(120, 4, true);
const b = play(75, 4, true, a.s, a.end);
if (!near(b.fps, 75, 1.5)) bad.push(`120 then 75 Hz, calm: ${b.fps.toFixed(1)} frames a second on the 75 Hz screen, not 75`);
const c = play(120, 4, true, b.s, b.end);
if (!near(c.fps, 60, 1.5)) bad.push(`75 then 120 Hz, calm: ${c.fps.toFixed(1)} frames a second back on the 120 Hz screen, not 60`);
// the page hidden a minute (no callbacks), then shown: it draws at once and paces on from there
// (measured from the first frame back: it paces again within a few callbacks, not after half a second)
const d = play(120, 1, true, c.s, c.end + 60000, true);
if (!near(d.fps, 60, 4)) bad.push(`after a minute hidden, calm at 120 Hz: ${d.fps.toFixed(1)} frames a second, not 60`);

for (const x of bad) console.log('FAIL ' + x);
console.log(bad.length ? `${bad.length} failures` : 'ok: the calm page draws at most 60 a second on a fast screen, every frame on a slower one');
process.exit(bad.length ? 1 : 0);
