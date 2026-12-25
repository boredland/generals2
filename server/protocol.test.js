import assert from 'node:assert/strict';
import { test } from 'node:test';
import { CODE_LENGTH, newCode, readCode, readGame, readPlayers, writeGames } from './protocol.js';

test('codes read back, in any case', () => {
  for (let i = 0; i < 200; i++) {
    const code = newCode();
    assert.equal(code.length, CODE_LENGTH);
    assert.equal(readCode(code.toLowerCase()), code);
  }
  for (const bad of ['', 'ABC', 'ABCDEF', 'AB/DE', 'ABCO1']) assert.equal(readCode(bad), null, bad);
});

test('bytes that would favour some letters are drawn again', () => {
  const draws = [new Uint8Array([255, 0, 1, 254, 2]), new Uint8Array([3, 4, 5, 6, 7])];
  assert.equal(newCode(() => draws.shift()), 'ABCDE');
});

test('a game line is taken only whole and plain', () => {
  const line = 'game\tAda\tzh:Tournament Desert\t1\t4\tdeadbeef-5';
  assert.deepEqual(readGame(line), { name: 'Ada', map: 'zh:Tournament Desert', waves: true, total: 4, build: 'deadbeef-5' });
  for (const bad of ['', 'started', line + '\tx', line.replace('Ada', ''), line.replace('Ada', 'A\nda'), line.replace('\t1\t', '\t2\t'), line.replace('\t4\t', '\t9\t'),
    line.replace('Ada', 'x'.repeat(25)), line.replace('deadbeef-5', '<b>')]) assert.equal(readGame(bad), null, bad);
});

test('the list is a line a game', () => {
  const g = { code: 'ABCDE', name: 'Ada', map: 'M', waves: false, taken: 1, total: 3, open: true, build: 'a-5', seen: 1 };
  assert.equal(writeGames([g, g]), 'ABCDE\tAda\tM\t0\t1\t3\ta-5\nABCDE\tAda\tM\t0\t1\t3\ta-5');
  assert.equal(writeGames([]), '');
});

test('the start says who is which player', () => {
  assert.deepEqual([...readPlayers('0:0,3:2')], [[0, 0], [3, 2]]);
  for (const bad of [undefined, '', '1:0', '0:0,1:0', '0:0,0:1', '0:8', '0:0,', '0:0;1:1']) assert.equal(readPlayers(bad), null, bad);
});
