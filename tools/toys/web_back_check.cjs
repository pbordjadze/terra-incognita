#!/usr/bin/env node
// The browser's own ways in and back on the web (painting-company steam-press/LOG.md › Regression 3), two fixes
// that ran unguarded:
//   - a link's hash that isn't a toy, or isn't even a well-formed escape (`#%`, `#%E0%A4%A`, `#no-such-toy`):
//     the page still starts and shows the Earth, with no page error (21bd48b's try around decodeURIComponent);
//   - the browser's Back inside a toy with its sheet open closes the sheet alone and leaves the reader in the
//     toy, which keeps a history entry of its own, so the next Back goes to the Earth, still on the page
//     (e58661ae, index.html `popstate` and `history_`; the kit's own Back closes the sheet first too).
//   - a friend's gift's link (`#<toy id>/~<gift>`) opens its toy and keeps only `#<toy id>` in the address once the
//     gift is handed over, so a reload (or the page reloading itself after a lost GPU) opens the toy as the reader
//     left it and never hands the gift over again over what they made since (steam press reading 5).
// Fails if the page stops ("Terra Forma stopped here"), throws, or either way back goes somewhere else.
//
//     bash tools/toys/web_build.sh /tmp/web && python3 -m http.server -d /tmp/web 8765 &
//     xvfb-run -a node tools/toys/web_back_check.cjs http://127.0.0.1:8765/ [toy id]
//
// (CI's `web` branch, with toys/terra-web/index.html copied over its page, serves as well.) Headed under xvfb on
// SwiftShader, as web_play_check.cjs. The toy is `quake` unless named. Exits 1 on any failure.
'use strict';
const { chromium } = require('playwright');

const FLAGS = ['--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-vulkan=swiftshader', '--use-angle=swiftshader'];
const PHONE = { width: 390, height: 844 };
const BAD_LINKS = ['%', '%E0%A4%A', 'no-such-toy'];

const inside = p => p.evaluate(() => !document.getElementById('react').hidden);
const sheetUp = p => p.evaluate(() => getComputedStyle(document.getElementById('card')).display === 'block');
const stoppedText = p => p.evaluate(() => { const s = document.getElementById('status'); return s.style.display === 'block' ? s.textContent : ''; });
async function until(p, f, ms) { const t0 = Date.now(); while (Date.now() - t0 < ms) { if (await f()) return true; await p.waitForTimeout(200); } return false; }
const press = (p, re) => p.evaluate(src => {
  const b = [...document.querySelectorAll('#marks button')].find(b => new RegExp(src).test(b.getAttribute('aria-label') || ''));
  if (b) b.click();
  return !!b;
}, re.source);
// the page started, or said it couldn't (a broken start fails at once, not after the timeout)
const loaded = p => p.waitForFunction(() => getComputedStyle(document.getElementById('loading')).opacity === '0' ||
  document.getElementById('status').style.display === 'block', null, { timeout: 240000 });

async function page(b, bad, what) {
  const ctx = await b.newContext({ viewport: PHONE, deviceScaleFactor: 1, hasTouch: true });
  await ctx.route(/workers\.dev/, r => r.fulfill({ status: 204, body: '' }));
  const p = await ctx.newPage();
  p.on('pageerror', e => bad.push(`${what}: page error: ${String(e).split('\n')[0]}`));
  // SwiftShader can lose its device (the page then reloads itself): reported, not failed, as web_play_check.cjs
  p.on('console', m => { if (/device.*lost|lost.*device/i.test(m.text())) p.lost = true; });
  return [ctx, p];
}

// a link that names no toy: the page starts on the Earth all the same
async function badLink(b, url, link, bad) {
  const what = `#${link}`;
  const [ctx, p] = await page(b, bad, what);
  try {
    await p.goto(url + '#' + link);
    await loaded(p);
    await p.waitForTimeout(2500);
    const s = await stoppedText(p);
    if (s) bad.push(`${what}: stopped: ${s}`);
    if (await inside(p)) bad.push(`${what}: opened a toy`);
    if (!await p.evaluate(() => document.querySelectorAll('#marks button').length)) bad.push(`${what}: no lights on the Earth`);
  } catch (e) {
    bad.push(`${what}: ${e.message.split('\n')[0]}`);
  } finally { await ctx.close(); }
}

