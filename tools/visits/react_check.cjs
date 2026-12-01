// The reaction button on Terra's web build, end to end: opens a toy, opens the reaction menu, picks Love it and
// Feels laggy, goes back to the Earth, and prints the visit the page sent (the endpoint is stubbed, nothing leaves).
//
//     bash tools/toys/web_build.sh /tmp/web && python3 -m http.server -d /tmp/web 8765 &
//     xvfb-run -a node tools/visits/react_check.cjs [http://localhost:8765/] [out-dir]
//
// (headed under xvfb with SwiftShader, as tools/toys/web_toys_check.cjs: headless loses the device)
const { chromium } = require('playwright');
const path = require('path');
const URL_ = process.argv[2] || 'http://localhost:8765/';
const OUT = process.argv[3] || '.';
const shot = name => path.join(OUT, name);
(async () => {
  const b = await chromium.launch({ args: ['--enable-unsafe-webgpu','--enable-features=Vulkan','--use-vulkan=swiftshader','--use-angle=swiftshader'], headless: false });
  const p = await b.newPage({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2 });
  const posts = [];
  await p.route('https://terra-visits.paul-bordjadze.workers.dev/**', r => { posts.push(r.request().postData()); r.fulfill({ status: 204 }); });
  p.on('console', m => { if (m.type() === 'error') console.log('console:', m.text()); });
  await p.goto(URL_ + '#bats');
  await p.waitForTimeout(25000);
  const vis = await p.$eval('#react', e => ({ on: e.classList.contains('on'), left: e.style.left, top: e.style.top, text: e.textContent }));
  console.log('react button', JSON.stringify(vis));
  await p.screenshot({ path: shot('shot-1-toy.png') });
  await p.click('#react'); await p.waitForTimeout(400);
  await p.screenshot({ path: shot('shot-2-menu.png') });
  await p.click('#reacts button:nth-child(1)'); await p.waitForTimeout(600);
  console.log('after love', await p.$eval('#react', e => e.textContent));
  await p.click('#react'); await p.waitForTimeout(300);
  await p.click('#reacts button:nth-of-type(3)'); await p.waitForTimeout(600);
  console.log('after laggy', await p.$eval('#react', e => e.textContent));
  await p.screenshot({ path: shot('shot-3-loved.png') });
  // the Earth mark, bottom left: back to the Earth
  await p.mouse.click(26, 844 - 34); await p.waitForTimeout(3000);
  console.log('react on Earth', await p.$eval('#react', e => e.classList.contains('on')));
  console.log('posts', JSON.stringify(posts));
  await b.close();
})();
