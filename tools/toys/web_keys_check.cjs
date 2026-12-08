#!/usr/bin/env node
// The keyboard on the web's Earth (painting-company steam-press/LOG.md › Access 2): the arrow keys turn the Earth
// and + and - zoom it. A fresh page is a first launch, with a card up: the first arrow puts it away. The zoom in
// follows an arrow at once (the keyboard's finger must be lifted first, or the pinch is a three-finger swipe).
// Fails if a step moves less of the picture than three times the Earth's own idle turn, or less than a quarter of
// it (a turn or a zoom moves about half; the lone arrow of a lost zoom an eighth), or if the page stops.
//
//     bash tools/toys/web_build.sh /tmp/web && python3 -m http.server -d /tmp/web 8765 &
//     xvfb-run -a node tools/toys/web_keys_check.cjs http://127.0.0.1:8765/ [--out dir]
//
// (CI's `web` branch, with toys/terra-web/index.html copied over its page, serves as well.) Headed under xvfb
// on SwiftShader, as web_play_check.cjs. --out keeps the shots: idle, idle a moment on, turned, zoomed in, out.
'use strict';
const { chromium } = require('playwright');
const fs = require('fs');
const path = require('path');

const FLAGS = ['--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-vulkan=swiftshader', '--use-angle=swiftshader'];

// the share of sampled pixels that differ by more than a little between two shots
async function moved(page, a, b) {
  return page.evaluate(async ([a, b]) => {
    const load = async src => { const i = new Image(); i.src = 'data:image/png;base64,' + src; await i.decode(); return i; };
    const [x, y] = [await load(a), await load(b)];
    const c = new OffscreenCanvas(x.width, x.height), g = c.getContext('2d');
    g.drawImage(x, 0, 0); const p = g.getImageData(0, 0, x.width, x.height).data;
    g.drawImage(y, 0, 0); const q = g.getImageData(0, 0, x.width, x.height).data;
    let n = 0, d = 0;
    for (let i = 0; i < p.length; i += 4 * 7) { n++; if (Math.abs(p[i] - q[i]) + Math.abs(p[i + 1] - q[i + 1]) + Math.abs(p[i + 2] - q[i + 2]) > 30) d++; }
    return d / n;
  }, [a.toString('base64'), b.toString('base64')]);
}

(async () => {
  const url = process.argv[2];
  const oi = process.argv.indexOf('--out'), out = oi > 0 ? process.argv[oi + 1] : null;
  if (!url) { console.error('usage: web_keys_check.cjs <url> [--out dir]'); process.exit(2); }
  if (out) fs.mkdirSync(out, { recursive: true });
  const browser = await chromium.launch({ headless: false, args: FLAGS });
  const page = await browser.newPage({ viewport: { width: 800, height: 600 } });
  const bad = [];
  page.on('pageerror', e => bad.push('page error: ' + e.message));
  await page.route(/workers\.dev/, r => r.fulfill({ status: 204 }));
  await page.goto(url);
  await page.waitForFunction(() => getComputedStyle(document.getElementById('loading')).opacity === '0', null, { timeout: 240000 });
  await page.waitForTimeout(8000);
  let n = 0;
  const shot = async () => { const s = await page.screenshot(); if (out) fs.writeFileSync(path.join(out, `${n++}.png`), s); return s; };
  const press = async (key, times) => { for (let i = 0; i < times; i++) { await page.keyboard.press(key); await page.waitForTimeout(40); } await page.waitForTimeout(700); };
  const idle0 = await shot();
  await page.waitForTimeout(1200);
  const idle1 = await shot();
  const idle = await moved(page, idle0, idle1);
  await press('ArrowLeft', 10);
  const turned = await shot();
  await page.keyboard.press('ArrowUp');
  await press('+', 4);
  const zin = await shot();
  await press('-', 4);
  const zout = await shot();
  const steps = [['the arrows', await moved(page, idle1, turned)], ['+', await moved(page, turned, zin)], ['-', await moved(page, zin, zout)]];
  console.log(`idle turn moved ${(100 * idle).toFixed(1)}% of the picture`);
  for (const [what, m] of steps) {
    console.log(`${what} moved ${(100 * m).toFixed(1)}%`);
    if (m < Math.max(3 * idle, 0.25)) bad.push(`${what} didn't move the Earth (${(100 * m).toFixed(1)}%, idle ${(100 * idle).toFixed(1)}%)`);
  }
  if (await page.locator('#status').isVisible()) bad.push('the page stopped: ' + await page.locator('#status').textContent());
  await browser.close();
  for (const b of bad) console.log('FAIL', b);
  process.exit(bad.length ? 1 : 0);
})();
