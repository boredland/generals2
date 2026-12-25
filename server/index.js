// The multiplayer server: players meet in a Room (a Durable Object), which passes their
// messages on. The games run in the browsers, in lockstep; nothing of a match is stored but who
// sits where: a player whose connection drops has HOLD_MS to come back to their seat, and gets
// the match itself from another player's game.
import { DurableObject } from 'cloudflare:workers';
import { HOLD_MS, MAX_MESSAGE, REFRESH_MS, SEATS, newCode, newToken, readCode, readGame, readPlayers, readToken, writeGames } from './protocol.js';

const text = (body, status = 200) =>
  new Response(body, { status, headers: { 'Content-Type': 'text/plain; charset=utf-8', 'Cache-Control': 'no-store' } });

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (url.pathname === '/api/games' && request.method === 'GET') return text(writeGames(await env.LOBBY.getByName('lobby').list()));
    const join = url.pathname.match(/^\/api\/join\/([^/]+)$/) ?? url.pathname.match(/^\/api\/rejoin\/([^/]+)\/[^/]+$/);
    if (url.pathname !== '/api/host' && !join) return text('not found', 404);
    if (request.headers.get('Upgrade') !== 'websocket') return text('a WebSocket belongs here', 426);
    // Only this site's own page may open rooms.
    const origin = request.headers.get('Origin');
    if (!origin || new URL(origin).host !== url.host) return text('not from here', 403);
    if (join) {
      const code = readCode(join[1]);
      return code ? env.ROOM.getByName(code).fetch(request) : refuse('no such game');
    }
    for (let tries = 0; tries < 5; tries++) {
      const code = newCode();
      const room = env.ROOM.getByName(code);
      if (await room.reserve(code)) return room.fetch(request);
    }
    return refuse('the server is full, try again');
  },
};

/** A refusal a page can read: a WebSocket's HTTP error says nothing. */
function refuse(why) {
  const { 0: client, 1: server } = new WebSocketPair();
  server.accept();
  end(server, why);
  return new Response(null, { status: 101, webSocket: client });
}

/** Closes a connection, saying why first: the close itself may take a while to get through. */
function end(socket, why) {
  socket?.send(`closed\t${why}`);
  socket?.close(4000, why);
}

/**
 * One match: up to SEATS players, each connection with its seat's number. In the lobby seat 0 is
 * the host's and the others go to whoever comes; the match's start numbers them anew, as the
 * players of the match. Sockets hibernate, so all state is in them or in storage: `token:<n>` for
 * every seat that is someone's, `away:<n>` since when it is empty.
 */
