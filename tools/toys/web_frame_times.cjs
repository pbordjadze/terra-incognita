#!/usr/bin/env node
// Terra on the web, its frames timed: for each toy, the page opened on its link (#<toy id>), the card's Open
// pressed, the opening watched for 6 s, then a finger dragged on it for 6 s; and the Earth alone, turned. Every
// requestAnimationFrame callback (the page's `frame()`: the WebAssembly's update and its WebGPU calls, the
// chrome) is timed on the page's own clock. Columns, milliseconds: `open` the worst callback from the press
// to 6 s on (a slice of warming that ran long, a first draw); `long` how many of those took over 50 ms; `p50`,
// `p99`, `worst` the callbacks while the finger plays; `gap` the median time between frames (60 Hz is 16.7;
// here the software GPU sets it, not the toy); `sound` and `sound!` the median and worst block of sound (2048
// samples, made on the same thread between frames: one that runs long delays the next frame).
//
//     git fetch origin web && git worktree add /tmp/web origin/web    # CI's build of main; or tools/toys/web_build.sh
//     python3 -m http.server -d /tmp/web 8765 &
//     xvfb-run -a node tools/toys/web_frame_times.cjs http://127.0.0.1:8765/ [--webgl] [toy id ...]
//
// The callbacks are the CPU's main-thread work, what a slow phone's page feels as a dropped frame; the
// drawing itself runs in Chromium's GPU process on SwiftShader here, slower than any real GPU, so `gap` is
// not the toy's. Headed under xvfb, as web_toys_check.cjs (headless loses the device). --webgl times the
// WebGL2 fallback instead. Needs the pre-installed Playwright.
'use strict';
const { chromium } = require('playwright');
const fs = require('fs');
const path = require('path');
const FLAGS = ['--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-vulkan=swiftshader', '--use-angle=swiftshader'];

function ids() {
  const dir = path.join(__dirname, '../../toys/terra/src/doors');
  // (backlog.rs holds the finished toys held back behind Terra's `backlog` feature, not in a web build)
  return fs.readdirSync(dir).filter(f => f !== 'backlog.rs').flatMap(f => [...fs.readFileSync(path.join(dir, f), 'utf8').matchAll(/id: "([a-z]+)"/g)].map(m => m[1]));
}

// every animation frame's callback timed, and when it started; and every block of the sound, which the page
// makes on the same main thread (a ScriptProcessorNode), between frames
function timeFrames() {
  const raf = window.requestAnimationFrame.bind(window);
  window.__frames = [];
  window.__sound = [];
  const AC = window.AudioContext || window.webkitAudioContext;
  if (AC) {
    const make = AC.prototype.createScriptProcessor;
    AC.prototype.createScriptProcessor = function (...a) {
      const node = make.apply(this, a);
      let f = null;
      Object.defineProperty(node, 'onaudioprocess', {
        get: () => f,
        set: g => {
          f = g;
          node.addEventListener('audioprocess', e => {
            const t0 = performance.now();
            g(e);
            window.__sound.push(performance.now() - t0);
          });
        },
      });
      return node;
    };
  }
  window.requestAnimationFrame = cb => raf(ts => {
    const t0 = performance.now();
    try { cb(ts); } finally { window.__frames.push([t0, performance.now() - t0]); }
  });
}

const pct = (v, q) => { const s = [...v].sort((a, b) => a - b); return s.length ? s[Math.round((s.length - 1) * q)] : 0; };

async function drag(p, seconds) {
  const { width: w, height: h } = p.viewportSize();
  const steps = Math.round(seconds * 30);
  await p.mouse.move(w * 0.75, h * 0.5);
  await p.mouse.down();
  for (let i = 0; i < steps; i++) {
    const a = i / 30 * 1.3;
    await p.mouse.move(w * (0.5 + 0.25 * Math.cos(a)), h * (0.5 + 0.2 * Math.sin(a * 0.7)));
    if (i % 30 === 29) { await p.mouse.up(); await p.waitForTimeout(250); await p.mouse.down(); }
    await p.waitForTimeout(33);
  }
  await p.mouse.up();
}

async function one(b, url, id, webgl) {
  const p = await b.newPage({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 1 });
  if (webgl) await p.addInitScript(() => { if (navigator.gpu) navigator.gpu.requestAdapter = async () => null; });
  await p.addInitScript(timeFrames);
  const errors = [];
  p.on('pageerror', e => errors.push(String(e).split('\n')[0]));
  try {
    await p.goto(url + (id ? '#' + id : ''));
    await p.waitForFunction(() => getComputedStyle(document.getElementById('loading')).opacity === '0', null, { timeout: 120000 });
    let press = await p.evaluate(() => performance.now());
    if (id) {
      const open = () => p.evaluate(() => { const b = [...document.querySelectorAll('#marks button')].find(b => /^Open /.test(b.getAttribute('aria-label') || '')); if (b) b.click(); return !!b; });
      let opened = false;
      for (let t = 0; t < 30 && !(opened = await open()); t++) await p.waitForTimeout(500);
      if (!opened) return `${id.padEnd(12)} card never rose`;
      press = await p.evaluate(() => performance.now());
    }
    await p.waitForTimeout(6000);
    const playing = await p.evaluate(() => performance.now());
    await drag(p, 6);
    const f = await p.evaluate(() => window.__frames);
    const sound = await p.evaluate(() => window.__sound);
    const opening = f.filter(([t]) => t >= press && t < playing).map(x => x[1]);
    const play = f.filter(([t]) => t >= playing);
    const cost = play.map(x => x[1]);
    const gaps = play.slice(1).map(([t], i) => t - play[i][0]);
    const n = x => x.toFixed(1).padStart(7);
    return `${(id || '(the Earth)').padEnd(12)}${n(Math.max(0, ...opening))}${String(opening.filter(x => x > 50).length).padStart(6)}`
      + `${n(pct(cost, 0.5))}${n(pct(cost, 0.99))}${n(Math.max(0, ...cost))}${n(pct(gaps, 0.5))}`
      + `${n(pct(sound, 0.5))}${n(Math.max(0, ...sound))}`
      + (errors.length ? '  ' + errors.join(' | ').slice(0, 200) : '');
  } catch (e) {
    return `${(id || '(the Earth)').padEnd(12)} failed: ${e.message.split('\n')[0]}`;
  } finally {
    await p.close();
  }
}

(async () => {
  const argv = process.argv.slice(2);
  const webgl = argv.includes('--webgl');
  const [url, ...given] = argv.filter(a => a !== '--webgl');
  if (!url) { console.error('usage: web_frame_times.cjs <url> [--webgl] [toy id ...]'); process.exit(2); }
  const b = await chromium.launch({ args: FLAGS, headless: false });
  console.log(`${''.padEnd(12)}${'open'.padStart(7)}${'long'.padStart(6)}${'p50'.padStart(7)}${'p99'.padStart(7)}${'worst'.padStart(7)}${'gap'.padStart(7)}${'sound'.padStart(7)}${'sound!'.padStart(7)}  ms`);
  for (const id of ['', ...(given.length ? given : ids())]) console.log(await one(b, url, id, webgl));
  await b.close();
})();
