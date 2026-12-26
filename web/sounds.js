// A player's own copy of Generals or Zero Hour, for its sounds: reads the installed game's
// archives in the browser, takes out what this game plays, and keeps that in the browser's
// storage. Nothing is sent anywhere, and nothing of it is part of this game: the tables below
// only say which of its units does the job of ours, and the lists that name the sound files are
// read from the player's copy. Music files of the player's own can be added the same way.

// Ours, theirs. As in docs/ZERO_HOUR.md.
const UNITS = {
  'EU Bulldozer': 'AmericaVehicleDozer', 'EU Harvester': 'AmericaVehicleChinook', 'EU Recon Trooper': 'AmericaInfantryRanger',
  'EU Rocket Trooper': 'AmericaInfantryMissileDefender', 'EU Sniper': 'AmericaInfantryPathfinder',
  'EU Commando': 'AmericaInfantryColonelBurton', 'EU Fox LRV': 'AmericaVehicleHumvee', 'EU APC': 'AmericaVehicleMedic',
  'EU Aegis Tank': 'AmericaTankCrusader', 'EU Heavy Assault Laser': 'AmericaTankPaladin', 'EU Assault APC': 'AmericaTankAvenger',
  'EU Railgun Tank': 'AmericaTankMicrowave', 'EU Howitzer': 'AmericaVehicleTomahawk', 'EU Sentry Drone': 'AmericaVehicleSentryDrone',
  'EU Longbow': 'AmericaVehicleComanche', 'EU Fighter': 'AmericaJetRaptor', 'EU Stealth Helicopter': 'AmericaJetStealthFighter',
  'EU Bomber': 'AmericaJetAurora',
  'APA Crane': 'ChinaVehicleDozer', 'APA Harvester': 'ChinaVehicleSupplyTruck', 'APA Red Guard': 'ChinaInfantryRedguard',
  'APA Tank Hunter': 'ChinaInfantryTankHunter', 'APA Saboteur': 'ChinaInfantryHacker', 'APA Commando': 'ChinaInfantryBlackLotus',
  'APA Warlord Tank': 'ChinaTankBattleMaster', 'APA Heavy Tank': 'ChinaTankOverlord', 'APA Gatling Tank': 'ChinaTankGattling',
  'APA Dragon Tank': 'ChinaTankDragon', 'APA Shadow Tank': 'ChinaTankECM', 'APA Troop Carrier': 'ChinaVehicleTroopCrawler',
  'APA Listening Post': 'ChinaVehicleListeningOutpost', 'APA Thunderfist': 'ChinaVehicleInfernoCannon',
  'APA Sunstorm': 'ChinaVehicleNukeLauncher', 'APA Fighter': 'ChinaJetMIG', 'APA Air Transport': 'ChinaVehicleHelix',
  'GLA Worker': 'GLAInfantryWorker', 'GLA Rebel': 'GLAInfantryRebel', 'GLA RPG Trooper': 'GLAInfantryTunnelDefender',
  'GLA Terrorist': 'GLAInfantryTerrorist', 'GLA Angry Mob': 'GLAInfantryAngryMobNexus', 'GLA Hijacker': 'GLAInfantryHijacker',
  'GLA Saboteur': 'GLAInfantrySaboteur', 'GLA Agent': 'GLAInfantryJarmenKell', 'GLA Technical': 'GLAVehicleTechnicalChassisOne',
  'GLA Scorpion Tank': 'GLATankScorpion', 'GLA Shrapnel Tank': 'GLATankMarauder', 'GLA Gun Truck': 'GLAVehicleQuadCannon',
  'GLA Rocket Buggy': 'GLAVehicleRocketBuggy', 'GLA Mobile Chemist': 'GLAVehicleToxinTruck', 'GLA Radar Van': 'GLAVehicleRadarVan',
  'GLA Combat Cycle': 'GLAVehicleCombatBike', 'GLA Battle Bus': 'GLAVehicleBattleBus', 'GLA Bomb Truck': 'GLAVehicleBombTruck',
  'GLA Rocket Artillery': 'GLAVehicleScudLauncher',
};
const ROLES = { create: 'VoiceCreate', select: 'VoiceSelect', move: 'VoiceMove', attack: 'VoiceAttack' };
// Our effects (audio/cues.rs, `Cue::key`) and the events that do for them.
const EFFECTS = {
  rifle: ['RangerWeapon', 'RedGuardWeapon'], machine: ['HumveeWeapon'], cannon: ['CrusaderTankWeapon', 'PaladinTankWeapon'],
  rocket: ['MissileDefenderWeapon'], launch: ['InfernoCannonWeapon'], burst: ['ExplosionRocketBuggyMissile'], ping: ['VehicleImpactLight'], blast: ['ExplosionGeneric'], strike: ['ExplosionCarpetBomb'],
  building: ['BuildingDie'], unit: ['TankDie'], cash: ['MoneyDeposited'], click: ['GUICommandBarClick'], refused: ['NoCanDoSound'],
  promoted: ['UnitPromoted'],
};
// The announcer's lines that say what ours do; the rest stay ours.
const NEWS = { power: 'LowPower', money: 'InsufficientFunds', rank: 'GeneralLevelUp' };
const SIDES = { eu: 'EvaUSA_', apa: 'EvaChina_', gla: 'EvaGLA_' };
const TRACKS = { eu: /^Game_USA_\d/i, apa: /^Game_CHI_\d/i, gla: /^Game_GLA_\d/i };
const PLAYABLE = /\.(mp3|ogg|oga|opus|flac|m4a|aac|wav)$/i;

