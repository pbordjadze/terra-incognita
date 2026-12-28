// The relay's rules, checked against a running relay (relay.mjs here, or the Worker once deployed): three sockets
// in one room of two (the third refused), texts passed with their seat and never back to the sender, junk and long
// texts dropped, a departure told, a free seat taken again. Node 22's own WebSocket; no packages.
//
//   node tools/together/relay.mjs & node tools/together/relay_check.mjs [ws://127.0.0.1:8787]

const BASE = process.argv[2] ?? 'ws://127.0.0.1:8787';
const code = () => Array.from({ length: 4 }, () => 'BCDFGHJKLMNPQRSTVWXZ'[Math.floor(Math.random() * 20)]).join('');
const wait = ms => new Promise(r => setTimeout(r, ms));
let failed = 0;
const expect = (ok, what) => { console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`); if (!ok) failed++; };

function open(path) {
  const ws = new WebSocket(BASE + path);
  const got = [];
  ws.onmessage = e => got.push(JSON.parse(e.data));
  const opened = new Promise((res, rej) => { ws.onopen = res; ws.onerror = rej; });
  const closed = new Promise(res => { ws.onclose = res; });
  return { ws, got, opened, closed };
}

const room = `/v1/relaycheck/${code()}?most=2`;
const a = open(room); await a.opened; await wait(150);
const b = open(room); await b.opened; await wait(150);
expect(JSON.stringify(a.got[0]) === '{"you":0,"here":[0]}', `the first is seat 0: ${JSON.stringify(a.got[0])}`);
expect(JSON.stringify(b.got[0]) === '{"you":1,"here":[0,1]}', `the second is seat 1: ${JSON.stringify(b.got[0])}`);
expect(a.got.some(m => JSON.stringify(m) === '{"here":[0,1]}'), 'the first is told the second came');
const c = open(room); await c.opened; await c.closed;
expect(c.got.some(m => m.full === true), 'a third is refused: the room takes two');
b.ws.send('{"tap":[1,2]}'); b.ws.send(''); b.ws.send('x'.repeat(1025));
await wait(200);
const texts = a.got.filter(m => 'from' in m);
expect(texts.length === 1 && texts[0].from === 1 && texts[0].m === '{"tap":[1,2]}', `a text arrives with its seat, junk doesn't: ${JSON.stringify(texts)}`);
expect(!b.got.some(m => 'from' in m), 'no one hears their own');
for (let i = 0; i < 100; i++) b.ws.send(`${i}`);
await wait(300);
const n = a.got.filter(m => 'from' in m).length - 1;
expect(n > 0 && n <= 40, `a flood is cut to 40 a second: ${n} of 100 arrived`);
a.ws.close(); await a.closed; await wait(200);
expect(b.got.some(m => JSON.stringify(m) === '{"here":[1]}'), 'the other is told the first left');
const d = open(room); await d.opened; await wait(150);
expect(JSON.stringify(d.got[0]) === '{"you":0,"here":[0,1]}', `the free seat is taken again: ${JSON.stringify(d.got[0])}`);
const bad = open('/v1/relaycheck/AEIO'); const r = await Promise.race([bad.opened.then(() => 'open', () => 'refused'), bad.closed.then(() => 'refused')]);
expect(r === 'refused', 'a code that is no code is refused');
b.ws.close(); d.ws.close();
console.log(failed ? `${failed} failed` : 'all ok');
process.exit(failed ? 1 : 0);
