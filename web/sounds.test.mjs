// node --test web/sounds.test.mjs: the import of a player's sounds, on archives made here.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { gather, merge, readBig, readList, wanted } from './sounds.js';

function wav(format = 1, bits = 16) {
  const v = new DataView(new ArrayBuffer(48));
  [...'RIFF'].forEach((c, i) => v.setUint8(i, c.charCodeAt(0)));
  [...'WAVEfmt '].forEach((c, i) => v.setUint8(8 + i, c.charCodeAt(0)));
  v.setUint32(16, 16, true); v.setUint16(20, format, true); v.setUint16(22, 1, true); v.setUint16(34, bits, true);
  return new Uint8Array(v.buffer);
}

function big(name, files) {
  const text = new TextEncoder(), names = Object.keys(files).map((n) => text.encode(`${n}\0`));
  const bodies = Object.values(files).map((b) => (typeof b === 'string' ? text.encode(b) : b));
  const head = 16 + names.reduce((n, x) => n + 8 + x.length, 0);
  const out = new Uint8Array(head + bodies.reduce((n, b) => n + b.length, 0)), v = new DataView(out.buffer);
  out.set(text.encode('BIGF')); v.setUint32(4, out.length, true); v.setUint32(8, names.length); v.setUint32(12, head);
  let p = 16, at = head;
  names.forEach((n, i) => {
    v.setUint32(p, at); v.setUint32(p + 4, bodies[i].length); out.set(n, p + 8); out.set(bodies[i], at);
    p += 8 + n.length; at += bodies[i].length;
  });
  return new File([out], name);
}

const LISTS = {
  'Data\\INI\\Object\\AmericaInfantry.ini': `Object AmericaInfantryRanger
  Prerequisites
    Object = AmericaBarracks
  End
  VoiceSelect = AVoice ; the one
  VoiceMove = Nowhere
  UnitSpecificSounds
    VoiceCreate = BVoice
  End
End
ObjectReskin Another AmericaInfantryRanger
  VoiceSelect = BVoice
End`,
  'Data\\INI\\Voice.ini': 'AudioEvent AVoice\n  Sounds = one two ;three\n  Attack = four\nEnd\nAudioEvent BVoice\n  Sounds= five\nEnd',
  'Data\\INI\\Speech.ini': 'DialogEvent EvaUSA_LowPower\n  Filename =  low.wav\nEnd',
  'Data\\INI\\Default\\Voice.ini': 'AudioEvent AVoice\n  Sounds = wrong\nEnd',
  'Data\\INI\\Music.ini': 'MusicTrack Shell\n Filename = Menu.mp3\nEnd\nMusicTrack Game_USA_01\n Filename = usa.mp3\nEnd',
};

test('an archive lists its files', async () => {
  const f = await readBig(big('a.big', { 'Data\\X.txt': 'hello', 'b.wav': wav() }));
  assert.deepEqual([...f.keys()], ['data\\x.txt', 'b.wav']);
  const { file, at, n } = f.get('data\\x.txt');
  assert.equal(await file.slice(at, at + n).text(), 'hello');
  assert.equal((await readBig(new File(['no archive at all'], 'x.big'))).size, 0);
  assert.equal((await readBig(new File([], 'x.big'))).size, 0);
});

test('the lists say which files a unit speaks', () => {
  const lists = { events: new Map(), units: new Map() };
  for (const text of Object.values(LISTS)) readList(text, lists);
  const w = wanted(lists);
  assert.deepEqual(w['EU Recon Trooper/select'], ['one', 'two']);
  assert.deepEqual(w['EU Recon Trooper/create'], ['five']);
  assert.equal(w['EU Recon Trooper/move'], undefined);
  assert.deepEqual(w['eu/power'], ['low.wav']);
});

test('a folder gives its sounds and music, Zero Hour before Generals', async () => {
  const mine = wav(0x11, 4);
  const files = [
    big('INI.big', { 'Data\\INI\\Voice.ini': 'AudioEvent AVoice\n  Sounds = old\nEnd', 'one.wav': wav() }),
    big('INIZH.big', LISTS),
    big('AudioZH.big', { 'Data\\Audio\\Sounds\\English\\one.wav': mine, 'Data\\Audio\\Sounds\\five.wav': wav() }),
    big('Music.big', { 'Data\\Audio\\Tracks\\menu.mp3': 'm', 'Data\\Audio\\Tracks\\USA.mp3': 'u' }),
  ];
  const own = await gather(files);
  assert.deepEqual(own.sounds['EU Recon Trooper/select'], [mine]);
  assert.equal(own.sounds['EU Recon Trooper/create'].length, 1);
  assert.equal(own.missing, 2, 'two.wav and low.wav');
  assert.deepEqual(own.music.map((m) => [m.name, m.side]), [['menu.mp3', 'menu'], ['usa.mp3', 'eu']]);
  assert.equal(await own.music[1].blob.text(), 'u');
});

test('music files alone play for every side, and imports add up', async () => {
  const a = await gather([new File(['x'], 'Song.MP3'), new File(['y'], 'cover.jpg')]);
  assert.deepEqual(a.music.map((m) => [m.name, m.side]), [['song.mp3', '']]);
  const b = merge(a, await gather([new File(['z'], 'song.mp3'), new File(['z'], 'other.ogg')]));
  assert.equal(b.music.length, 2);
  assert.equal(await b.music[0].blob.text(), 'z');
  assert.deepEqual(merge(undefined, a).sounds, {});
});