const base = (path) => path.split(/[\\/]/).pop().toLowerCase();

/** The files in one of the game's archives: a map from lower-case path to `{file, at, n}`. */
export async function readBig(file) {
  const files = new Map();
  const head = new DataView(await file.slice(0, 16).arrayBuffer());
  if (head.byteLength < 16 || !/^BIG[F4]$/.test(String.fromCharCode(...new Uint8Array(head.buffer, 0, 4)))) return files;
  const size = Math.min(head.getUint32(12), file.size);
  const bytes = new Uint8Array(await file.slice(0, size).arrayBuffer()), view = new DataView(bytes.buffer);
  for (let k = head.getUint32(8), p = 16; k > 0 && p + 8 < size; k--) {
    const end = bytes.indexOf(0, p + 8);
    if (end < 0) break;
    const at = view.getUint32(p), n = view.getUint32(p + 4);
    if (at + n <= file.size) files.set(new TextDecoder('latin1').decode(bytes.subarray(p + 8, end)).toLowerCase(), { file, at, n });
    p = end + 1;
  }
  return files;
}

/** Reads one of the game's lists into `into`: `events` (name to file names) and `units` (object
 *  to its first event for each role). What is there already stays: the newer game comes first. */
export function readList(text, into) {
  let open = null, object = null;
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.replace(/(;|\/\/).*$/, '').trim();
    const start = /^(AudioEvent|DialogEvent|MusicTrack|Object|ChildObject|ObjectReskin)\s+(\w\S*)/i.exec(line);
    if (start) {
      open = object = null;
      const name = start[2].toLowerCase();
      if (/^object$/i.test(start[1])) { if (!into.units.has(name)) into.units.set(name, object = {}); }
      else if (!/object/i.test(start[1]) && !into.events.has(name)) into.events.set(name, open = { name: start[2], files: [] });
      continue;
    }
    const [, key, value] = /^(\w+)\s*=\s*(.*)$/.exec(line) ?? [];
    if (!key) continue;
    if (open && /^(sounds|filename)$/i.test(key)) open.files = value.split(/\s+/).filter(Boolean).map((f) => f.toLowerCase());
    if (object) for (const [role, theirs] of Object.entries(ROLES)) if (key.toLowerCase() === theirs.toLowerCase()) object[role] ??= value.toLowerCase();
  }
  return into;
}

/** What to take: our key to the file names that serve it. */
export function wanted({ events, units }) {
  const want = {}, files = (event) => events.get(event?.toLowerCase())?.files ?? [];
  const add = (key, list) => { if (list.length) want[key] = [...new Set(list)]; };
  for (const [ours, theirs] of Object.entries(UNITS)) {
    const u = units.get(theirs.toLowerCase());
    for (const role of Object.keys(ROLES)) add(`${ours}/${role}`, files(u?.[role]));
  }
  for (const [ours, theirs] of Object.entries(EFFECTS)) add(`effect/${ours}`, theirs.flatMap(files));
  for (const [side, prefix] of Object.entries(SIDES)) for (const [kind, name] of Object.entries(NEWS)) add(`${side}/${kind}`, files(prefix + name));
  return want;
}

/** Whether the game itself can read a WAV: 16-bit PCM or IMA ADPCM (`alpha::read_wav`). */
const plain = (b) => {
  const v = new DataView(b.buffer, b.byteOffset, b.length);
  for (let p = 12; p + 24 <= b.length; p += 8 + v.getUint32(p + 4, true) + (v.getUint32(p + 4, true) & 1)) {
    if (v.getUint32(p) !== 0x666d7420) continue; // "fmt "
    const format = v.getUint16(p + 8, true);
    return (format === 1 && v.getUint16(p + 22, true) === 16) || format === 0x11;
  }
  return false;
};

