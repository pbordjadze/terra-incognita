// The relay's rules, checked against a running relay (relay.mjs here, or the Worker once deployed): three sockets
// in one room of two (the third refused), texts passed with their seat and never back to the sender, junk and long
// texts dropped, a ping answered, a departure told, a free seat taken again; and, without a relay, a seat whose
// phone went quiet without closing given to the next to come; then a world's room: thirty sockets in it, a text to
// all the others, the keeper (the lowest seat) leaving and the next taking over, each seat's pace and the room's,
// junk, and, without a relay, the day's ceiling, a flood closed, a quiet seat freed. Node 22's own WebSocket; no
// packages.
//
//   node tools/together/relay.mjs & node tools/together/relay_check.mjs [ws://127.0.0.1:8787]

import { address, Room, STALE, WORLD_DAY, WORLD_FLOOD, WORLD_MOST, WORLD_ROOM_BURST, WORLD_SEAT_BURST, WORLD_STALE } from './room.mjs';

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

// ---- a world's room, through the relay
const world = `/v1/world-relaycheck${Math.floor(Math.random() * 1e9)}?most=200`;
const crowd = [];
for (let i = 0; i < 30; i++) { const w = open(world); await w.opened; crowd.push(w); await wait(15); }
await wait(300);
const seats = crowd.map(w => w.got.find(m => m && 'you' in m)?.you);
expect(seats.every((s, i) => s === i), `thirty in a world, seats 0 to 29: ${JSON.stringify(seats)}`);
const last = m => [...m.got].reverse().find(x => x && 'here' in x)?.here ?? [];
expect(crowd.every(w => last(w).length === 30), 'everyone hears all thirty are here');
crowd.forEach(w => { w.got.length = 0; });
crowd[5].ws.send('{"k":"call"}');
await wait(250);
const heard = crowd.filter(w => w.got.some(m => m.from === 5 && m.m === '{"k":"call"}')).length;
expect(heard === 29 && !crowd[5].got.some(m => 'from' in m), `a text reaches the other 29, not its sender: ${heard}`);
crowd[0].ws.close(); await crowd[0].closed; await wait(250);
expect(crowd.slice(1).every(w => last(w)[0] === 1 && !last(w).includes(0)), 'the keeper leaves: everyone hears it, and seat 1 is lowest');
const back = open(world); await back.opened; await wait(250);
expect(back.got[0]?.you === 0 && crowd[1].got.some(m => m.here && m.here[0] === 0), 'a newcomer takes seat 0, the lowest free, and keeps the world');
crowd[0] = back;
crowd.forEach(w => { w.got.length = 0; });
for (let i = 0; i < 40; i++) crowd[7].ws.send(`s${i}`);
await wait(300);
const paced = crowd[8].got.filter(m => m.from === 7).length;
expect(paced >= WORLD_SEAT_BURST && paced <= WORLD_SEAT_BURST + 2, `a seat's burst is cut to its pace: ${paced} of 40`);
await wait(3500);
crowd.forEach(w => { w.got.length = 0; });
for (const w of crowd.slice(1)) for (let i = 0; i < 4; i++) w.ws.send(`r${i}`);
for (let i = 0; i < 4; i++) crowd[0].ws.send(`k${i}`);
await wait(400);
const all = crowd[1].got.filter(m => 'from' in m && m.from !== 0).length + crowd[2].got.filter(m => m.from === 1).length;
const keeper = crowd[1].got.filter(m => m.from === 0).length;
expect(all <= WORLD_ROOM_BURST + 6, `the room as a whole is paced: ${all} of ${29 * 4} through`);
expect(keeper === 4, `the keeper's world goes through however busy the room: ${keeper} of 4`);
crowd[3].ws.send(''); crowd[3].ws.send('x'.repeat(1025)); await wait(200);
expect(!crowd[4].got.some(m => m.from === 3 && (m.m === '' || m.m.length > 1024)), 'junk and long texts are dropped in a world too');
const badWorld = open('/v1/world-Not_An_Id'); const bw = await Promise.race([badWorld.opened.then(() => 'open', () => 'refused'), badWorld.closed.then(() => 'refused')]);
expect(bw === 'refused', 'a world with no good id is refused');
for (const w of crowd) w.ws.close();

// ---- a world's rules, without a relay
expect(address('/v1/world-cranes', '?most=500').most === WORLD_MOST && address('/v1/world-cranes', '?most=2').most === WORLD_MOST, 'a world is always the relay\'s size, whatever a phone asks');
expect(address('/v1/world-cranes/BCDF', '').world === false, 'a friends room is never a world');
const wt = [];
const wd = [];
const w = new Room((sk, t) => wt.push([sk, t]), sk => wd.push(sk));
const day0 = 5 * 86400000;
for (let i = 0; i < 3; i++) w.arrive(`W${i}`, 200, day0, true);
w.day.n = WORLD_DAY - 2;
w.text(1, 'W1', 'a', day0 + 1000); w.text(1, 'W1', 'b', day0 + 1001);
expect(wt.filter(([, t]) => t.includes('"m":"b"')).length === 2, 'up to the day\'s ceiling, texts pass');
w.text(1, 'W1', 'c', day0 + 1002);
expect(w.seats.size === 0 && wd.length === 3 && wt.filter(([, t]) => t === '{"full":true}').length === 3, 'past it, everyone is told the room is full and closed');
expect(w.arrive('W9', 200, day0 + 5000, true) === null, 'and newcomers are refused for the rest of the day');
expect(w.arrive('W9', 200, day0 + 86400000, true) === 0, 'the next day, the world opens again');
const f = new Room(() => {}, sk => wd.push(sk));
f.arrive('F0', 200, 0, true); f.arrive('F1', 200, 0, true);
for (let i = 0; i < 8 * 35; i++) f.text(1, 'F1', `${i}`, 1000 + Math.floor(i / 35) * 1000 + (i % 35));
expect(WORLD_FLOOD < 8 * 31, '(the flood below outruns the limit)');
expect(!f.seats.has(1) && f.seats.has(0), 'a seat that floods past its pace is closed; the others stay');
const q2 = new Room(() => {}, () => {});
q2.arrive('A', 2, 0, true); q2.arrive('B', 2, 0, true);
q2.text(0, 'A', 'ping', WORLD_STALE - 1000);
expect(q2.arrive('C', 2, STALE + 5000) === null, 'a full world waits longer for a quiet seat than friends do');
expect(q2.arrive('C', 2, WORLD_STALE + 5000) === 1, 'then gives it to the newcomer');

console.log(failed ? `${failed} failed` : 'all ok');
process.exit(failed ? 1 : 0);
