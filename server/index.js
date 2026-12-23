// The multiplayer server: two players meet in a Room (a Durable Object), which passes their
// messages on. The games run in the browsers, in lockstep; nothing of a match is stored.
import { DurableObject } from 'cloudflare:workers';
import { MAX_MESSAGE, REFRESH_MS, newCode, readCode, readGame, writeGames } from './protocol.js';

const text = (body, status = 200) =>
  new Response(body, { status, headers: { 'Content-Type': 'text/plain; charset=utf-8', 'Cache-Control': 'no-store' } });

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (url.pathname === '/api/games' && request.method === 'GET') return text(writeGames(await env.LOBBY.getByName('lobby').list()));
    const join = url.pathname.match(/^\/api\/join\/([^/]+)$/);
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

/** One match: a host and one other player. Sockets hibernate, so all state is in them or in storage. */
export class Room extends DurableObject {
  /** Whether this code was free; it is the caller's now. */
  async reserve(code) {
    const until = (await this.ctx.storage.get('reserved')) ?? 0;
    if (this.host() || until > Date.now()) return false;
    await this.ctx.storage.put({ code, reserved: Date.now() + 10_000 });
    return true;
  }

  host() {
    return this.ctx.getWebSockets('host').find((s) => s.readyState === WebSocket.OPEN);
  }

  guest() {
    return this.ctx.getWebSockets('guest').find((s) => s.readyState === WebSocket.OPEN);
  }

  async fetch(request) {
    const role = new URL(request.url).pathname === '/api/host' ? 'host' : 'guest';
    if (role === 'guest') {
      if (!this.host()) return refuse('no such game');
      if (this.guest() || (await this.ctx.storage.get('started'))) return refuse('that game is full');
    } else if (this.host()) {
      return refuse('that game is taken');
    }
    const { 0: client, 1: server } = new WebSocketPair();
    this.ctx.acceptWebSocket(server, [role]);
    server.serializeAttachment(role);
    if (role === 'host') {
      await this.ctx.storage.delete(['game', 'started', 'reserved']);
      server.send(`code\t${await this.ctx.storage.get('code')}`);
    } else {
      server.send('peer');
      this.host()?.send('peer');
      await this.announce();
    }
    return new Response(null, { status: 101, webSocket: client });
  }

  async webSocketMessage(socket, message) {
    const role = socket.deserializeAttachment();
    if ((message.byteLength ?? message.length) > MAX_MESSAGE) return socket.close(1009, 'message too long');
    const other = role === 'host' ? this.guest() : this.host();
    if (typeof message !== 'string' || message === 'k') return other?.send(message);
    if (role !== 'host') return;
    if (message === 'kick') return end(this.guest(), 'the host closed your seat');
    if (message === 'started') {
      await this.ctx.storage.put('started', true);
      return this.announce();
    }
    const game = readGame(message);
    if (!game) return;
    await this.ctx.storage.put('game', game);
    await this.announce();
    await this.ctx.storage.setAlarm(Date.now() + REFRESH_MS);
  }

  async webSocketClose(socket) {
    await this.left(socket);
  }

  async webSocketError(socket) {
    await this.left(socket);
  }

  async left(socket) {
    if (socket.deserializeAttachment() === 'guest') {
      // A guest who came after this one keeps the seat.
      if (!this.ctx.getWebSockets('guest').some((s) => s !== socket && s.readyState === WebSocket.OPEN)) this.host()?.send('gone');
      return this.announce(socket);
    }
    end(this.guest(), 'the host left');
    await this.env.LOBBY.getByName('lobby').drop(await this.ctx.storage.get('code'));
    await this.ctx.storage.deleteAlarm();
    await this.ctx.storage.deleteAll();
  }

  /** The game as the list should show it now. */
  async announce(leaving) {
    const { code, game, started } = Object.fromEntries(await this.ctx.storage.get(['code', 'game', 'started']));
    const lobby = this.env.LOBBY.getByName('lobby');
    if (!game || started || !this.host()) return lobby.drop(code);
    const guest = this.guest();
    await lobby.put({ code, ...game, open: !guest || guest === leaving });
  }

  /** Says the game is still open, so the list can forget rooms that died without a word. */
  async alarm() {
    if (!this.host() || (await this.ctx.storage.get('started'))) return;
    await this.announce();
    await this.ctx.storage.setAlarm(Date.now() + REFRESH_MS);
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
