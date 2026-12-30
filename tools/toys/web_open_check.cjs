#!/usr/bin/env node
// Every toy of a Terra web build opened as a reader would: the page on the toy's link (#<toy id>), the card's
// Open pressed, and the toy counted open once its reaction button shows (the page shows it only inside a
// toy). Fails if a toy isn't open within the time given. It catches a toy whose warming never ends on the
// web though it does natively: Victoria (Dec 3, 2026) timed its painting strips on toy_kit::wall_clock, which
// on the web is the frame's and stands still within one, so every strip seemed to take a frame, shrank to one
// pixel row, and its three paintings took minutes; the card stayed black and Open did nothing.
//
//     bash tools/toys/web_build.sh /tmp/web && python3 -m http.server -d /tmp/web 8765 &
//     xvfb-run -a node tools/toys/web_open_check.cjs http://127.0.0.1:8765/ [--seconds 60] [toy id ...]
//
// With no ids it reads them from toys/terra/src/doors/. Headed under xvfb on SwiftShader, as
// web_toys_check.cjs (headless loses the device): software rendering, many times slower than a real GPU,
// so the limit is generous (a toy opens here in 1 to 50 s; Murmuration took past 90 s on CI) and is about
// never, not slow. A toy whose GPU
// device is lost here (SwiftShader, not a real GPU) is reported, not failed, up to MAX_LOST toys; none opened
// at all fails. Prints each toy's seconds to open; exits 1 if any never opened. Needs the pre-installed Playwright.
'use strict';
const { chromium } = require('playwright');
const fs = require('fs');
const path = require('path');
const MAX_LOST = 2;
const FLAGS = ['--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-vulkan=swiftshader', '--use-angle=swiftshader'];

function ids() {
  const dir = path.join(__dirname, '../../toys/terra/src/doors');
  // (backlog.rs holds the finished toys held back behind Terra's `backlog` feature, not in a web build)
  return fs.readdirSync(dir).filter(f => f !== 'backlog.rs').flatMap(f => [...fs.readFileSync(path.join(dir, f), 'utf8').matchAll(/id: "([a-z]+)"/g)].map(m => m[1]));
}

(async () => {
  const argv = process.argv.slice(2);
  let seconds = 60;
  const at = argv.indexOf('--seconds');
  if (at >= 0) seconds = Number(argv.splice(at, 2)[1]);
  const [url, ...given] = argv;
  if (!url || !(seconds > 0)) { console.error('usage: web_open_check.cjs <url> [--seconds 60] [toy id ...]'); process.exit(2); }
  const b = await chromium.launch({ args: FLAGS, headless: false });
  const never = [];
  const lost = [];
  let opened = 0;
  for (const id of given.length ? given : ids()) {
    const p = await b.newPage({ viewport: { width: 800, height: 600 }, deviceScaleFactor: 1 });
    let gone = false;
    p.on('console', m => { if (/device.*lost|lost.*device/i.test(m.text())) gone = true; });
    let line;
    try {
      await p.goto(url + '#' + id);
      await p.waitForFunction(() => getComputedStyle(document.getElementById('loading')).opacity === '0', null, { timeout: 120000 });
      const t0 = Date.now();
      let pressed = false;
      let inside = false;
      while (!inside && Date.now() - t0 < seconds * 1000) {
        if (!pressed) {
          pressed = await p.evaluate(() => {
            const b = [...document.querySelectorAll('#marks button')].find(b => /^Open /.test(b.getAttribute('aria-label') || ''));
            if (b) b.click();
            return !!b;
          });
        }
        inside = await p.evaluate(() => !document.getElementById('react').hidden);
        if (!inside) await p.waitForTimeout(250);
      }
      const s = ((Date.now() - t0) / 1000).toFixed(1);
      if (inside) { line = `${id} open in ${s} s`; opened++; }
      else if (gone) { line = `${id} lost its GPU device here (SwiftShader; reported, not failed)`; lost.push(id); }
      else { line = `${id} NOT open after ${s} s` + (pressed ? '' : ' (its card never rose)'); never.push(id); }
    } catch (e) {
      line = `${id} failed: ${e.message.split('\n')[0]}`;
      never.push(id);
    }
    console.log(line);
    await p.close();
  }
  await b.close();
  // a lost device is let off for a toy or two (Huddle's, here only), not for most: the GPU itself gone, or
  // a toy's own hang that happened to log one, would otherwise pass with nothing opened
  if (lost.length > MAX_LOST) { console.log(`lost the device in ${lost.length} toys (more than ${MAX_LOST}): ${lost.join(' ')}`); never.push(...lost); }
  if (!opened) { console.log('no toy opened at all'); never.push('(none opened)'); }
  if (never.length) console.log(`never opened on the web: ${never.join(' ')}`);
  process.exit(never.length ? 1 : 0);
})();
