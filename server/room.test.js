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
    setAlarm: async (t) => void (storage.alarm = t),
    deleteAlarm: async () => void (storage.alarm = null),
  };
  const ctx = {
    storage,
    setWebSocketAutoResponse() {},
    acceptWebSocket: (s, [role]) => sockets.push(Object.assign(s, { tag: role })),
    getWebSockets: (role) => sockets.filter((s) => s.tag === role && !s.gone),
  };
  const r = new Room(ctx, { LOBBY: { getByName: () => ({ put: async () => {}, drop: async (c) => void dropped.push(c) }) } });
  const open = async (path) => (await r.fetch({ url: `https://here/api/${path}` })).server;
  const lose = async (s) => {
    [s.readyState, s.gone] = [3, true];
    await r.webSocketClose(s);
  };
  return { r, kept, storage, open, lose };
}

/** A match that has begun: its room, both connections and what each comes back by. */
async function playing() {
  const m = room();
  await m.r.reserve('ABCDE');
  const host = await m.open('host');
  const guest = await m.open('join/ABCDE');
  const seat = (s) => s.take().find((x) => x.startsWith('seat')).split('\t')[1];
  const seats = [seat(host), seat(guest)];
  await m.r.webSocketMessage(host, 'started');
  return { ...m, host, guest, seats };
}

test('a lost connection leaves the seat empty, and its token fills it again', async () => {
  const m = await playing();
  await m.lose(m.guest);
  assert.deepEqual(m.host.take(), ['away']);
  assert.equal((await m.open('join/ABCDE')).why, 'that game is full', 'nobody else gets it');
  assert.equal((await m.open(`rejoin/ABCDE/${'0'.repeat(32)}`)).why, 'that match is over', 'nor without the token');
  assert.equal((await m.open('rejoin/ABCDE/undefined')).why, 'that match is over');
  const back = await m.open(`rejoin/${m.seats[1]}`);
  assert.deepEqual([m.host.take(), back.take()], [['back\t1'], ['back\t1']]);
  await m.r.webSocketMessage(back, new ArrayBuffer(3));
  assert.equal(m.host.take().length, 1, 'messages pass again');
  await m.lose(m.host);
  assert.deepEqual(back.take(), ['away'], 'a host comes back just the same');
  const host = await m.open(`rejoin/${m.seats[0]}`);
  assert.deepEqual([host.take(), back.take()], [['back\t2'], ['back\t2']]);
});

test('coming back replaces a connection that broke without a word', async () => {
  const m = await playing();
  const back = await m.open(`rejoin/${m.seats[1]}`);
  assert.equal(m.guest.why, 'you came back to this match in another window');
  assert.deepEqual([m.host.take(), back.take()], [['back\t1'], ['back\t1']]);
  await m.r.webSocketMessage(m.guest, new ArrayBuffer(3));
  await m.r.webSocketMessage(m.guest, 'leave');
  await m.lose(m.guest);
  assert.deepEqual([m.host.take(), m.host.why], [[], undefined], 'the old one has no more say');
});

test('both may be away, and find each other again', async () => {
  const m = await playing();
  await m.lose(m.guest);
  await m.lose(m.host);
  const host = await m.open(`rejoin/${m.seats[0]}`);
  assert.deepEqual(host.take(), ['away']);
  const guest = await m.open(`rejoin/${m.seats[1]}`);
  assert.deepEqual([host.take(), guest.take()], [['back\t2'], ['back\t2']]);
});

test('leaving ends the match for good', async () => {
  const m = await playing();
  await m.r.webSocketMessage(m.guest, 'leave');
  assert.equal(m.host.why, 'the other player left');
  assert.equal((await m.open(`rejoin/${m.seats[1]}`)).why, 'that match is over');
  assert.equal(m.kept.size, 0);
});

test('an empty seat is kept for a while only, also one the room was not told of', async (t) => {
  t.mock.timers.enable({ apis: ['Date'], now: 1e9 });
  for (const told of [true, false]) {
    const m = await playing();
    if (told) await m.lose(m.guest);
    else [m.guest.readyState, m.guest.gone] = [3, true];
    let alarms = 0;
    while (m.kept.size) {
      assert.ok(++alarms < 4, 'the room goes');
      assert.equal(m.host.why, undefined);
      t.mock.timers.setTime(m.storage.alarm);
      await m.r.alarm();
    }
    assert.equal(m.host.why, "the other player didn't come back");
    assert.equal(alarms, told ? 1 : 2);
  }
  assert.ok(HOLD_MS >= 60_000);
});

test('before the match a seat left is free for the next', async () => {
  const m = room();
  await m.r.reserve('ABCDE');
  const host = await m.open('host');
  const first = await m.open('join/ABCDE');
  host.take();
  await m.lose(first);
  assert.deepEqual(host.take(), ['gone']);
  assert.equal((await m.open('join/ABCDE')).why, undefined);
});
