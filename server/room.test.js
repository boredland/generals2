// The room itself (index.js), with the parts of Cloudflare it uses played by the few lines below.
import assert from 'node:assert/strict';
import { registerHooks } from 'node:module';
import { test } from 'node:test';
import { HOLD_MS } from './protocol.js';

registerHooks({
  resolve: (name, context, next) =>
    name === 'cloudflare:workers'
      ? { url: 'data:text/javascript,export class DurableObject{constructor(ctx,env){this.ctx=ctx;this.env=env}}', shortCircuit: true }
      : next(name, context),
});

/** One end of a connection: what it was sent, and why it was closed. */
class Socket {
  static OPEN = 1;
  readyState = 1;
  got = [];
  send(m) {
    assert.equal(this.readyState, 1, `sent ${m} on a closed connection`);
    this.got.push(m);
  }
  close(code, why) {
    [this.readyState, this.why] = [2, why];
  }
  accept() {}
  serializeAttachment(a) {
    this.role = a;
  }
  deserializeAttachment() {
    return this.role;
  }
  /** What came since the last look. */
  take() {
    return this.got.splice(0);
  }
}
globalThis.WebSocket = Socket;
globalThis.WebSocketPair = class {
  0 = {};
  1 = new Socket();
  constructor() {
    this[0].server = this[1];
  }
};
globalThis.WebSocketRequestResponsePair = class {};
globalThis.Response = class {
  constructor(_, { webSocket }) {
    this.server = webSocket.server;
  }
};
const { Room } = await import('./index.js');

function room() {
  const [kept, sockets, dropped] = [new Map(), [], []];
  const storage = {
    alarm: null,
    get: async (k) => (Array.isArray(k) ? new Map(k.filter((x) => kept.has(x)).map((x) => [x, kept.get(x)])) : kept.get(k)),
    put: async (k, v) => void (typeof k === 'object' ? Object.entries(k).forEach(([a, b]) => kept.set(a, b)) : kept.set(k, v)),
    delete: async (k) => void [k].flat().forEach((x) => kept.delete(x)),
    deleteAll: async () => kept.clear(),
    list: async ({ prefix }) => new Map([...kept].filter(([k]) => k.startsWith(prefix)).sort()),
    getAlarm: async () => storage.alarm,
    setAlarm: async (t) => void (storage.alarm = t),
    deleteAlarm: async () => void (storage.alarm = null),
  };
  const ctx = {
    storage,
    setWebSocketAutoResponse() {},
    acceptWebSocket: (s) => sockets.push(s),
    getWebSockets: () => sockets.filter((s) => !s.gone),
  };
  const r = new Room(ctx, { LOBBY: { getByName: () => ({ put: async () => {}, drop: async (c) => void dropped.push(c) }) } });
  const open = async (path) => (await r.fetch({ url: `https://here/api/${path}` })).server;
  const lose = async (s) => {
    [s.readyState, s.gone] = [3, true];
    await r.webSocketClose(s);
  };
  return { r, kept, storage, open, lose };
}

/** A match that has begun, its host's seat 0 player 0 and the guests' as `players` says. */
async function playing(players = [0, 1]) {
  const m = room();
  await m.r.reserve('ABCDE');
  const sockets = [await m.open('host')];
  for (const _ of players.slice(1)) sockets.push(await m.open('join/ABCDE'));
  const seats = sockets.map((s) => s.take().find((x) => x.startsWith('seat')).split('\t')[1]);
  await m.r.webSocketMessage(sockets[0], `started\t${players.map((p, n) => `${n}:${p}`)}`);
  for (const s of sockets) assert.deepEqual(s.take(), ['start']);
  return { ...m, sockets, seats };
}

const bytes = (...b) => new Uint8Array(b).buffer;
const read = (s) => s.take().map((b) => [...new Uint8Array(b)]);

test('the lobby seats whoever comes, as many as the game has room for', async () => {
  const m = room();
  await m.r.reserve('ABCDE');
  const host = await m.open('host');
  await m.r.webSocketMessage(host, 'game\tAda\tM\t0\t3\ta-5');
  host.take();
  const one = await m.open('join/ABCDE');
  const two = await m.open('join/ABCDE');
  assert.deepEqual(host.take(), ['peer\t1', 'peer\t2']);
  assert.equal(one.take().at(-1), 'peer\t0');
  assert.equal((await m.open('join/ABCDE')).why, 'that game is full');
  await m.r.webSocketMessage(host, bytes(0b110, 7));
  await m.r.webSocketMessage(two, bytes(0b001, 9));
  assert.deepEqual([read(host), read(one)], [[[2, 9]], [[0, 7]]]);
  await m.lose(one);
  assert.deepEqual(host.take(), ['gone\t1']);
  await m.open('join/ABCDE');
  assert.deepEqual(host.take(), ['peer\t1'], 'the seat is free for the next');
  await m.r.webSocketMessage(host, 'kick\t2');
  assert.equal(two.why, 'the host closed your seat');
  await m.lose(host);
  assert.equal(m.kept.size, 0, 'the host closes the game');
});

test('the match numbers its players, and messages go by those', async () => {
  const m = await playing([0, 3, 2]);
  await m.r.webSocketMessage(m.sockets[1], bytes(0b0101, 1));
  assert.deepEqual(m.sockets.map(read), [[[3, 1]], [], [[3, 1]]]);
  await m.r.webSocketMessage(m.sockets[2], bytes(0b1000, 2));
  assert.deepEqual(m.sockets.map(read), [[], [[2, 2]], []]);
  await m.r.webSocketMessage(m.sockets[1], 'k');
  assert.deepEqual(m.sockets.map((s) => s.take()), [['k\t3'], [], ['k\t3']]);
});

