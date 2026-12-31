#!/usr/bin/env node
// What the web page really sends to Terra's visits endpoint (tools/visits/worker.js): opens a toy by its link,
// touches it, stays a few seconds, goes back to the Earth, and reads the rows the page posted (the endpoint is
// stubbed, nothing leaves the machine). Fails if no visit came, if a row carries a key the worker doesn't
// keep (the allow-list is worker.js's KINDS: a new key there is a PRIVACY.md change), or if a visit lacks
// how it was played. Prints the rows, so whether this browser timed the GPU (`gpu_ms`) and gave a `tier` shows.
//
//     bash tools/toys/web_build.sh /tmp/web && python3 -m http.server -d /tmp/web 8765 &
//     xvfb-run -a node tools/visits/web_visit_check.cjs http://127.0.0.1:8765/ [toy id]
'use strict';
const { chromium } = require('playwright');
const fs = require('fs');
const path = require('path');

const FLAGS = ['--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-vulkan=swiftshader', '--use-angle=swiftshader'];

// the keys worker.js keeps, read from its source (each kind's fields, COMMON, PLAY, SPEED), and `kind`
function kept() {
  const src = fs.readFileSync(path.join(__dirname, 'worker.js'), 'utf8');
  const keys = new Set(['kind']);
  for (const m of src.matchAll(/(?:^|[{,\s])([a-z_]+):\s*(?:\{|int\(|one\(|BOOL)/gm)) keys.add(m[1]);
  return keys;
}

(async () => {
  const url = process.argv[2], id = process.argv[3] || 'quake';
  if (!url) { console.error('usage: web_visit_check.cjs <url> [toy id]'); process.exit(2); }
  const b = await chromium.launch({ headless: false, args: FLAGS });
  const ctx = await b.newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 1, hasTouch: true });
  const rows = [];
  await ctx.route(/workers\.dev/, r => { try { rows.push(...JSON.parse(r.request().postData() || '[]')); } catch { /* not ours */ } r.fulfill({ status: 204, body: '' }); });
  const p = await ctx.newPage();
  const bad = [];
  p.on('pageerror', e => bad.push(`page error: ${String(e).split('\n')[0]}`));
  await p.goto(url + '#' + id);
  await p.waitForFunction(() => getComputedStyle(document.getElementById('loading')).opacity === '0', null, { timeout: 240000 });
  const open = () => p.evaluate(() => {
    const b = [...document.querySelectorAll('#marks button')].find(b => /^Open /.test(b.getAttribute('aria-label') || ''));
    if (b) b.click();
    return !document.getElementById('react').hidden;
  });
  const t0 = Date.now();
  while (!await open() && Date.now() - t0 < 240000) await p.waitForTimeout(300);
  await p.waitForTimeout(3000);
  for (let i = 0; i < 4; i++) { await p.mouse.click(120 + 40 * i, 420); await p.waitForTimeout(400); }
  await p.waitForTimeout(4000);
  await p.goBack({ waitUntil: 'commit', timeout: 5000 }).catch(() => {});
  await p.waitForTimeout(1500);
  // the session's note goes when the page is hidden
  await p.evaluate(() => document.dispatchEvent(new Event('visibilitychange')));
  await p.waitForTimeout(1500);
  await b.close();
  const keys = kept();
  for (const r of rows) console.log(JSON.stringify(r));
  const visits = rows.filter(r => !r.kind);
  if (!visits.length) bad.push('no visit was sent');
  for (const r of rows) for (const k of Object.keys(r)) if (!keys.has(k)) bad.push(`a row sends \`${k}\`, which worker.js doesn't keep`);
  for (const v of visits) if (v.fps === undefined || v.screen === undefined) bad.push(`a visit without how it was played: ${JSON.stringify(v)}`);
  for (const x of bad) console.log('FAIL ' + x);
  console.log(bad.length ? `${bad.length} failures` : `ok: ${rows.length} rows, ${visits.length} visits` +
    `; gpu_ms ${visits.some(v => v.gpu_ms !== undefined) ? 'timed' : 'not timed (no timestamps here)'}`);
  process.exit(bad.length ? 1 : 0);
})();
