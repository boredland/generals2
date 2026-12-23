// The text side of the wire, shared by both objects and their tests. Matches themselves are
// binary messages (crates/g2-sim/src/net.rs) the server never looks into.
//
// Client to server:  game <name> <map> <coop> <build>   the host's game, listed while open
//                    started                             the match began: no longer listed
//                    kick                                the other player has to go
//                    k                                   still here (passed on to the peer)
// Server to client:  code <CODE>                         what another player joins by
//                    peer / gone                         the other player came, or left
//                    k                                   the peer is still here
//                    closed <why>                        the connection ends
// Fields are separated by tabs.

/** No letters or digits that read alike. */
const LETTERS = 'ABCDEFGHJKMNPQRSTUVWXYZ23456789';
export const CODE_LENGTH = 5;
/** Bigger than anything a match sends. */
export const MAX_MESSAGE = 256 * 1024;
/** A listed room says so again this often; one unheard for three of these is dropped. */
export const REFRESH_MS = 60_000;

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

/** A host's `game` line, or null for anything malformed. */
export function readGame(text) {
  const [kind, name, map, coop, build, ...rest] = text.split('\t');
  const plain = (s, max) => s !== undefined && s.length > 0 && s.length <= max && !/[\u0000-\u001f\u007f]/.test(s);
  if (kind !== 'game' || rest.length || !plain(name, 24) || !plain(map, 80)) return null;
  if (!/^[01]$/.test(coop ?? '') || !/^[0-9a-f]{1,16}-[0-9]{1,5}$/.test(build ?? '')) return null;
  return { name, map, coop: coop === '1', build };
}

/** One line per game: code, name, map, coop, open seat, build. */
export function writeGames(games) {
  return games.map((g) => [g.code, g.name, g.map, +g.coop, +g.open, g.build].join('\t')).join('\n');
}
