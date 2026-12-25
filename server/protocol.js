// The text side of the wire, shared by both objects and their tests. Matches themselves are
// binary messages (crates/g2-sim/src/net.rs) the server never looks into.
//
// (binary messages: a byte first, to the server the seats it is for, a bit each; from it the seat
// it is from)
//
// Client to server:  game <name> <map> <waves> <total> <build>
//                                                        the host's game, listed while open
//                    started <seat>:<player>,...         the match begins, with these players
//                    kick <seat>                         that player has to go
//                    leave                               out of the match for good
//                    beaten                              lost, and only watches: the seat isn't kept
//                    k                                   still here (passed on)
//                    s                                   does this connection work? (answered: s)
// Server to client:  code <CODE>                         what others join by
//                    seat <CODE>/<TOKEN>                 what this player comes back by, once the
//                                                        match began: /api/rejoin/<CODE>/<TOKEN>
//                    peer / gone <seat>                  in the lobby: someone came, or left
//                    start                               the match began: seats are players now
//                    away <player>                       their connection broke; the seat is kept
//                    back <player> <n>                   they are there again; n numbers this link
//                    left <player>                       they are out for good
//                    k <seat>                            they are still here
//                    closed <why>                        the connection ends
// Fields are separated by tabs.

/** No letters or digits that read alike. */
const LETTERS = 'ABCDEFGHJKMNPQRSTUVWXYZ23456789';
export const CODE_LENGTH = 5;
/** As many as a match can have (`MAX_PLAYERS` in crates/g2-sim/src/net.rs). */
export const SEATS = 8;
/** Bigger than anything a match sends. */
export const MAX_MESSAGE = 256 * 1024;
/** A listed room says so again this often; one unheard for three of these is dropped. */
export const REFRESH_MS = 60_000;

/** An empty seat in a running match is kept this long. */
export const HOLD_MS = 5 * 60_000;

export function newCode(random = (n) => crypto.getRandomValues(new Uint8Array(n))) {
  // 256 is not a multiple of 31, so bytes past the last full run are drawn again.
  let code = '';
  while (code.length < CODE_LENGTH) {
    for (const b of random(CODE_LENGTH)) {
      if (b < 256 - (256 % LETTERS.length) && code.length < CODE_LENGTH) code += LETTERS[b % LETTERS.length];
    }
  }
  return code;
}

export function readCode(text) {
  const code = text.toUpperCase();
  return code.length === CODE_LENGTH && [...code].every((c) => LETTERS.includes(c)) ? code : null;
}

/** What proves a seat is one's own: 128 random bits. */
export function newToken(random = (n) => crypto.getRandomValues(new Uint8Array(n))) {
  return [...random(16)].map((b) => b.toString(16).padStart(2, '0')).join('');
}

export function readToken(text) {
  return /^[0-9a-f]{32}$/.test(text ?? '') ? text : null;
}

/** A host's `game` line, or null for anything malformed. */
export function readGame(text) {
  const [kind, name, map, waves, total, build, ...rest] = text.split('\t');
  const plain = (s, max) => s !== undefined && s.length > 0 && s.length <= max && !/[\u0000-\u001f\u007f]/.test(s);
  if (kind !== 'game' || rest.length || !plain(name, 24) || !plain(map, 80)) return null;
  if (!/^[01]$/.test(waves ?? '') || !/^[1-8]$/.test(total ?? '') || !/^[0-9a-f]{1,16}-[0-9]{1,5}$/.test(build ?? '')) return null;
  return { name, map, waves: waves === '1', total: +total, build };
}

/** Which player each seat becomes, the host's among them, or null for anything malformed. */
export function readPlayers(text) {
  const pairs = (text ?? '').split(',').map((p) => p.match(/^([0-7]):([0-7])$/));
  if (pairs.some((p) => !p)) return null;
  const players = new Map(pairs.map((p) => [+p[1], +p[2]]));
  return players.has(0) && players.size === pairs.length && new Set(players.values()).size === pairs.length ? players : null;
}

/** One line per game: code, name, map, against waves, players there, players in all, build. */
export function writeGames(games) {
  return games.map((g) => [g.code, g.name, g.map, +g.waves, g.taken, g.total, g.build].join('\t')).join('\n');
}