export class Room extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    // Answers a page asking whether its own connection still works, without waking the room.
    ctx.setWebSocketAutoResponse(new WebSocketRequestResponsePair('s', 's'));
  }

  /** Whether this code was free; it is the caller's now. */
  async reserve(code) {
    const until = (await this.ctx.storage.get('reserved')) ?? 0;
    if ((await this.ctx.storage.get('started')) || this.seat(0) || until > Date.now()) return false;
    await this.ctx.storage.put({ code, reserved: Date.now() + 10_000 });
    return true;
  }

  /** Every open connection by its seat; a page that came back leaves its old one behind. */
  seats() {
    const open = this.ctx.getWebSockets().filter((s) => s.readyState === WebSocket.OPEN);
    return new Map(open.map((s) => [s.deserializeAttachment(), s]));
  }

  seat(n) {
    return this.seats().get(n);
  }

  /** The seats that are someone's, connected or not. */
  async taken() {
    return [...(await this.ctx.storage.list({ prefix: 'token:' })).keys()].map((k) => +k.slice(6));
  }

  /** To every seat but one. */
  tell(line, but) {
    for (const [n, s] of this.seats()) if (n !== but) s.send(line);
  }

  async fetch(request) {
    const path = new URL(request.url).pathname.split('/');
    if (path[2] === 'rejoin') return this.rejoin(path[4]);
    const { started, game } = Object.fromEntries(await this.ctx.storage.get(['started', 'game']));
    let n = 0;
    if (path[2] === 'host') {
      if (this.seat(0)) return refuse('that game is taken');
      const code = await this.ctx.storage.get('code');
      await this.ctx.storage.deleteAll();
      await this.ctx.storage.put('code', code);
    } else {
      // A started game first: its host may be away for the moment.
      if (started) return refuse('that game is full');
      const seats = this.seats();
      if (!seats.has(0)) return refuse('no such game');
      if (seats.size >= (game?.total ?? SEATS)) return refuse('that game is full');
      while (seats.has(n)) n++;
    }
    const token = newToken();
    await this.ctx.storage.put(`token:${n}`, token);
    const code = await this.ctx.storage.get('code');
    const { response, server } = this.accept(n);
    server.send(`seat\t${code}/${token}`);
    if (n === 0) {
      server.send(`code\t${code}`);
    } else {
      server.send('peer\t0');
      this.seat(0)?.send(`peer\t${n}`);
      await this.announce();
    }
    return response;
  }

  accept(n) {
    const { 0: client, 1: server } = new WebSocketPair();
    this.ctx.acceptWebSocket(server);
    server.serializeAttachment(n);
    return { response: new Response(null, { status: 101, webSocket: client }), server };
  }

  /** A player of a running match takes their seat again, by the token they got with it. */
  async rejoin(token) {
    const tokens = readToken(token) ? await this.ctx.storage.list({ prefix: 'token:' }) : new Map();
    const key = [...tokens.keys()].find((k) => tokens.get(k) === token);
    const { started, players, epoch = 0 } = Object.fromEntries(await this.ctx.storage.get(['started', 'players', 'epoch']));
    if (!started || !key) return refuse('that match is over');
    const n = +key.slice(6);
    // The seat's old connection may be one that broke without a word.
    end(this.seat(n), 'you came back to this match in another window');
    await this.ctx.storage.delete(`away:${n}`);
    await this.ctx.storage.put('epoch', epoch + SEATS);
    const { response, server } = this.accept(n);
    const seats = this.seats();
    const left = [];
    players.filter((p) => p !== n).forEach((p, i) => {
      if (!tokens.has(`token:${p}`)) left.push(p);
      else if (seats.has(p)) {
        // Both hear the same number, so each can tell what the other sent before from after.
        seats.get(p).send(`back\t${n}\t${epoch + i + 1}`);
        server.send(`back\t${p}\t${epoch + i + 1}`);
      } else server.send(`away\t${p}`);
    });
    // Who left comes last: then a page that lost the match knows who else there is to ask.
    for (const p of left) server.send(`left\t${p}`);
    return response;
  }

  async webSocketMessage(socket, message) {
    const n = socket.deserializeAttachment();
    if ((message.byteLength ?? message.length) > MAX_MESSAGE) return socket.close(1009, 'message too long');
    const seats = this.seats();
    // A last word from a connection its player has replaced would come out of turn.
    if (seats.get(n) !== socket) return;
    if (typeof message !== 'string') {
      // The first byte says who it is for, a bit a seat; they get it with who it is from.
      const bytes = new Uint8Array(message);
      const to = bytes[0];
      bytes[0] = n;
      for (const [p, s] of seats) if (p !== n && to & (1 << p)) s.send(message);
      return;
    }
    if (message === 'k') return this.tell(`k\t${n}`, n);
    const [kind, what] = message.split('\t');
    const started = await this.ctx.storage.get('started');
    if (kind === 'leave') return started && this.vacate(n);
    if (kind === 'beaten') return started && this.ctx.storage.put(`beaten:${n}`, true);
    if (n !== 0 || started) return;
    if (kind === 'kick') return +what > 0 && end(seats.get(+what), 'the host closed your seat');
    if (kind === 'started') return this.start(readPlayers(what));
    const game = readGame(message);
    if (!game) return;
    await this.ctx.storage.put('game', game);
    await this.announce();
    await this.ctx.storage.setAlarm(Date.now() + REFRESH_MS);
  }

  /** The match begins: each seat becomes the player the host says it is. */
  async start(players) {
    if (!players) return;
    const tokens = await this.ctx.storage.list({ prefix: 'token:' });
    const seats = this.seats();
    await this.ctx.storage.delete([...tokens.keys()]);
    const all = [...players.values()];
    const store = { started: true, players: all };
    for (const [n, s] of seats) if (!players.has(n)) end(s, 'the match began without you');
    for (const [n, p] of players) {
      // Without a token they left in the last moment, and are out.
      const token = tokens.get(`token:${n}`);
      if (token) store[`token:${p}`] = token;
      if (seats.has(n)) seats.get(n).serializeAttachment(p);
      else if (token) store[`away:${p}`] = Date.now();
    }
    await this.ctx.storage.put(store);
    this.tell('start');
    for (const [n, p] of players) if (!seats.has(n)) this.tell(`${tokens.has(`token:${n}`) ? 'away' : 'left'}\t${p}`);
    await this.ctx.storage.setAlarm(Date.now() + HOLD_MS);
    await this.announce();
  }

  /** A player is out of the match for good. */
  async vacate(n) {
    await this.ctx.storage.delete([`token:${n}`, `away:${n}`]);
    this.tell(`left\t${n}`, n);
    if (!(await this.taken()).length) await this.close();
  }

  async webSocketClose(socket) {
    await this.lost(socket);
  }

  async webSocketError(socket) {
    await this.lost(socket);
  }

  async lost(socket) {
    const n = socket.deserializeAttachment();
    // Someone who came after this one, or came back, keeps the seat; one who left had none.
    if (this.ctx.getWebSockets().some((s) => s !== socket && s.deserializeAttachment() === n && s.readyState === WebSocket.OPEN)) return;
    if (!(await this.ctx.storage.get(`token:${n}`))) return;
    if (await this.ctx.storage.get('started')) {
      // Nobody waits for someone who only watched.
      if (await this.ctx.storage.get(`beaten:${n}`)) return this.vacate(n);
      this.tell(`away\t${n}`, n);
      await this.ctx.storage.put(`away:${n}`, Date.now());
      // An earlier alarm is for a seat empty for longer.
      const alarm = await this.ctx.storage.getAlarm();
      const due = Date.now() + HOLD_MS;
      return this.ctx.storage.setAlarm(alarm ? Math.min(alarm, due) : due);
    }
    if (n > 0) {
      await this.ctx.storage.delete(`token:${n}`);
      this.seat(0)?.send(`gone\t${n}`);
      return this.announce(socket);
    }
    for (const s of this.seats().values()) end(s, 'the host left');
    await this.close();
  }

  /** Forgets the game. */
  async close() {
    await this.env.LOBBY.getByName('lobby').drop(await this.ctx.storage.get('code'));
    await this.ctx.storage.deleteAlarm();
    await this.ctx.storage.deleteAll();
  }

  /** The game as the list should show it now. */
  async announce(leaving) {
    const { code, game, started } = Object.fromEntries(await this.ctx.storage.get(['code', 'game', 'started']));
    const lobby = this.env.LOBBY.getByName('lobby');
    const seats = this.seats();
    if (!game || started || !seats.has(0)) return lobby.drop(code);
    const taken = [...seats.values()].filter((s) => s !== leaving).length;
    await lobby.put({ code, ...game, taken, open: taken < game.total });
  }

  /**
   * Says the game is still open, so the list can forget rooms that died without a word. In a
   * match, gives up on a seat left empty for HOLD_MS; a restart of the server closes every
   * connection without telling the room, so an empty seat may be news here.
   */
  async alarm() {
    if (!(await this.ctx.storage.get('started'))) {
      if (!this.seat(0)) return;
      await this.announce();
      return this.ctx.storage.setAlarm(Date.now() + REFRESH_MS);
    }
    const now = Date.now();
    let next = now + HOLD_MS;
    for (const n of (await this.taken()).filter((n) => !this.seat(n))) {
      let since = await this.ctx.storage.get(`away:${n}`);
      if (since === undefined) await this.ctx.storage.put(`away:${n}`, (since = now));
      if (now - since >= HOLD_MS || (await this.ctx.storage.get(`beaten:${n}`))) await this.vacate(n);
      else next = Math.min(next, since + HOLD_MS);
    }
    if (await this.ctx.storage.get('started')) await this.ctx.storage.setAlarm(next);
  }
}

/** The open games. */
export class Lobby extends DurableObject {
  async put(game) {
    await this.ctx.storage.put(`game:${game.code}`, { ...game, seen: Date.now() });
  }

  async drop(code) {
    if (code) await this.ctx.storage.delete(`game:${code}`);
  }

  async list() {
    const games = [...(await this.ctx.storage.list({ prefix: 'game:', limit: 200 })).values()];
    const old = games.filter((g) => Date.now() - g.seen > 3 * REFRESH_MS);
    if (old.length) await this.ctx.storage.delete(old.slice(0, 128).map((g) => `game:${g.code}`));
    return games.filter((g) => !old.includes(g)).sort((a, b) => b.open - a.open || b.seen - a.seen).slice(0, 50);
  }
}