test('a lost connection leaves the seat empty, and its token fills it again', async () => {
  const m = await playing([0, 1, 2]);
  const [host, guest, third] = m.sockets;
  await m.lose(guest);
  assert.deepEqual([host.take(), third.take()], [['away\t1'], ['away\t1']]);
  assert.equal((await m.open('join/ABCDE')).why, 'that game is full', 'nobody else gets it');
  assert.equal((await m.open(`rejoin/ABCDE/${'0'.repeat(32)}`)).why, 'that match is over', 'nor without the token');
  assert.equal((await m.open('rejoin/ABCDE/undefined')).why, 'that match is over');
  const back = await m.open(`rejoin/${m.seats[1]}`);
  assert.deepEqual([host.take(), third.take(), back.take()], [['back\t1\t1'], ['back\t1\t2'], ['back\t0\t1', 'back\t2\t2']]);
  await m.r.webSocketMessage(back, bytes(0b101, 3));
  assert.deepEqual([read(host), read(third)], [[[1, 3]], [[1, 3]]], 'messages pass again');
  await m.lose(host);
  assert.deepEqual(back.take(), ['away\t0'], 'a host comes back just the same');
  const again = await m.open(`rejoin/${m.seats[0]}`);
  assert.deepEqual([again.take(), back.take()], [['back\t1\t9', 'back\t2\t10'], ['back\t0\t9']]);
});

test('coming back replaces a connection that broke without a word', async () => {
  const m = await playing();
  const [host, guest] = m.sockets;
  const back = await m.open(`rejoin/${m.seats[1]}`);
  assert.equal(guest.why, 'you came back to this match in another window');
  assert.deepEqual([host.take(), back.take()], [['back\t1\t1'], ['back\t0\t1']]);
  await m.r.webSocketMessage(guest, bytes(1, 3));
  await m.r.webSocketMessage(guest, 'leave');
  await m.lose(guest);
  assert.deepEqual([host.take(), host.why], [[], undefined], 'the old one has no more say');
});

test('all may be away, and find each other again', async () => {
  const m = await playing();
  await m.lose(m.sockets[1]);
  await m.lose(m.sockets[0]);
  const host = await m.open(`rejoin/${m.seats[0]}`);
  assert.deepEqual(host.take(), ['away\t1']);
  const guest = await m.open(`rejoin/${m.seats[1]}`);
  assert.deepEqual([host.take(), guest.take()], [['back\t1\t9'], ['back\t0\t9']]);
});

test('whoever leaves is out for good, and the match goes on for the rest', async () => {
  const m = await playing([0, 1, 2]);
  const [host, guest, third] = m.sockets;
  await m.r.webSocketMessage(host, 'leave');
  await m.lose(host);
  assert.deepEqual([guest.take(), third.take()], [['left\t0'], ['left\t0']]);
  assert.equal((await m.open(`rejoin/${m.seats[0]}`)).why, 'that match is over');
  await m.lose(guest);
  third.take();
  const back = await m.open(`rejoin/${m.seats[1]}`);
  assert.deepEqual(back.take(), ['back\t2\t2', 'left\t0'], 'who left is told last');
  await m.r.webSocketMessage(back, 'leave');
  await m.r.webSocketMessage(third, 'leave');
  assert.equal(m.kept.size, 0, 'the last one closes the room');
});

test('an empty seat is kept for a while only, also one the room was not told of', async (t) => {
  t.mock.timers.enable({ apis: ['Date'], now: 1e9 });
  for (const told of [true, false]) {
    const m = await playing([0, 1, 2]);
    const [host, guest] = m.sockets;
    if (told) await m.lose(guest);
    else [guest.readyState, guest.gone] = [3, true];
    let alarms = 0;
    host.take();
    while (!host.got.length) {
      assert.ok(++alarms < 4, 'the seat goes');
      t.mock.timers.setTime(m.storage.alarm);
      await m.r.alarm();
    }
    assert.deepEqual(host.take(), ['left\t1']);
    assert.equal(alarms, told ? 1 : 2);
    assert.equal((await m.open(`rejoin/${m.seats[1]}`)).why, 'that match is over');
    assert.ok(m.storage.alarm > Date.now(), 'the others are still watched over');
  }
  assert.ok(HOLD_MS >= 60_000);
});

test('nobody waits for a beaten player who goes away', async () => {
  const { r, sockets, lose } = await playing([0, 1, 2]);
  const [host, a, b] = sockets;
  await r.webSocketMessage(a, 'beaten');
  await lose(a);
  assert.deepEqual([host.take(), b.take()], [['left\t1'], ['left\t1']]);
  await lose(b);
  assert.deepEqual(host.take(), ['away\t2']);
});

test('one who drops out as the match begins is waited for', async () => {
  const m = room();
  await m.r.reserve('ABCDE');
  const host = await m.open('host');
  const guest = await m.open('join/ABCDE');
  const seat = guest.take()[0].split('\t')[1];
  [guest.readyState, guest.gone] = [3, true];
  host.take();
  await m.r.webSocketMessage(host, 'started\t0:0,1:1');
  await m.r.webSocketClose(guest);
  assert.deepEqual(host.take().slice(0, 2), ['start', 'away\t1']);
  assert.deepEqual((await m.open(`rejoin/${seat}`)).take(), ['back\t0\t1']);
});
