// Checks Terra's visits worker (worker.js) against its schema (schema.sql, and the live database's path to it:
// a Nov 30 table plus migrations/), with D1 stood in by Node's own SQLite. No network, no Cloudflare.
//
//   node tools/visits/worker_check.mjs
//
// What it holds: every kind the app sends (a visit as it was before Dec 28 and as it is now, a card, a session,
// a trouble) is kept in its table with each field in its column; a row that is off is dropped without the rest
// of its batch; a browser elsewhere, junk and an empty batch are refused; nothing stores the address.
import { DatabaseSync } from 'node:sqlite';
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import worker from './worker.js';

const here = new URL('.', import.meta.url);
const read = p => readFileSync(new URL(p, here), 'utf8');

function d1(sql) {
  const db = new DatabaseSync(':memory:');
  db.exec(sql);
  return {
    db,
    prepare: q => ({ bind: (...a) => ({ run: () => db.prepare(q).run(...a) }) }),
    batch: async list => list.map(s => s.run()),
  };
}

const env = db => ({ DB: db, LIMIT: { limit: async () => ({ success: true }) } });
const post = (body, origin) => new Request('https://terra-visits.example/v1/visit', {
  method: 'POST', body: typeof body === 'string' ? body : JSON.stringify(body),
  headers: { 'content-type': 'text/plain', 'cf-connecting-ip': '203.0.113.9', ...(origin ? { origin } : {}) },
});

const OLD = { toy: 'bats', seconds: 12, returning: false, feel: null, laggy: false, platform: 'ios', build: '12' };
const NEW = {
  toy: 'murmuration', seconds: 95, returning: true, feel: 'love', laggy: false, left: 'away', wait_ms: 640, close_ms: 270,
  screen: 'small', first_touch_ms: 1800, touches: 41, sheet: 1, museum: 1, show_me: 1, demo: 'cut', flips: 3,
  off: 1, fps: 58, slow: 2, rounds: 4, best: 17, players: 2, hosted: 1, joined: 0, failed: 1,
  gpu_ms: 7, gpu_slow_ms: 12, hot: 1,
  platform: 'android', build: '1.0', os: '35', tier: 'mem-4-8', some_later_field: 'dropped',
};
const CARD = { kind: 'card', toy: 'quake', how: 'light', seconds: 4, opened: false, warm_ms: 180, platform: 'web' };
const SESSION = { kind: 'session', seconds: 300, cards: 6, opened: 2, new: true, screen: 'large', touches: 9, fps: 120, slow: 0, gpu_ms: 4, hot: 0, platform: 'ios', build: '12', os: '18', tier: 'a12-a13' };
const TROUBLE = { kind: 'trouble', toy: 'monarchs', what: 'gpu', platform: 'android', os: '29' };

for (const [name, schema] of [
  ['schema.sql', read('schema.sql')],
  ['Nov 30 table + migration', `CREATE TABLE visits (day TEXT NOT NULL, toy TEXT NOT NULL, seconds INTEGER NOT NULL, again INTEGER NOT NULL,
     feel TEXT, laggy INTEGER NOT NULL, platform TEXT NOT NULL, build TEXT);
     ${read('migrations/2026-12-28-play.sql')}\n${read('migrations/2026-12-29-speed.sql')}\n${read('migrations/2026-12-31-close.sql')}`],
]) {
  const db = d1(schema);
  const r = await worker.fetch(post([OLD, NEW, CARD, SESSION, TROUBLE, { ...CARD, how: 'telepathy' }]), env(db));
  assert.equal(r.status, 204, name);
  const visits = db.db.prepare('SELECT * FROM visits ORDER BY seconds').all();
  assert.equal(visits.length, 2, name);
  assert.equal(visits[0].toy, 'bats');
  assert.equal(visits[0].touches, null, 'an old visit has no play');
  const v = visits[1];
  for (const k of ['toy', 'seconds', 'left', 'wait_ms', 'close_ms', 'screen', 'first_touch_ms', 'touches', 'demo', 'flips', 'off', 'fps', 'slow', 'rounds', 'best', 'players', 'hosted', 'failed', 'gpu_ms', 'gpu_slow_ms', 'hot', 'platform', 'build', 'os', 'tier']) {
    assert.equal(v[k], NEW[k], `${name}: visits.${k}`);
  }
  assert.equal(v.again, 1);
  assert.equal(v.feel, 'love');
  assert.ok(/^\d{4}-\d\d-\d\d$/.test(v.day));
  const cards = db.db.prepare('SELECT * FROM cards').all();
  assert.equal(cards.length, 1, 'the card that is off is dropped, the rest kept');
  assert.equal(cards[0].warm_ms, 180);
  assert.equal(cards[0].opened, 0);
  const s = db.db.prepare('SELECT * FROM sessions').get();
  assert.equal(s.first, 1);
  assert.equal(s.fps, 120);
  assert.equal(s.gpu_ms, 4);
  assert.equal(s.hot, 0);
  assert.equal(s.tier, 'a12-a13');
  assert.equal(db.db.prepare('SELECT what FROM troubles').get().what, 'gpu');
  // nothing anywhere holds the address
  const all = JSON.stringify([visits, cards, s]);
  assert.ok(!all.includes('203.0.113.9'));
}

const db = d1(read('schema.sql'));
assert.equal((await worker.fetch(post([OLD], 'https://elsewhere.example'), env(db))).status, 403);
assert.equal((await worker.fetch(post('not json'), env(db))).status, 400);
assert.equal((await worker.fetch(post([]), env(db))).status, 400);
assert.equal((await worker.fetch(post([{ ...OLD, seconds: 99999 }]), env(db))).status, 400);
assert.equal((await worker.fetch(post([{ ...OLD, toy: 'Robert; DROP TABLE visits' }]), env(db))).status, 400);
assert.equal((await worker.fetch(post([{ ...NEW, fps: 9000 }]), env(db))).status, 204, 'an optional field off is NULL');
assert.equal(db.db.prepare('SELECT fps FROM visits WHERE toy = ?').get('murmuration').fps, null);
assert.equal((await worker.fetch(post([{ ...NEW, toy: 'wave', tier: 'iPhone15,2', hot: 9 }]), env(db))).status, 204, 'a model is not a tier');
assert.deepEqual({ ...db.db.prepare('SELECT tier, hot FROM visits WHERE toy = ?').get('wave') }, { tier: null, hot: null });
assert.equal((await worker.fetch(post([{ ...OLD, kind: 'constructor' }, { ...OLD, kind: '__proto__' }]), env(db))).status, 400);
assert.equal((await worker.fetch(post([{ ...OLD, kind: 'constructor' }, OLD]), env(db))).status, 204);
assert.equal((await worker.fetch(post([OLD], 'https://paulbordjadze.com'), env(db))).status, 204);
console.log('worker_check: ok');
