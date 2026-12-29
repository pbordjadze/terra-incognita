#!/usr/bin/env node
// The reader's text size on the web (painting-company steam-press/LOG.md › Access 3): the browser's own text size
// setting reaches the page's words, as Dynamic Type and Android's font scale reach the phones', capped where the kit
// caps it (1.7 × 16px), and the kit is told it, so Terra's first-launch card makes room for its words. Opens the page
// with the browser's default text at 16, 24 and 40px (DevTools' Page.setFontSizes, as Chrome's Settings › Font size
// sets it) and fails if the card's words don't grow with it, grow past the cap, or run out of the card's box.
//
//     python3 -m http.server -d /tmp/web 8765 &    # CI's `web` branch, with toys/terra-web/index.html over its page
//     xvfb-run -a node tools/toys/web_text_check.cjs http://127.0.0.1:8765/ [--out dir]
//
// Headed under xvfb on SwiftShader, as web_keys_check.cjs. --out keeps a shot at each size.
'use strict';
const { chromium } = require('playwright');
const fs = require('fs');
const path = require('path');

const FLAGS = ['--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-vulkan=swiftshader', '--use-angle=swiftshader'];
const SIZES = [16, 24, 40];
const CAP = 1.7;

async function open(browser, url, px, bad) {
  const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
  page.on('pageerror', e => bad.push(`${px}px: page error: ${e.message}`));
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Page.enable');
  await cdp.send('Page.setFontSizes', { fontSizes: { standard: px } });
  await page.route(/workers\.dev/, r => r.fulfill({ status: 204 }));
  await page.goto(url);
  await page.waitForFunction(() => getComputedStyle(document.getElementById('loading')).opacity === '0', null, { timeout: 240000 });
  // (a fresh page is a first launch: Terra's card rises over the Earth with its words)
  await page.waitForFunction(() => Number(getComputedStyle(document.getElementById('label')).opacity) > 0.9, null, { timeout: 30000 });
  await page.waitForTimeout(1500);
  return page;
}

(async () => {
  const url = process.argv[2];
  const oi = process.argv.indexOf('--out'), out = oi > 0 ? process.argv[oi + 1] : null;
  if (!url) { console.error('usage: web_text_check.cjs <url> [--out dir]'); process.exit(2); }
  if (out) fs.mkdirSync(out, { recursive: true });
  const browser = await chromium.launch({ headless: false, args: FLAGS });
  const bad = [];
  let base = null, baseTop = null;
  for (const px of SIZES) {
    const page = await open(browser, url, px, bad);
    const m = await page.evaluate(() => {
      const el = document.getElementById('label'), r = el.getBoundingClientRect();
      const words = [...el.children].reduce((b, c) => Math.max(b, c.getBoundingClientRect().bottom), r.top);
      return {
        root: parseFloat(getComputedStyle(document.documentElement).fontSize),
        heading: parseFloat(getComputedStyle(el.firstChild).fontSize),
        top: r.top, bottom: words, height: innerHeight,
      };
    });
    if (out) fs.writeFileSync(path.join(out, `text-${px}.png`), await page.screenshot());
    const want = Math.min(px, 16 * CAP);
    console.log(`${px}px: root ${m.root}px, the card's heading ${m.heading}px, its words ${Math.round(m.top)} to ${Math.round(m.bottom)} of ${m.height}`);
    if (Math.abs(m.root - want) > 0.01) bad.push(`${px}px: the root is ${m.root}px, not ${want}px`);
    if (base === null) { base = m.heading; baseTop = m.top; }
    // (the kit was told the size: Terra's card rose to make room, its words starting higher than at 16px)
    else if (m.top > baseTop - 20) bad.push(`${px}px: the card didn't rise for the larger words (they start at ${Math.round(m.top)}, at 16px ${Math.round(baseTop)})`);
    if (base !== null && px !== SIZES[0] && Math.abs(m.heading - base * want / 16) > 0.5) bad.push(`${px}px: the card's heading is ${m.heading}px, not ${base * want / 16}px`);
    // (the card's words box ends 72 points above the screen's foot on a phone held upright: card.rs, FOOT and its pad)
    if (m.bottom > m.height - 72) bad.push(`${px}px: the card's words run out of its box (to ${Math.round(m.bottom)}, the box ends at ${m.height - 72})`);
    if (await page.locator('#status').isVisible()) bad.push(`${px}px: the page stopped: ` + await page.locator('#status').textContent());
    await page.close();
  }
  await browser.close();
  for (const b of bad) console.log('FAIL', b);
  process.exit(bad.length ? 1 : 0);
})();
