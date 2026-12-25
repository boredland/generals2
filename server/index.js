// The multiplayer server: two players meet in a Room (a Durable Object), which passes their
// messages on. The games run in the browsers, in lockstep; nothing of a match is stored but who
// sits where: a player whose connection drops has HOLD_MS to come back to their seat, and gets
// the match itself from the other player's game.
import { DurableObject } from 'cloudflare:workers';
import { HOLD_MS, MAX_MESSAGE, REFRESH_MS, newCode, newToken, readCode, readGame, readToken, writeGames } from './protocol.js';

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

/** One match: a host and one other player. Sockets hibernate, so all state is in them or in storage. */
export class Room extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    // Answers a page asking whether its own connection still works, without waking the room.
    ctx.setWebSocketAutoResponse(new WebSocketRequestResponsePair('s', 's'));
  }

  /** Whether this code was free; it is the caller's now. */
  async reserve(code) {
    const until = (await this.ctx.storage.get('reserved')) ?? 0;
    if (this.host() || until > Date.now()) return false;
    await this.ctx.storage.put({ code, reserved: Date.now() + 10_000 });
    return true;
  }

  /** The connection in a seat now: a page that came back leaves its old one behind. */
  seat(role) {
    return this.ctx.getWebSockets(role).find((s) => s.readyState === WebSocket.OPEN);
  }

  host() {
    return this.seat('host');
  }

  guest() {
    return this.seat('guest');
  }

  async fetch(request) {
    const path = new URL(request.url).pathname.split('/');
    if (path[2] === 'rejoin') return this.rejoin(path[4]);
    const role = path[2] === 'host' ? 'host' : 'guest';
    if (role === 'guest') {
      // A started game first: its host may be away for the moment.
      if (await this.ctx.storage.get('started')) return refuse('that game is full');
      if (!this.host()) return refuse('no such game');
      if (this.guest()) return refuse('that game is full');
    } else if (this.host()) {
      return refuse('that game is taken');
    }
    const token = newToken();
    if (role === 'host') await this.ctx.storage.delete(['game', 'started', 'reserved', 'token:guest', 'epoch']);
    await this.ctx.storage.put(`token:${role}`, token);
    const code = await this.ctx.storage.get('code');
    const { response, server } = this.accept(role);
    server.send(`seat\t${code}/${token}`);
    if (role === 'host') {
      server.send(`code\t${code}`);
    } else {
      server.send('peer');
      this.host()?.send('peer');
      await this.announce();
    }
    return response;
  }

  accept(role) {
    const { 0: client, 1: server } = new WebSocketPair();
    this.ctx.acceptWebSocket(server, [role]);
    server.serializeAttachment(role);
    return { response: new Response(null, { status: 101, webSocket: client }), server };
  }

  /** A player of a running match takes their seat again, by the token they got with it. */
  async rejoin(token) {
    const s = Object.fromEntries(await this.ctx.storage.get(['started', 'token:host', 'token:guest', 'epoch']));
    const role = readToken(token) && ['host', 'guest'].find((r) => s[`token:${r}`] === token);
    if (!s.started || !role) return refuse('that match is over');
    // The seat's old connection may be one that broke without a word.
    end(this.seat(role), 'you came back to this match in another window');
    const epoch = (s.epoch ?? 0) + 1;
    await this.ctx.storage.put('epoch', epoch);
    await this.ctx.storage.delete(`away:${role}`);
    const { response, server } = this.accept(role);
    const other = this.seat(role === 'host' ? 'guest' : 'host');
    if (other) {
      // Both hear the same number, so each can tell what the other sent before from after.
      other.send(`back\t${epoch}`);
      server.send(`back\t${epoch}`);
    } else {
      server.send('away');
    }
    return response;
  }

  async webSocketMessage(socket, message) {
    const role = socket.deserializeAttachment();
    if ((message.byteLength ?? message.length) > MAX_MESSAGE) return socket.close(1009, 'message too long');
    // A last word from a connection its player has replaced would come out of turn.
    if (this.seat(role) !== socket) return;
    const other = role === 'host' ? this.guest() : this.host();
    if (typeof message !== 'string' || message === 'k') return other?.send(message);
    if (message === 'leave') {
      if (!(await this.ctx.storage.get('started'))) return;
      end(other, 'the other player left');
      return this.close();
    }
    if (role !== 'host') return;
    if (message === 'kick') return end(this.guest(), 'the host closed your seat');
    if (message === 'started') {
      await this.ctx.storage.put('started', true);
      await this.ctx.storage.setAlarm(Date.now() + HOLD_MS);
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
    const role = socket.deserializeAttachment();
    // Someone who came after this one, or came back, keeps the seat.
    if (this.ctx.getWebSockets(role).some((s) => s !== socket && s.readyState === WebSocket.OPEN)) return;
    if (await this.ctx.storage.get('started')) {
      this.seat(role === 'host' ? 'guest' : 'host')?.send('away');
      await this.ctx.storage.put(`away:${role}`, Date.now());
      return this.ctx.storage.setAlarm(Date.now() + HOLD_MS);
    }
    if (role === 'guest') {
      this.host()?.send('gone');
      return this.announce(socket);
    }
    end(this.guest(), 'the host left');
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
    if (!game || started || !this.host()) return lobby.drop(code);
    const guest = this.guest();
    await lobby.put({ code, ...game, open: !guest || guest === leaving });
  }

  /**
   * Says the game is still open, so the list can forget rooms that died without a word. In a
   * match, gives up on a seat left empty for HOLD_MS; a restart of the server closes every
   * connection without telling the room, so an empty seat may be news here.
   */
  async alarm() {
    if (!(await this.ctx.storage.get('started'))) {
      if (!this.host()) return;
      await this.announce();
      return this.ctx.storage.setAlarm(Date.now() + REFRESH_MS);
    }
    const now = Date.now();
    let next = now + HOLD_MS;
    for (const role of ['host', 'guest'].filter((r) => !this.seat(r))) {
      let since = await this.ctx.storage.get(`away:${role}`);
      if (since === undefined) await this.ctx.storage.put(`away:${role}`, (since = now));
      if (now - since >= HOLD_MS) {
        end(this.host(), "the other player didn't come back");
        end(this.guest(), "the other player didn't come back");
        return this.close();
      }
      next = Math.min(next, since + HOLD_MS);
    }
    await this.ctx.storage.setAlarm(next);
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
