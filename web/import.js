// The import of the player's 2013 alpha, off the page's thread: reads the files they picked where
// they are, has g2-import decode what the game uses, and keeps it as one file, the pack, in the
// browser's private storage. Nothing is uploaded.
//
// The pack is each decoded file's bytes one after the other, then the list of them as JSON
// ([[name, offset, size], ...]), then the list's length in 12 digits, then MAGIC. The end is
// written last, so a pack cut short is not one.
import init, { run } from './g2-import.js';

// Opened for writing, empty.
const create = async (name) => {
  const dir = await navigator.storage.getDirectory();
  const pack = await (await dir.getFileHandle(name, { create: true })).createSyncAccessHandle();
  pack.truncate(0);
  return pack;
};
// Appends to a file, whole or not at all.
const writer = (pack) => {
  let at = 0;
  return (bytes) => {
    const start = at;
    while (at < start + bytes.length) {
      const n = pack.write(bytes.subarray(at - start), { at });
      if (!n) throw new Error('The browser has no room left for the import.');
      at += n;
    }
    return start;
  };
};

// Either `files`, a folder to import, or `copy`, a pack saved before to put back.
onmessage = async ({ data: { files, copy, name, magic } }) => {
  let pack;
  try {
    if (copy) {
      if (await copy.slice(-magic.length).text() !== magic) throw new Error('This is not a file that “Save as a file” made.');
      pack = await create(name);
      const put = writer(pack), STEP = 8 << 20;
      for (let at = 0; at < copy.size; at += STEP) {
        put(new Uint8Array(await copy.slice(at, at + STEP).arrayBuffer()));
        postMessage({ part: `${Math.round(Math.min(1, (at + STEP) / copy.size) * 100)}%` });
      }
      pack.flush(); pack.close(); pack = undefined;
      return postMessage({ done: '', size: copy.size });
    }
    // The game's folder, or one above it: wherever Data/cas.cat is.
    const paths = new Map(files.map((f) => [(f.webkitRelativePath || f.name), f]));
    const cat = [...paths.keys()].filter((p) => /(^|\/)data\/cas\.cat$/i.test(p)).sort((a, b) => a.length - b.length)[0];
    if (!cat) throw new Error('This folder has no Data/cas.cat in it. Pick the folder that CnC.exe is in.');
    const root = cat.slice(0, -'data/cas.cat'.length);
    const input = new Map([...paths].filter(([p]) => p.startsWith(root)).map(([p, f]) => [p.slice(root.length), f]));
    // The installer's spelling of names is Windows', where case doesn't count.
    const lower = new Map([...input].map(([p, f]) => [p.toLowerCase(), f]));
    if (![...lower.keys()].some((p) => p.startsWith('utfwinassets/'))) {
      throw new Error('The folder UTFWinAssets is missing beside Data. Pick the folder that CnC.exe is in.');
    }

    pack = await create(name);
    const put = writer(pack), index = [];
    const reader = new FileReaderSync();
    // The data files are read in many small pieces, some next to each other: the last blocks read
    // are kept.
    const BLOCK = 1 << 17, blocks = new Map();
    const block = (file, key, i) => {
      const id = `${key}:${i}`;
      let b = blocks.get(id);
      if (!b) b = new Uint8Array(reader.readAsArrayBuffer(file.slice(i * BLOCK, (i + 1) * BLOCK)));
      blocks.delete(id); blocks.set(id, b);
      if (blocks.size > 512) blocks.delete(blocks.keys().next().value);
      return b;
    };
    const host = {
      read(path, offset, size) {
        const key = path.toLowerCase(), file = lower.get(key);
        if (!file) throw new Error(`${path} is missing`);
        const end = Math.min(file.size, size === undefined ? file.size : offset + size);
        if (end - offset >= BLOCK) return new Uint8Array(reader.readAsArrayBuffer(file.slice(offset, end)));
        const out = new Uint8Array(Math.max(0, end - offset));
        for (let p = offset; p < end;) {
          const i = Math.floor(p / BLOCK), from = p - i * BLOCK;
          const part = block(file, key, i).subarray(from, Math.min(BLOCK, from + end - p));
          if (!part.length) throw new Error(`${path} is cut short`);
          out.set(part, p - offset); p += part.length;
        }
        return out;
      },
      write(path, bytes) { index.push([path, put(bytes), bytes.length]); },
      isFile: (path) => lower.has(path.toLowerCase()),
      files: (folder) => {
        const inside = folder.toLowerCase().replace(/\/?$/, '/');
        return [...input.keys()].filter((p) => p.toLowerCase().startsWith(inside)).join('\n');
      },
      progress: (part) => postMessage({ part }),
    };
    await init();
    const summary = run(host);
    const list = new TextEncoder().encode(JSON.stringify(index));
    put(list);
    const end = new TextEncoder().encode(String(list.length).padStart(12, '0') + magic);
    const size = put(end) + end.length;
    pack.flush(); pack.close(); pack = undefined;
    postMessage({ done: summary, size });
  } catch (e) {
    try { pack?.truncate(0); pack?.close(); } catch { /* nothing to undo */ }
    postMessage({ failed: e?.message ?? String(e) });
  }
};