/** Anything a browser can play, as a 16-bit WAV. */
async function toWav(bytes) {
  const sound = await new OfflineAudioContext(1, 1, 22050).decodeAudioData(bytes.slice().buffer);
  const from = sound.getChannelData(0), out = new DataView(new ArrayBuffer(44 + from.length * 2));
  const text = (at, s) => [...s].forEach((c, i) => out.setUint8(at + i, c.charCodeAt(0)));
  text(0, 'RIFF'); out.setUint32(4, 36 + from.length * 2, true); text(8, 'WAVEfmt '); out.setUint32(16, 16, true);
  out.setUint16(20, 1, true); out.setUint16(22, 1, true); out.setUint32(24, sound.sampleRate, true);
  out.setUint32(28, sound.sampleRate * 2, true); out.setUint16(32, 2, true); out.setUint16(34, 16, true);
  text(36, 'data'); out.setUint32(40, from.length * 2, true);
  from.forEach((x, i) => out.setInt16(44 + i * 2, Math.max(-1, Math.min(1, x)) * 32767, true));
  return new Uint8Array(out.buffer);
}

/** Everything usable in `files` (a picked folder, or music files): `sounds`, our key to WAVs, and
 *  `music`, `{name, side, blob}` with the side it belongs to, "menu", or "" for all. */
export async function gather(files, progress = () => {}) {
  const path = (f) => (f.webkitRelativePath || f.name).toLowerCase();
  // Zero Hour's before Generals', so its lists and files win; loose files (a mod's) before both.
  const archives = files.filter((f) => /\.big$/i.test(f.name))
    .sort((a, b) => /zh/i.test(b.name) - /zh/i.test(a.name) || path(a).localeCompare(path(b)));
  const all = [new Map(files.filter((f) => !/\.big$/i.test(f.name)).map((f) => [path(f), { file: f, at: 0, n: f.size }]))];
  for (const [i, f] of archives.entries()) {
    progress(`Reading the archives (${i + 1} of ${archives.length})…`);
    all.push(await readBig(f));
  }
  const where = new Map();
  for (const m of all) for (const [name, entry] of m) if (!where.has(base(name))) where.set(base(name), entry);
  const blob = ({ file, at, n }) => file.slice(at, at + n);

  const lists = { events: new Map(), units: new Map() };
  const list = /(^|[\\/])ini[\\/](?!default[\\/])((voice|soundeffects|speech|music)|object[\\/].*)\.ini$/;
  for (const m of all) for (const [name, entry] of m) if (list.test(name)) readList(new TextDecoder('latin1').decode(await blob(entry).arrayBuffer()), lists);

  const sounds = {}, want = Object.entries(wanted(lists));
  let missing = 0;
  for (const [i, [key, names]] of want.entries()) {
    if (i % 20 === 0) progress(`Taking the sounds (${Math.round(100 * i / want.length)} %)…`);
    for (const name of names) {
      const entry = where.get(/\.\w+$/.test(name) ? name : `${name}.wav`);
      if (!entry) { missing++; continue; }
      let bytes = new Uint8Array(await blob(entry).arrayBuffer());
      try { if (!plain(bytes)) bytes = await toWav(bytes); } catch { missing++; continue; }
      (sounds[key] ??= []).push(bytes);
    }
  }

  progress('Taking the music…');
  const music = [];
  const take = (name, side, entry) => { if (entry) music.push({ name, side, blob: blob(entry) }); };
  for (const { name, files: [file] } of lists.events.values()) {
    if (!file) continue;
    if (/^shell$/i.test(name)) take(file, 'menu', where.get(base(file)));
    for (const [side, theirs] of Object.entries(TRACKS)) if (theirs.test(name)) take(file, side, where.get(base(file)));
  }
  // Without the game's lists, these are the player's own music files.
  if (!lists.events.size) for (const f of files) if (PLAYABLE.test(f.name)) music.push({ name: f.name.toLowerCase(), side: '', blob: f });
  return { sounds, music, missing };
}

/** The second import on top of the first: what is new replaces its like. */
export const merge = (old, now) => ({
  sounds: { ...old?.sounds, ...now.sounds },
  music: [...(old?.music ?? []).filter((m) => !now.music.some((n) => n.name === m.name && n.side === m.side)), ...now.music],
});

// The browser's storage: one record. IndexedDB, as it takes files whole and every browser has it.
const store = async (mode, act) => {
  const db = await new Promise((ok, no) => {
    const r = indexedDB.open('half-past-zero-sounds', 1);
    r.onupgradeneeded = () => r.result.createObjectStore('own');
    r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error);
  });
  try {
    return await new Promise((ok, no) => {
      const t = db.transaction('own', mode), r = act(t.objectStore('own'));
      t.oncomplete = () => ok(r.result); t.onerror = t.onabort = () => no(t.error);
    });
  } finally { db.close(); }
};
export const load = () => store('readonly', (s) => s.get('sounds'));
export const save = async (own) => {
  // The bytes themselves: a file on the player's disk may be gone tomorrow.
  const music = await Promise.all(own.music.map(async (m) => ({ ...m, blob: new Blob([await m.blob.arrayBuffer()]) })));
  await store('readwrite', (s) => s.put({ ...own, music }, 'sounds'));
};
export const clear = () => store('readwrite', (s) => s.delete('sounds'));
