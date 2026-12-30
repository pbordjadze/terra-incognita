#!/usr/bin/env node
// Plays every toy of a Terra web build as a reader would, in Chromium's WebGPU (or its WebGL2 fallback), and
// fails on what a reader would see go wrong: the page stopping (a panic: "Terra Forma stopped here"), a shader
// or validation error, a toy that won't open, won't go back to the Earth, or draws nothing at all, a save that
// isn't JSON or holds NaN, and (with --minutes) WebAssembly memory still growing late in a long run.
//
// Each toy, on a fresh page at a phone's size: its link (#<id>) and the card's Open; taps, a drag, a hold, a
// pinch, three fingers lifted out of order, a cancelled drag, the mouse's wheel; its sheet, every switch off
// and on again, "Show me", the museum's wings; rotated, made small and large, resized every frame for a
// second; hidden and shown (the save written then); Reduce Motion and dark mode switched; then Escape back to
// the Earth and the toy opened again. The visits endpoint is stubbed: nothing leaves the machine.
//
//     bash tools/toys/web_build.sh /tmp/web && python3 -m http.server -d /tmp/web 8765 &
//     xvfb-run -a node tools/toys/web_play_check.cjs http://127.0.0.1:8765/ [--out dir] [--webgl]
//         [--minutes N] [--slow K] [--deadline M] [--crates a,b,...] [toy id ...]
//
// --out keeps a screenshot of each toy after play; --webgl takes the page's WebGL2 fallback (navigator.gpu
// finds no adapter); --minutes keeps playing each toy N minutes (random touches, a switch now and then) and
// samples its WebAssembly memory; --slow K throttles the CPU K times (DevTools' throttling, as a cheap phone);
// --crates plays the doors that open those crates (CI's plan: what a change touched), or a sample (`changed`).
// With no ids it reads them from toys/terra/src/doors/. Headed under xvfb on SwiftShader (headless loses the
// device, as web_toys_check.cjs): software rendering, many times slower than a real GPU, so timings here are
// only reported. A device lost on SwiftShader is reported, not failed, up to MAX_LOST toys. Exits 1 on any
// failure. Needs the pre-installed Playwright.
//
// A toy whose page stops answering (a call into it waits for good: its main thread or its GPU process hung)
// is given up after DEADLINE minutes (times --slow, plus --minutes; --deadline sets it), named with the step it hung in, and the next toy is played on a fresh
// browser (a relaunch that fails ends the run, failed): on Dec 22 a hang in Huddle held CI's web job until its 90-minute limit, so main's web never went out.
'use strict';
const { chromium } = require('playwright');
const fs = require('fs');
const path = require('path');
const MAX_LOST = 2;
const FLAGS = ['--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-vulkan=swiftshader', '--use-angle=swiftshader',
  '--autoplay-policy=no-user-gesture-required'];
const PHONE = { width: 390, height: 844 };
// minutes one toy may take at most and still pass: the page's loading (up to 2), two openings (up to 4 each), two
// screenshots (up to 2 each) and its play (about 1); a toy plays in about one. Scaled by --slow, plus --minutes.
const DEADLINE = 16;

