#!/usr/bin/env node
// Two readers playing one toy together on the web, end to end: two Chromium pages of a Terra web build, each
// with its own WebSocket to the relay on this machine. The first opens the toy by its link and starts a game
// from "Play together"; the second opens the link with the game's code (#<toy>/<code>) and joins. Then the
// first taps its toy (TAPS times, a second apart) and every text it sends from the first tap on must reach the
// second page through the relay; each page is screenshotted after the taps. Exits 1 if a page can't open the
// toy, no code comes, the second doesn't join (both pages must count 2 here), the first sends nothing while
// tapping, or any of it fails to reach the second page.
//
//     bash tools/toys/web_build.sh /tmp/web && python3 -m http.server -d /tmp/web 8765 &
//     node tools/together/relay.mjs --port 8787 > relay.log &
//     xvfb-run -a node tools/together/web_pair_check.cjs http://127.0.0.1:8765/ <toy id> <out-dir> [--at x,y] [--taps N]
//
// --at is where the taps land, as fractions of the page (0.5,0.6 by default). The texts each page sent and
// got are written to <out-dir>/<toy>-a.json and -b.json; the relay's own log says which seats came and went.
// Headed under xvfb on SwiftShader, as tools/toys/web_play_check.cjs; needs the pre-installed Playwright.
'use strict';
const { chromium } = require('playwright');
const fs = require('fs');
const path = require('path');
const FLAGS = ['--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-vulkan=swiftshader', '--use-angle=swiftshader',
  '--autoplay-policy=no-user-gesture-required'];
const PHONE = { width: 390, height: 844 };
const RELAY = 'ws://127.0.0.1:8787';

const a = process.argv.slice(2);
const opt = (name, d) => { const i = a.indexOf(name); if (i < 0) return d; const v = a[i + 1]; a.splice(i, 2); return v; };
const at = opt('--at', '0.5,0.6').split(',').map(Number);
const taps = Number(opt('--taps', '4'));
const [url, toy, out] = a;
if (!url || !toy || !out) { console.error('usage: web_pair_check.cjs <url> <toy id> <out-dir> [--at x,y] [--taps N]'); process.exit(2); }
fs.mkdirSync(out, { recursive: true });

// before the page's own script: every text over the page's WebSockets, kept with its time
function spy() {
  window.__ws = [];
  const Real = window.WebSocket;
  window.WebSocket = class extends Real {
    constructor(...args) {
      super(...args);
      window.__ws.push({ t: performance.now(), dir: 'open', text: String(args[0]) });
      this.addEventListener('message', e => window.__ws.push({ t: performance.now(), dir: 'got', text: String(e.data) }));
    }
    send(text) { window.__ws.push({ t: performance.now(), dir: 'sent', text: String(text) }); super.send(text); }
  };
}

async function until(p, f, ms) { const t0 = Date.now(); while (Date.now() - t0 < ms) { if (await f()) return true; await p.waitForTimeout(250); } return false; }
const inside = p => p.evaluate(() => !document.getElementById('react').hidden);
const pressOpen = p => p.evaluate(() => {
  const b = [...document.querySelectorAll('#marks button')].find(b => /^Open /.test(b.getAttribute('aria-label') || ''));
  if (b) b.click();
  return !!b;
});
const pill = p => p.evaluate(() => { const b = document.getElementById('tg'); return b.hidden ? '' : b.textContent; });

async function page(browser, hash, name) {
  const ctx = await browser.newContext({ viewport: PHONE, deviceScaleFactor: 2, hasTouch: false });
  const p = await ctx.newPage();
  await p.addInitScript(spy);
  p.on('pageerror', e => console.log(`${name}: page error: ${e.message}`));
  await p.goto(`${url}?relay=${RELAY}#${hash}`);
  if (!await until(p, async () => { await pressOpen(p); return inside(p); }, 240000)) throw new Error(`${name}: ${toy} never opened`);
  console.log(`${name}: ${toy} open`);
  return p;
}

async function main() {
  const browser = await chromium.launch({ headless: false, args: FLAGS });
  let failed = false;
  try {
    const A = await page(browser, toy, 'a');
    if (!await until(A, async () => /Play together|·/.test(await pill(A)), 30000)) throw new Error(`a: no "Play together" in ${toy}`);
    await A.click('#tg');
    await A.evaluate(() => [...document.querySelectorAll('#tgs button')].find(b => b.textContent === 'Start a game')?.click());
    let code = '';
    await until(A, async () => { const m = (await pill(A)).match(/^([A-Z0-9]{4})\s+·/); code = m ? m[1] : ''; return !!code; }, 30000);
    if (!code) throw new Error(`a: no code came (the pill says "${await pill(A)}")`);
    console.log(`a: started game ${code}`);
    await A.keyboard.press('Escape');
    const B = await page(browser, `${toy}/${code}`, 'b');
    const both = await until(B, async () => /·\s*2/.test(await pill(A)) && /·\s*2/.test(await pill(B)), 30000);
    console.log(`a: "${await pill(A)}", b: "${await pill(B)}"`);
    if (!both) throw new Error('b did not join a\'s game (each pill should count 2 here)');
    await B.waitForTimeout(3000);
    // what b hears in a span with no taps, then a's taps a second apart: every text a sends from its first tap on
    // must reach b, as the relay wraps it ({"from": <a's seat>, "m": <the text>}); the kinds (a text's "m" or "k") sent
    // only while tapping are the taps' own
    const span = taps * 1000 + 1500;
    await B.waitForTimeout(span);
    const t0 = await A.evaluate(() => performance.now());
    for (let i = 0; i < taps; i++) {
      await A.mouse.click(PHONE.width * at[0] + 6 * i, PHONE.height * at[1]);
      await A.waitForTimeout(1000);
    }
    await A.waitForTimeout(1500);
    const t1 = await A.evaluate(() => performance.now());
    const sa = await A.evaluate(() => window.__ws), sb = await B.evaluate(() => window.__ws);
    const kind = s => { try { const j = JSON.parse(s); return j.m ?? j.k ?? '?'; } catch (_) { return '?'; } };
    const before = new Set(sa.filter(m => m.dir === 'sent' && m.t < t0).map(m => kind(m.text)));
    const sent = sa.filter(m => m.dir === 'sent' && m.t >= t0 && m.t < t1 - 800);
    const heard = new Set(sb.filter(m => m.dir === 'got').map(m => { try { return JSON.parse(m.text).m; } catch (_) { return null; } }));
    const lost = sent.filter(m => !heard.has(m.text));
    const own = [...new Set(sent.map(m => kind(m.text)).filter(k => !before.has(k)))];
    console.log(`a sent ${sent.length} texts while tapping (kinds only then: ${own.join(', ') || 'none'}); b heard ${sent.length - lost.length} of them`);
    for (const m of lost.slice(0, 5)) console.log(`  lost: ${m.text.slice(0, 160)}`);
    await A.screenshot({ path: path.join(out, `${toy}-a.png`) });
    await B.screenshot({ path: path.join(out, `${toy}-b.png`) });
    fs.writeFileSync(path.join(out, `${toy}-a.json`), JSON.stringify(sa, null, 1));
    fs.writeFileSync(path.join(out, `${toy}-b.json`), JSON.stringify(sb, null, 1));
    if (!sent.length || lost.length) { console.log('FAIL: a\'s taps did not all reach b'); failed = true; } else console.log(`ok: ${toy} played together`);
  } catch (e) {
    console.log(`FAIL: ${e.message}`);
    failed = true;
  }
  await browser.close();
  process.exit(failed ? 1 : 0);
}
main();
