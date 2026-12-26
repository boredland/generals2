#!/usr/bin/env python3
"""Cuts the game's effects out of public-domain recordings, as crates/g2-client/sound/sounds.toml
says, and packs them into crates/g2-client/sound/effects.pack, which the game plays (audio.rs).

The game doesn't need this: it is run when a sound changes, and the pack is kept in the
repository. The recordings are not (some 300 MB): `fetch` gets those the list names from
archive.org into WORK. All are CC0; `sounds.toml` names each.

Usage, with numpy, scipy, soundfile and ffmpeg:
  python make-sounds.py fetch WORK          # what WORK doesn't have yet
  python make-sounds.py pack WORK [--listen FOLDER]   # FOLDER: each take as a WAV, too
"""

import argparse
import re
import struct
import subprocess
import tomllib
import urllib.parse
import urllib.request
import zipfile
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from functools import lru_cache
from pathlib import Path

import numpy as np
import soundfile as sf
from scipy.signal import butter, fftconvolve, resample_poly, sosfilt, sosfiltfilt

SOUND = Path(__file__).resolve().parent.parent / "crates/g2-client/sound"
RATE = 32000
QUALITY = 4
FIREARMS = "the-free-firearm-sound-effects-library-by-still-north-media/Prepared SFX Library.zip"


def recordings():
    """The list, and the recordings it uses: their short names and where they are."""
    said = tomllib.loads((SOUND / "sounds.toml").read_text())
    return said.pop("recordings"), said


def path(work, where):
    """Where a recording is kept in WORK: `item/file` as on archive.org, or `firearms:file`."""
    if where.startswith("firearms:"):
        return work / "firearms" / where.removeprefix("firearms:")
    return work / where


def fetch(work):
    def get(name):
        to = work / name
        if to.exists():
            return
        to.parent.mkdir(parents=True, exist_ok=True)
        url = "https://archive.org/download/" + urllib.parse.quote(name)
        with urllib.request.urlopen(url, timeout=300) as r:
            to.write_bytes(r.read())
        print(name, flush=True)

    places = list(recordings()[0].values())
    whole = {FIREARMS if p.startswith("firearms:") else p for p in places}
    with ThreadPoolExecutor(4) as pool:
        list(pool.map(get, sorted(whole)))
    if FIREARMS in whole:
        with zipfile.ZipFile(work / FIREARMS) as z:
            for p in places:
                if p.startswith("firearms:") and not path(work, p).exists():
                    to = path(work, p)
                    to.parent.mkdir(parents=True, exist_ok=True)
                    to.write_bytes(z.read("Prepared SFX Library/" + p.removeprefix("firearms:")))


def db(x):
    return 10 ** (x / 20)


def filtered(x, kind, hz, order=2):
    return sosfilt(butter(order, hz, kind, fs=RATE, output="sos"), x)