// each door of Terra's: its id and the crate it opens (its `open: rooms::open::<crate::Toy>`)
function doors() {
  const dir = path.join(__dirname, '../../toys/terra/src/doors');
  // (backlog.rs holds the finished toys held back behind Terra's `backlog` feature, not in a web build)
  return fs.readdirSync(dir).filter(f => f !== 'backlog.rs').flatMap(f => fs.readFileSync(path.join(dir, f), 'utf8').split(/(?=\bid: ")/).slice(1)
    .map(e => ({ id: e.match(/id: "([a-z]+)"/)[1], crate: (e.match(/open::<([a-z_]+)::/) || e.match(/\b([a-z_]+)::/) || [])[1] })));
}
const ids = () => doors().map(d => d.id);
// The toys a change touched (CI's plan, as crate names): those Terra holds; a change to Terra, the kit or the
// web frame alone plays SAMPLE, a few that between them use most of the kit; at most MOST, so the job stays short.
const SAMPLE = ['murmuration', 'quake', 'victoria', 'strokkur', 'aurora'];
const MOST = 8;
function changed(crates) {
  const all = doors(), own = all.filter(d => crates.includes(d.crate)).map(d => d.id);
  // (none of its own, or every toy: a change to what they share, which the plan checks in every toy)
  return (own.length && own.length < all.length ? own : SAMPLE).slice(0, MOST);
}

function args() {
  const a = process.argv.slice(2), o = { out: null, webgl: false, minutes: 0, slow: 0, deadline: DEADLINE, ids: [] };
  for (let i = 0; i < a.length; i++) {
    if (a[i] === '--out') o.out = a[++i];
    else if (a[i] === '--webgl') o.webgl = true;
    else if (a[i] === '--minutes') o.minutes = Number(a[++i]);
    else if (a[i] === '--slow') o.slow = Number(a[++i]);
    else if (a[i] === '--deadline') o.deadline = Number(a[++i]);
    else if (a[i] === '--crates') o.crates = a[++i].split(',').filter(Boolean);
    else if (!o.url) o.url = a[i];
    else o.ids.push(a[i]);
  }
  if (!o.url || !(o.minutes >= 0) || !(o.deadline > 0)) { console.error('usage: web_play_check.cjs <url> [--out dir] [--webgl] [--minutes N] [--slow K] [--deadline M] [--crates a,b] [toy id ...]'); process.exit(2); }
  return o;
}

// before the page's own script: the WebAssembly memory found (for --minutes), the frames' gaps, and a way to
// say the page is hidden (a headed page under xvfb never is)
function init(webgl) {
  if (webgl && navigator.gpu) navigator.gpu.requestAdapter = async () => null;
  window.__gaps = []; let last = 0;
  const raf = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = cb => raf(t => { if (last) window.__gaps.push(t - last); last = t; cb(t); });
  const grab = r => { const m = r && (r.instance || r).exports && (r.instance || r).exports.memory; if (m) window.__mem = m; return r; };
  for (const k of ['instantiate', 'instantiateStreaming']) {
    const f = WebAssembly[k];
    WebAssembly[k] = (...x) => f.apply(WebAssembly, x).then(grab);
  }
  let hidden = false;
  Object.defineProperty(document, 'hidden', { get: () => hidden, configurable: true });
  Object.defineProperty(document, 'visibilityState', { get: () => (hidden ? 'hidden' : 'visible'), configurable: true });
  window.__hide = h => { hidden = h; document.dispatchEvent(new Event('visibilitychange')); };
}

// fingers as the page's own pointer events on the canvas, so several can be down at once
async function fingers(p, steps) {
  await p.evaluate(steps => {
    const c = document.getElementById('terra');
    const r = c.getBoundingClientRect();
    for (const [type, id, x, y] of steps) {
      c.dispatchEvent(new PointerEvent(type, { pointerId: id, clientX: r.left + x * r.width, clientY: r.top + y * r.height,
        bubbles: true, cancelable: true, pointerType: 'touch', isPrimary: id === 1, buttons: type === 'pointerup' ? 0 : 1 }));
    }
  }, steps);
}
const tap = (id, x, y) => [['pointerdown', id, x, y], ['pointerup', id, x, y]];
function drag(id, x0, y0, x1, y1, n, end = 'pointerup') {
  const s = [['pointerdown', id, x0, y0]];
  for (let i = 1; i <= n; i++) s.push(['pointermove', id, x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n]);
  s.push([end, id, x1, y1]);
  return s;
}

// a deterministic stream of numbers, so a failure is played the same again
function rng(seed) { let s = seed >>> 0 || 1; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }

const inside = p => p.evaluate(() => !document.getElementById('react').hidden);
const stoppedText = p => p.evaluate(() => { const s = document.getElementById('status'); return s.style.display === 'block' ? s.textContent : ''; });
async function until(p, f, ms) { const t0 = Date.now(); while (Date.now() - t0 < ms) { if (await f()) return true; await p.waitForTimeout(200); } return false; }
async function pressOpen(p) {
  return p.evaluate(() => { const b = [...document.querySelectorAll('#marks button')].find(b => /^Open /.test(b.getAttribute('aria-label') || '')); if (b) b.click(); return !!b; });
}
async function openToy(p, ms) {
  return until(p, async () => { await pressOpen(p); return inside(p); }, ms);
}

// how much a screenshot varies: 0 for a canvas of one colour (nothing drawn)
async function spread(p) {
  const png = await p.screenshot({ timeout: 120000 });
  return p.evaluate(async b64 => {
    const img = new Image(); img.src = 'data:image/png;base64,' + b64; await img.decode();
    const c = document.createElement('canvas'); c.width = 64; c.height = 64;
    const g = c.getContext('2d'); g.drawImage(img, 0, 0, 64, 64);
    const d = g.getImageData(0, 0, 64, 64).data; let lo = 255, hi = 0;
    for (let i = 0; i < d.length; i += 4) { const v = (d[i] + d[i + 1] + d[i + 2]) / 3; lo = Math.min(lo, v); hi = Math.max(hi, v); }
    return hi - lo;
  }, png.toString('base64'));
}

// the sheet: opened from its mark, every switch off and on, "Show me", the wings, closed with Escape
async function sheet(p, note) {
  // (the first press may only end the first visit's demo line: pressed until the sheet is up)
  const shown = () => p.evaluate(() => getComputedStyle(document.getElementById('card')).display === 'block');
  let mark = null;
  for (let k = 0; k < 3 && !await shown(); k++) {
    mark = await p.evaluate(() => { const b = [...document.querySelectorAll('#marks button')].find(b => /About this toy|Show me/.test(b.getAttribute('aria-label') || '')); if (b) b.click(); return b ? b.getAttribute('aria-label') : null; });
    if (!mark) { note('no mark to open its sheet'); return 0; }
    await until(p, shown, 2500);
  }
  if (!await shown()) { note(`its sheet never opened (${mark})`); return 0; }
  const n = await p.evaluate(() => document.querySelectorAll('#card .sws input').length);
  for (let i = 0; i < n; i++) {
    for (let k = 0; k < 2; k++) {
      await p.evaluate(i => document.querySelectorAll('#card .sws input')[i]?.click(), i);
      await p.waitForTimeout(700);
    }
  }
  // every switch held to the state it was set to (the kit echoes its state back)
  const off = await p.evaluate(() => [...document.querySelectorAll('#card .sws input')].map((x, i) => [i, x.checked]).filter(([, c]) => !c).map(([i]) => i));
  for (const link of ['Where this comes from', 'Back to the rules']) {
    await p.evaluate(t => [...document.querySelectorAll('#card button')].find(b => b.textContent === t)?.click(), link);
    await p.waitForTimeout(500);
    const wings = await p.evaluate(() => document.querySelectorAll('#card [role=tab], #card .doors button').length);
    for (let w = 0; w < wings; w++) { await p.evaluate(w => document.querySelectorAll('#card [role=tab], #card .doors button')[w]?.click(), w); await p.waitForTimeout(300); }
  }
  await p.evaluate(() => [...document.querySelectorAll('#card button')].find(b => b.textContent === 'Show me')?.click());
  await p.waitForTimeout(2500);
  // "Show me" closes the sheet for its demo; Escape then ends the demo (and only that)
  if (await shown()) { await p.keyboard.press('Escape'); await until(p, async () => !await shown(), 2000); }
  else { await p.keyboard.press('Escape'); await p.waitForTimeout(600); }
  return { n, off };
}

// `w` is what the watchdog reads if the page stops answering: the context, the step under way, and what was seen
async function play(b, o, id, w) {
  const ctx = await b.newContext({ viewport: PHONE, deviceScaleFactor: 1, hasTouch: true });
  w.ctx = ctx; w.at = 'its page';
  await ctx.route(/workers\.dev/, r => r.fulfill({ status: 204, body: '' }));
  await ctx.addInitScript(init, o.webgl);
  const p = await ctx.newPage();
  const notes = w.notes = [];
  // what went wrong, each once (a shader error logs every frame)
  const bad = w.bad = []; const seen = new Set();
  bad.push = (...xs) => { for (const x of xs) if (!seen.has(x)) { seen.add(x); Array.prototype.push.call(bad, x); } return bad.length; };
  let lost = false, refused = false;
  p.on('pageerror', e => bad.push('pageerror: ' + String(e).split('\n')[0]));
  p.on('console', m => {
    const t = m.text();
    if (/device.*lost|lost.*device/i.test(t)) { lost = w.lost = true; return; }
    const gpu = /toy: gpu: /.test(t) && !/max buffer|no WebGPU/.test(t);
    if (/did not open: this GPU can't make it/.test(t)) { refused = true; return; }
    if ((gpu || /WGSL|Invalid|validation|panicked|NaN/i.test(t)) && !/previous error/.test(t)) bad.push(t.split('\n').slice(0, 2).join(' | ').slice(0, 240));
  });
  if (o.slow > 1) { const s = await ctx.newCDPSession(p); await s.send('Emulation.setCPUThrottlingRate', { rate: o.slow }); }
  const step = async (what, f) => {
    w.at = what;
    try { await f(); } catch (e) { bad.push(`${what}: ${e.message.split('\n')[0]}`); }
    const s = await stoppedText(p).catch(() => '');
    if (s) { bad.push(`stopped after ${what}: ${s}`); throw new Error('stopped'); }
  };
  const t0 = w.t0 = Date.now();
  try {
    await p.goto(o.url + '#' + id);
    await p.waitForFunction(() => getComputedStyle(document.getElementById('loading')).opacity === '0', null, { timeout: 120000 });
    await step('start', async () => {});
    w.at = 'opening';
    // (a toy this GPU can't make, compute on WebGL2, is refused out loud by Terra: that is right, not a failure)
    const opened = await until(p, async () => { if (refused) return true; await pressOpen(p); return inside(p); }, 240000);
    if (refused) { notes.push('refused by this GPU, out loud'); throw new Error('closed'); }
    if (!opened) { bad.push(lost ? 'lost its device before opening' : 'never opened'); throw new Error('closed'); }
    notes.push(`open ${((Date.now() - t0) / 1000).toFixed(0)} s`);
    await p.waitForTimeout(1500);
    const r = rng([...id].reduce((a, c) => a * 31 + c.charCodeAt(0), 7));
    await step('taps', async () => { for (let i = 0; i < 6; i++) { await fingers(p, tap(1, 0.1 + 0.8 * r(), 0.15 + 0.7 * r())); await p.waitForTimeout(250); } });
    await step('a drag', () => fingers(p, drag(1, 0.2, 0.3, 0.8, 0.7, 30)));
    await step('a hold', async () => { await fingers(p, [['pointerdown', 1, 0.5, 0.5]]); await p.waitForTimeout(2500); await fingers(p, [['pointerup', 1, 0.5, 0.5]]); });
    await step('a pinch', async () => {
      const s = [['pointerdown', 1, 0.45, 0.5], ['pointerdown', 2, 0.55, 0.5]];
      for (let i = 1; i <= 15; i++) s.push(['pointermove', 1, 0.45 - i * 0.02, 0.5], ['pointermove', 2, 0.55 + i * 0.02, 0.5]);
      for (let i = 1; i <= 15; i++) s.push(['pointermove', 1, 0.15 + i * 0.02, 0.5], ['pointermove', 2, 0.85 - i * 0.02, 0.5]);
      s.push(['pointerup', 2, 0.55, 0.5], ['pointerup', 1, 0.45, 0.5]);
      await fingers(p, s);
    });
    await step('three fingers, the middle lifted first', async () => {
      await fingers(p, [['pointerdown', 1, 0.3, 0.4], ['pointerdown', 2, 0.5, 0.5], ['pointerdown', 3, 0.7, 0.6]]);
      await p.waitForTimeout(300);
      await fingers(p, [['pointerup', 2, 0.5, 0.5], ['pointermove', 1, 0.35, 0.45], ['pointermove', 3, 0.65, 0.55]]);
      await p.waitForTimeout(300);
      await fingers(p, [['pointerup', 1, 0.35, 0.45], ['pointerup', 3, 0.65, 0.55]]);
    });
    await step('a cancelled drag', () => fingers(p, drag(1, 0.7, 0.2, 0.3, 0.8, 10, 'pointercancel')));
    await step('the wheel', async () => { await p.mouse.move(195, 420); for (let i = 0; i < 6; i++) await p.mouse.wheel(0, i < 3 ? -120 : 120); await p.waitForTimeout(400); });
    await step('the sheet', async () => {
      const s = await sheet(p, x => notes.push(x));
      if (s && s.n) { notes.push(`${s.n} switches`); if (s.off.length) bad.push(`switches left off after off-and-on: ${s.off.join(',')}`); }
    });
    if (!await inside(p)) bad.push('the sheet and Escape left the toy (Escape should close only the sheet)');
    await step('turned and resized', async () => {
      for (const v of [{ width: 844, height: 390 }, { width: 320, height: 568 }, { width: 1366, height: 1024 }, PHONE]) { await p.setViewportSize(v); await p.waitForTimeout(800); }
      for (let i = 0; i < 20; i++) await p.setViewportSize({ width: 390 + (i % 5) * 37, height: 844 - (i % 7) * 41 });
      await p.setViewportSize(PHONE); await p.waitForTimeout(800);
    });
    await step('hidden and shown', async () => {
      await p.evaluate(() => window.__hide(true)); await p.waitForTimeout(1500); await p.evaluate(() => window.__hide(false)); await p.waitForTimeout(800);
      const s = await p.evaluate(() => localStorage.getItem('terra-incognita:state'));
      if (!s) bad.push('no save written when hidden');
      else { try { JSON.parse(s); } catch (e) { bad.push('the save is not JSON: ' + e.message); } if (/NaN|Infinity/.test(s)) bad.push('the save holds NaN or Infinity'); }
    });
    await step('reduce motion and dark', async () => {
      await p.emulateMedia({ reducedMotion: 'reduce' }); await p.waitForTimeout(1200);
      await p.emulateMedia({ colorScheme: 'dark' }); await p.waitForTimeout(1200);
      await p.emulateMedia({ reducedMotion: 'no-preference', colorScheme: 'light' }); await p.waitForTimeout(800);
    });
    if (!await inside(p)) bad.push('left the toy on its own');
    if (o.minutes > 0) {
      const mem = [];
      const end = Date.now() + o.minutes * 60000;
      while (Date.now() < end) {
        const k = r();
        await step('a long run', async () => {
          // (clear of the top and foot, where the marks are drawn: a tap there goes back, as it should)
          const y = () => 0.15 + 0.7 * r();
          if (k < 0.5) await fingers(p, tap(1, r(), y()));
          else if (k < 0.8) await fingers(p, drag(1, r(), y(), r(), y(), 8));
          else if (k < 0.85) await sheet(p, () => {});
          else await p.waitForTimeout(1500);
        });
        await p.waitForTimeout(300 + 1200 * r());
        mem.push(await p.evaluate(() => window.__mem ? window.__mem.buffer.byteLength : 0));
      }
      const mb = x => (x / 2 ** 20).toFixed(0);
      const half = mem[Math.floor(mem.length / 2)], last = mem[mem.length - 1];
      notes.push(`wasm memory ${mb(mem[0])} to ${mb(half)} to ${mb(last)} MB`);
      // WebAssembly memory only grows; still growing through the run's second half by more than 16 MB is a leak
      if (last - half > 16 * 2 ** 20) bad.push(`wasm memory grew ${mb(last - half)} MB in the second half of ${o.minutes} min`);
      if (!await inside(p)) bad.push('left the toy during the long run');
    }
    w.at = 'its screenshot';
    const look = await spread(p);
    if (o.out) await p.screenshot({ path: path.join(o.out, id + '.png'), timeout: 120000 });
    if (look < 6) bad.push(`draws nothing (one colour, spread ${look.toFixed(1)})`);
    await step('back to the Earth', async () => {
      await p.keyboard.press('Escape');
      if (!await until(p, async () => !await inside(p), 8000)) bad.push('Escape did not go back to the Earth');
    });
    await step('opened again', async () => { await p.waitForTimeout(1500); if (!await openToy(p, 240000)) bad.push('did not open a second time'); });
    w.at = 'its frames';
    const gaps = await p.evaluate(() => window.__gaps.slice().sort((a, b) => a - b));
    if (gaps.length) notes.push(`frames: median ${gaps[gaps.length >> 1].toFixed(0)} ms, slowest ${gaps[gaps.length - 1].toFixed(0)} ms`);
  } catch (e) {
    if (!/^(stopped|closed)$/.test(e.message)) bad.push('failed: ' + e.message.split('\n')[0]);
  }
  await ctx.close();
  return { bad, notes, lost, s: (Date.now() - t0) / 1000 };
}

const after = (ms, v) => new Promise(r => { const t = setTimeout(() => r(v), ms); t.unref(); });
// one toy played, or given up on after `o.deadline` minutes; `hung` says the browser should be started afresh
async function playWatched(b, o, id) {
  const w = { bad: [], notes: [], lost: false, t0: Date.now(), at: 'its page' };
  const going = play(b, o, id, w);
  going.catch(() => {}); // (a toy given up on still finishes, or fails, on its own; nobody waits for it)
  const limit = o.deadline * Math.max(1, o.slow) + o.minutes;
  const r = await Promise.race([going, after(limit * 60000, null)]);
  if (r) return r;
  // (what was seen until now: the abandoned play's steps fail one by one once its page is closed)
  const r2 = { bad: [...w.bad, `hung: no answer from its page in ${limit} min (in ${w.at})`], notes: [...w.notes],
    lost: w.lost, hung: true, s: (Date.now() - w.t0) / 1000 };
  // (closing a hung page can hang too)
  if (w.ctx) await Promise.race([w.ctx.close().catch(() => {}), after(30000)]);
  return r2;
}

(async () => {
  const o = args();
  if (o.out) fs.mkdirSync(o.out, { recursive: true });
  const launch = () => chromium.launch({ args: FLAGS, headless: false });
  let b = await launch();
  const failed = [], lost = [];
  const list = o.ids.length ? o.ids : o.crates ? changed(o.crates) : ids();
  console.log(`playing ${list.length} toys${o.webgl ? ' on WebGL2' : ''}: ${list.join(' ')}`);
  for (const id of list) {
    const r = await playWatched(b, o, id);
    // (a hung toy's browser may be hung with it: the next toy gets a fresh one)
    if (r.hung) { await Promise.race([b.close().catch(() => {}), after(30000)]); b = await launch(); }
    // a device lost on SwiftShader, with nothing else wrong, is the machine's (reported, not failed)
    // (the page reloads itself on a lost device: the steps after it find their page gone)
    // (a hang after a lost device is the same machine's, and named so)
    const lostOnly = r.lost && r.bad.every(x => /never opened|lost its device|draws nothing|did not open|stopped|Execution context was destroyed|navigat|Target .*closed|^hung: /.test(x));
    console.log(`${id}: ${r.bad.length ? (lostOnly ? 'LOST its device (SwiftShader)' : 'FAILED') : 'ok'} (${r.s.toFixed(0)} s; ${r.notes.join('; ')})`);
    for (const x of r.bad) console.log('    ' + x);
    if (r.bad.length) (lostOnly ? lost : failed).push(id);
  }
  await Promise.race([b.close().catch(() => {}), after(30000)]);
  if (lost.length > MAX_LOST) { console.log(`lost the device in ${lost.length} toys (more than ${MAX_LOST}): ${lost.join(' ')}`); failed.push(...lost); }
  if (failed.length) console.log(`failed on the web: ${failed.join(' ')}`);
  process.exit(failed.length ? 1 : 0);
})().catch(e => { console.log('failed: ' + e.message.split('\n')[0]); process.exit(1); });