// a gift's link opens its toy, and the address keeps only the toy once the gift is handed over (the gift is the
// bytes 1 2 3 packed as gift.rs packs them, whole, so Terra opens its toy; the toy needn't read them: the page's
// part is the same whatever the gift holds)
async function giftLink(b, url, id, bad) {
  const what = `#${id}/~ gift`;
  const [ctx, p] = await page(b, bad, what);
  try {
    await p.goto(url + '#' + id + '/~AQECA4SP');
    await loaded(p);
    const hash = () => p.evaluate(() => location.hash);
    if (!await until(p, async () => await hash() === '#' + id, 5000)) bad.push(`${what}: the address still holds the gift (${await hash()})`);
    if (!await until(p, () => inside(p), 60000)) bad.push(`${what}: the link didn't open ${id}`);
    const s = await stoppedText(p);
    if (s) bad.push(`${what}: stopped: ${s}`);
  } catch (e) {
    bad.push(`${what}: ${e.message.split('\n')[0]}`);
  } finally { await ctx.close(); }
}

// Back with the sheet open closes the sheet, and the toy stays; Back again leaves for the Earth, on the page
async function back(b, url, id, bad0) {
  const what = `#${id}`, bad = [];
  const [ctx, p] = await page(b, bad, what);
  try {
    await p.goto(url + '#' + id);
    await loaded(p);
    if (!await until(p, async () => { await press(p, /^Open /); return inside(p); }, 240000)) { bad.push(`${what}: never opened`); return; }
    await p.waitForTimeout(1500);
    // (the first press may only end a first visit's demo line: pressed until the sheet is up)
    for (let k = 0; k < 3 && !await sheetUp(p); k++) { await press(p, /About this toy|Show me/); await until(p, () => sheetUp(p), 2500); }
    if (!await sheetUp(p)) { bad.push(`${what}: its sheet never opened`); return; }
    const page0 = p.url();
    await p.goBack({ waitUntil: 'commit', timeout: 5000 }).catch(() => {});
    await p.waitForTimeout(1200);
    if (await sheetUp(p)) bad.push(`${what}: Back with the sheet open left the sheet open`);
    if (!await inside(p)) bad.push(`${what}: Back with the sheet open left the toy (it should close only the sheet)`);
    await p.goBack({ waitUntil: 'commit', timeout: 5000 }).catch(() => {});
    await p.waitForTimeout(500);
    const here = p.url(), there = new URL(page0);
    if (!here.startsWith(there.origin + there.pathname)) { bad.push(`${what}: Back left the page for ${here} (the toy lost its own entry)`); return; }
    if (!await until(p, async () => !await inside(p), 8000)) bad.push(`${what}: the second Back did not go back to the Earth`);
    const s = await stoppedText(p);
    if (s) bad.push(`${what}: stopped: ${s}`);
  } catch (e) {
    bad.push(`${what}: ${e.message.split('\n')[0]}`);
  } finally {
    if (p.lost) console.log(`${what}: SwiftShader lost its device; not judged (${bad.length ? bad.join('; ') : 'no failure'})`);
    else bad0.push(...bad);
    await ctx.close();
  }
}

(async () => {
  const url = process.argv[2], id = process.argv[3] || 'quake';
  if (!url) { console.error('usage: web_back_check.cjs <url> [toy id]'); process.exit(2); }
  const b = await chromium.launch({ headless: false, args: FLAGS });
  const bad = [];
  for (const link of BAD_LINKS) await badLink(b, url, link, bad);
  await giftLink(b, url, id, bad);
  await back(b, url, id, bad);
  await b.close();
  for (const x of bad) console.log('FAIL ' + x);
  console.log(bad.length ? `${bad.length} failures` : `ok: ${BAD_LINKS.length} links that name no toy, a gift's link to ${id}, Back in ${id} with its sheet open`);
  process.exit(bad.length ? 1 : 0);
})();
