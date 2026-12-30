// The relay's rules, checked against a running relay (relay.mjs here, or the Worker once deployed): three sockets
// in one room of two (the third refused), texts passed with their seat and never back to the sender, junk and long
// texts dropped, a ping answered, a departure told, a free seat taken again; and, without a relay, a seat whose
// phone went quiet without closing given to the next to come; and round a big screen, who hears whom. Node 22's own WebSocket; no packages.
//
//   node tools/together/relay.mjs & node tools/together/relay_check.mjs [ws://127.0.0.1:8787]

import { Room, STALE } from './room.mjs';

const BASE = process.argv[2] ?? 'ws://127.0.0.1:8787';
const code = () => Array.from({ length: 4 }, () => 'BCDFGHJKLMNPQRSTVWXZ'[Math.floor(Math.random() * 20)]).join('');
const wait = ms => new Promise(r => setTimeout(r, ms));
let failed = 0;
const expect = (ok, what) => { console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`); if (!ok) failed++; };

function open(path) {
  const ws = new WebSocket(BASE + path);
  const got = [];
  ws.onmessage = e => got.push(e.data === 'pong' ? 'pong' : JSON.parse(e.data));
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
b.ws.send('ping'); await wait(200);
expect(b.got.includes('pong') && !a.got.some(m => m.m === 'ping'), 'a ping is answered to its sender alone');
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

// A phone gone quiet without a close: its seat is the next phone's once it is STALE, and its late close takes
// nothing from the one now in it.
const told = [];
const dropped = [];
const q = new Room((s, t) => told.push([s, t]), s => dropped.push(s));
q.arrive('A', 2, 0); q.arrive('B', 2, 0);
q.text(0, 'A', 'ping', STALE - 1000);
expect(q.arrive('C', 2, STALE / 2) === null, 'a full room with everyone heard from still refuses');
expect(q.arrive('C', 2, STALE + 5000) === 1 && dropped.join() === 'B', 'the quiet seat goes to the newcomer');
q.leave(1, 'B');
expect(q.seats.get(1) === 'C', "the quiet one's late close leaves the newcomer seated");
q.text(1, 'B', 'hi', STALE + 6000);
expect(!told.some(([, t]) => t.includes('"m":"hi"')), 'the quiet one can no longer speak for the seat');
// round a big screen: the screen's seat told to all, a pad heard by the screen only, the screen by every pad
const big = `/v1/relaycheck/${code()}?most=12`;
const sc = open(big + '&screen=1'); await sc.opened; await wait(150);
const pa = open(big); await pa.opened; await wait(150);
const pb = open(big); await pb.opened; await wait(150);
expect(JSON.stringify(sc.got[0]) === '{"you":0,"here":[0],"screen":0}', `the screen is told it is: ${JSON.stringify(sc.got[0])}`);
expect(JSON.stringify(pb.got[0]) === '{"you":2,"here":[0,1,2],"screen":0}', `a pad is told where the screen is: ${JSON.stringify(pb.got[0])}`);
pa.ws.send('"pad"'); sc.ws.send('"screen"');
await wait(250);
const heard = x => x.got.filter(m => typeof m === 'object' && 'from' in m).map(m => m.m);
expect(JSON.stringify(heard(sc)) === '["\\"pad\\""]', `the screen hears the pad: ${JSON.stringify(heard(sc))}`);
expect(JSON.stringify(heard(pb)) === '["\\"screen\\""]', `a pad hears the screen, not the other pad: ${JSON.stringify(heard(pb))}`);
sc.ws.close(); await sc.closed; await wait(200);
expect(pa.got.some(m => JSON.stringify(m) === '{"here":[1,2],"screen":-1}'), 'the pads are told the screen is away');
const sc2 = open(big + '&screen=1'); await sc2.opened; await wait(150);
expect(JSON.stringify(sc2.got[0]) === '{"you":0,"here":[0,1,2],"screen":0}', `the screen comes back as the screen: ${JSON.stringify(sc2.got[0])}`);
// a screen back before the relay saw its old socket close is the screen again; the old one plays as a pad
const sc3 = open(big + '&screen=1'); await sc3.opened; await wait(150);
const you3 = sc3.got[0] && sc3.got[0].you;
expect(sc3.got[0] && sc3.got[0].screen === you3, `the newest screen is the screen: ${JSON.stringify(sc3.got[0])}`);
expect(pa.got.some(m => typeof m === 'object' && m.screen === you3), `the pads are told the newest is the screen`);
pa.ws.close(); pb.ws.close(); sc2.ws.close(); sc3.ws.close();
console.log(failed ? `${failed} failed` : 'all ok');
process.exit(failed ? 1 : 0);