@lru_cache(None)
def load(file):
    x, rate = sf.read(file, dtype="float64", always_2d=True)
    x, g = x.mean(1), np.gcd(rate, RATE)
    return resample_poly(x, RATE // g, rate // g)


def cut(x, at, secs, pitch=1.0, snap=True):
    """`secs` of `x` from the attack nearest `at` on, played at `pitch`; what isn't there is silent."""
    if snap:
        # The steepest rise within 80 ms, a breath before it.
        h = RATE // 1000
        a, b = max(0, int((at - 0.08) * RATE)), int((at + 0.08) * RATE)
        e = np.add.reduceat(x[a:b] ** 2, np.arange(0, len(x[a:b]), h))
        rise = np.convolve(e, [1, 1, 1, -1, -1, -1], "same") if len(e) > 6 else e
        at = (a + int(rise.argmax()) * h) / RATE - 0.004
    a, n = max(0, int(at * RATE)), int(secs * pitch * RATE)
    y = x[a : a + n]
    y = np.pad(y, (0, n - len(y)))
    if pitch != 1.0:
        out = int(secs * RATE)
        if pitch > 1:
            y = sosfiltfilt(butter(6, 0.45 * RATE / pitch, fs=RATE, output="sos"), y)
        y = np.interp(np.arange(out) * pitch, np.arange(n), y)
    return y


def thump(secs, high, low, fall, length):
    """What an old recording can't have: a sine that falls from `high` to `low` Hz and dies away."""
    t = np.arange(int(secs * RATE)) / RATE
    f = low + (high - low) * np.exp(-t / fall)
    return np.sin(2 * np.pi * np.cumsum(f) / RATE) * np.minimum(t / 0.002, 1) * np.exp(-t / length)


def low_end(x, sub):
    high, low, fall, length, much = sub
    return x / level(x) + thump(len(x) / RATE, high, low, fall, length)[: len(x)] * db(much) * 1.4


def quieten(x, much):
    """Takes down what is steady in `x`, the hiss and hum of its tape, by up to `much` dB."""
    n, h = 1024, 256
    w = np.hanning(n + 1)[:-1]
    y = np.pad(x, (n, n + h))
    f = np.array([np.fft.rfft(y[i : i + n] * w) for i in range(0, len(y) - n, h)])
    power = np.abs(f) ** 2
    floor = np.percentile(power[4:-4] if len(power) > 12 else power, 12, axis=0) * 2.5
    g = np.maximum(1 - floor / (power + 1e-12), 0) ** 0.5
    for k in range(1, len(g)):
        g[k] = np.maximum(g[k], g[k - 1] * 0.8)
    g = np.maximum(g, db(-much))
    out = np.zeros(len(y))
    for i, s in enumerate(f * g):
        out[i * h : i * h + n] += np.fft.irfft(s, n) * w
    return out[n : n + len(x)] / 1.5


def level(x, win=0.05):
    """The loudest 50 ms, as an effective value."""
    n = min(len(x), int(win * RATE))
    total = np.cumsum(np.pad(x**2, (1, 0)))
    return np.sqrt((total[n:] - total[:-n]).max() / n + 1e-12)


def master(x, how):
    """One take, as every take of its kind: filtered, driven, faded and as loud as the rest."""
    if "clean" in how:
        x = quieten(x, how["clean"])
    x = filtered(x, "highpass", how.get("above", 28))
    if "below" in how:
        x = filtered(x, "lowpass", how["below"])
    if "bass" in how:
        x = x + filtered(x, "lowpass", 140) * (db(how["bass"]) - 1)
    if "bright" in how:
        x = x + filtered(x, "highpass", 2500) * (db(how["bright"]) - 1)
    if "tail" in how:
        # Quiet by the end whatever goes on in the recording: `tail` seconds to a third.
        t = np.arange(len(x)) / RATE
        x = x * np.exp(-np.maximum(t - how.get("hold", 0.1), 0) / how["tail"])
    # (In a burst every round has had its own.)
    if "sub" in how and "rounds" not in how:
        x = low_end(x, how["sub"])
    # Driven into a soft ceiling: gunfire is dense, not just high.
    x = x / level(x) * 0.5 * db(how.get("drive", 0))
    x = np.tanh(x)
    n = int(how.get("in", 0.002) * RATE)
    x[:n] *= np.linspace(0, 1, n)
    n = min(len(x), int(how.get("out", 0.25 * len(x) / RATE) * RATE))
    x[-n:] *= np.linspace(1, 0, n) ** 1.5
    x = x * min(db(how.get("loud", -9)) / level(x), 0.93 / np.abs(x).max())
    return x


def takes(work, names, how):
    """The takes `how` describes: each entry of `takes` a recording and where in it, with
    whatever is `under` all of them laid below."""
    secs = how["secs"]
    source = lambda name: load(path(work, names[name]))
    for k, (name, at, *pitch) in enumerate(how["takes"]):
        pitch = pitch[0] if pitch else how.get("pitch", 1.0)
        if "loop" in how:
            yield loop(source(name), at, secs, pitch, how)
            continue
        x = cut(source(name), at, secs, pitch, how.get("snap", True))
        x = x / level(x)
        # Rounds of one burst: the same shot again, never quite alike or on the beat.
        if "rounds" in how:
            count, gap = how["rounds"]
            rng = np.random.default_rng(k + 1)
            if "sub" in how:
                x = low_end(x, how["sub"])
            one, x = x, np.zeros(len(x))
            for r in range(count):
                s = int(max(0, r * gap + rng.normal(0, gap * 0.05)) * RATE)
                p = 1 + rng.normal(0, 0.025)
                shot = np.interp(np.arange(len(one)) * p, np.arange(len(one)), one, right=0)
                # The next round cuts into the last one's echo.
                fade = np.exp(-np.arange(len(shot)) / RATE / (gap * (2.2 if r < count - 1 else 5)))
                x[s:] += (shot * fade)[: len(x) - s] * db(rng.normal(0, 0.8))
        for u, layer in enumerate(how.get("under", [])):
            # Each layer a list too: another place in turn for each take.
            name, at, much, *rest = layer[(k + u) % len(layer)]
            pitch, late = (rest + [1.0, 0.0][len(rest) :])[:2]
            y = cut(source(name), at, secs, pitch)
            s = int(late * RATE)
            x = x + np.pad(y, (s, 0))[: len(x)] / level(y) * db(much)
        yield master(x, how)


def loop(x, at, secs, pitch, how):
    """`secs` that run on into their own start: what follows them is faded in over it."""
    over = how["loop"]
    x = cut(x, at, secs + over, pitch, snap=False)
    if "clean" in how:
        x = quieten(x, how["clean"])
    x = filtered(np.concatenate([x[: RATE // 2][::-1], x]), "highpass", how.get("above", 30))
    if "below" in how:
        x = filtered(x, "lowpass", how["below"])
    if "bass" in how:
        x = x + filtered(x, "lowpass", 140) * (db(how["bass"]) - 1)
    x = x[RATE // 2 :]
    # Even in level: a machine coming nearer would jump back at each repeat.
    if how.get("even"):
        n = int(how["even"] * RATE)
        e = np.sqrt(np.maximum(fftconvolve(np.pad(x**2, n, "reflect"), np.hanning(2 * n) / n, "same")[n:-n], 0))
        x = x / (e + e.max() * 0.05)
    n, m = int(secs * RATE), int(over * RATE)
    w = np.linspace(0, 1, m)
    y = x[:n].copy()
    y[:m] = y[:m] * np.sqrt(w) + x[n : n + m] * np.sqrt(1 - w)
    y = np.tanh(y / np.sqrt((y**2).mean()) * db(how.get("loud", -14)) * 1.1)
    return y * min(1, 0.9 / np.abs(y).max())


def vorbis(x):
    """The samples' Vorbis packets: the headers, and the audio."""
    cmd = f"ffmpeg -v error -f f32le -ar {RATE} -ac 1 -i - -map_metadata -1 -fflags +bitexact -flags:a +bitexact -c:a libvorbis -q:a {QUALITY} -f ogg -"
    ogg = subprocess.run(cmd.split(), input=x.astype("<f4").tobytes(), capture_output=True, check=True).stdout
    packets, part, at = [], b"", 0
    while at < len(ogg):
        assert ogg[at : at + 4] == b"OggS"
        n = ogg[at + 26]
        sizes, at = ogg[at + 27 : at + 27 + n], at + 27 + n
        for size in sizes:
            part += ogg[at : at + size]
            at += size
            if size < 255:
                packets.append(part)
                part = b""
    return packets[:3], packets[3:]


def kind(job):
    work, names, key, how = job
    return [(key, x) for x in takes(work, names, how)]


def pack(work, listen):
    names, said = recordings()
    with ProcessPoolExecutor(6) as pool:
        kinds = pool.map(kind, [(work, names, key, how) for key, how in said.items()])
        made = [take for takes in kinds for take in takes]
    unused = set(names) - set(re.findall(r'\["([\w.-]+)"', (SOUND / "sounds.toml").read_text()))
    assert not unused, f"listed but not used: {unused}"
    if listen:
        listen.mkdir(parents=True, exist_ok=True)
        count = {}
        for key, x in made:
            count[key] = count.get(key, 0) + 1
            sf.write(listen / f"{key}-{count[key]}.wav", x, RATE)
    with ThreadPoolExecutor(8) as pool:
        coded = list(pool.map(lambda m: vorbis(m[1]), made))
    heads = coded[0][0]
    assert all(h == heads for h, _ in coded), "the takes don't share their headers"
    # As lines.pack (`make-voices.py`).
    out = b"G2VOICE1" + struct.pack("<I", RATE)
    out += b"".join(struct.pack("<I", len(h)) + h for h in heads) + struct.pack("<I", len(made))
    for (key, x), (_, packets) in zip(made, coded):
        out += struct.pack("<B", len(key)) + key.encode() + struct.pack("<IH", len(x), len(packets))
        out += b"".join(struct.pack("<H", len(p)) for p in packets)
    out += b"".join(p for _, packets in coded for p in packets)
    (SOUND / "effects.pack").write_bytes(out)
    secs = sum(len(x) for _, x in made) / RATE
    print(f"{len(said)} kinds, {len(made)} takes, {secs:.0f} s, {len(out) / 1e6:.2f} MB")


def main():
    a = argparse.ArgumentParser(description="Cuts and packs the game's effects.")
    a.add_argument("do", choices=["fetch", "pack"])
    a.add_argument("work", type=Path)
    a.add_argument("--listen", type=Path)
    args = a.parse_args()
    if args.do == "fetch":
        fetch(args.work)
    else:
        pack(args.work, args.listen)


if __name__ == "__main__":
    main()
