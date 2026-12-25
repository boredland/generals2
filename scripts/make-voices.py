#!/usr/bin/env python3
"""Speaks crates/g2-client/voice/lines.toml with Kokoro, an open text-to-speech model, and
packs the lines into crates/g2-client/voice/lines.pack, which the game plays (voice.rs).

The game doesn't need this: it is run when a line changes, and the pack is kept in the
repository. The model (Apache-2.0) and its voices are not. Setup, in a folder of its own:

  uv venv && uv pip install kokoro-onnx numpy scipy     # and faster-whisper for --check
  curl -LO https://github.com/thewh1teagle/kokoro-onnx/releases/download/model-files-v1.0/kokoro-v1.0.onnx
  curl -LO https://github.com/thewh1teagle/kokoro-onnx/releases/download/model-files-v1.0/voices-v1.0.bin

Usage: make-voices.py MODEL_DIR WORK_DIR [--check] [--only TEXT]
  WORK_DIR keeps each spoken line, so only changed ones are spoken again.
  --check  has a speech recogniser write down every line and lists those it misheard.
  --only   just the speakers whose name contains TEXT, as WAVs in WORK_DIR; no pack.

The pack: "G2VOICE1"; u32 rate; the three Vorbis headers, the same for all lines (u32 size,
bytes); u32 count; per line: u8 length and bytes of its key ("EU Fighter/move"), u32 frames,
u16 packets, a u16 size for each; then every line's packets, in the same order. All little-endian.
"""
import difflib, hashlib, re, struct, subprocess, sys, tomllib
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from pathlib import Path

import numpy as np
from scipy.signal import butter, sosfilt, sosfiltfilt

ROOT = Path(__file__).resolve().parent.parent
VOICE = ROOT / "crates/g2-client/voice"
RATE = 24000  # Kokoro's own.
ROLES = ["create", "select", "move", "attack"]
QUALITY = "1"
KOKORO = LISTENER = None


def speakers(only=None):
    lines = tomllib.loads((VOICE / "lines.toml").read_text())
    for side, a in lines["announcer"].items():
        for kind, text in a.items():
            if kind not in ("voice", "sound", "speed"):
                yield f"{side}/{kind}", text, a
    for unit, u in lines["unit"].items():
        for role in ROLES:
            for text in u[role]:
                yield f"{unit}/{role}", text, u


def raw_file(work, text, who):
    name = hashlib.sha256(f"{text}|{who['voice']}|{who.get('speed', 1.1)}".encode()).hexdigest()[:20]
    return work / f"{name}.npy"


def speak_share(share):
    model, work, todo = share
    todo = [(text, who) for _, text, who in todo if not raw_file(work, text, who).exists()]
    if not todo:
        return
    global KOKORO
    if KOKORO is None:
        import onnxruntime
        from kokoro_onnx import Kokoro

        o = onnxruntime.SessionOptions()
        o.intra_op_num_threads = 2
        session = onnxruntime.InferenceSession(str(model / "kokoro-v1.0.onnx"), o, ["CPUExecutionProvider"])
        KOKORO = Kokoro.from_session(session, str(model / "voices-v1.0.bin"))
    for text, who in todo:
        np.save(raw_file(work, text, who), speak(KOKORO, text, who))


def speak(kokoro, text, who):
    voice = sum(kokoro.get_voice_style(v) for v in who["voice"].split("+")) / len(who["voice"].split("+"))
    lang = "en-us" if who["voice"].startswith("a") else "en-gb"
    samples, rate = kokoro.create(text, voice=voice.astype(np.float32), speed=who.get("speed", 1.1), lang=lang)
    assert rate == RATE
    return samples


def trim(x):
    """The line without the silence round it."""
    level = np.convolve(np.abs(x), np.ones(240) / 240, "same")
    loud = np.flatnonzero(level > 0.012 * level.max() + 0.002)
    return x[max(0, loud[0] - 480) : loud[-1] + 1200]


def loudness(x):
    """The level of its louder half: pauses don't count."""
    blocks = np.sqrt(np.mean(x[: len(x) // 480 * 480].reshape(-1, 480) ** 2, axis=1))
    return np.mean(np.sort(blocks)[len(blocks) // 2 :])


def band(x, low, high, order=4):
    return sosfiltfilt(butter(order, [low, high], "band", fs=RATE, output="sos"), x)


def dress(x, sound, seed):
    """What the voice comes through, at the same loudness for all, starting and ending silent."""
    noise = np.random.default_rng(seed)
    x = trim(x)
    x = x * 0.2 / max(loudness(x), 1e-6)
    if sound == "radio":
        x = band(x, 320, 3600)
        x = np.tanh(2.2 * x / loudness(x) * 0.25) * 0.35
        head, tail = 0.05, 0.09  # The key goes down, and up again with a tick of static.
        x = np.concatenate([np.zeros(int(head * RATE)), x, np.zeros(int(tail * RATE))])
        hiss = band(noise.standard_normal(len(x)), 500, 3400)
        gate = np.full(len(x), 0.006)
        gate[: int(0.03 * RATE)] = 0.05
        gate[-int(0.05 * RATE) :] = 0.06
        x = x + hiss * gate
    elif sound == "field":
        x = sosfilt(butter(2, 140, "high", fs=RATE, output="sos"), x)
        # Open ground: one faint, late echo.
        echo = np.zeros(len(x) + int(0.16 * RATE))
        echo[int(0.09 * RATE) : int(0.09 * RATE) + len(x)] = 0.13 * x
        echo[: len(x)] += x
        x = band(echo, 60, 9000, 2)
    else:
        x = sosfilt(butter(2, 100, "high", fs=RATE, output="sos"), x)
        for late, much in ((0.023, 0.12), (0.041, 0.08)):
            k = int(late * RATE)
            x[k:] += much * x[:-k].copy()
    x = x * 0.16 / loudness(x)
    x = np.where(np.abs(x) > 0.5, np.sign(x) * (0.5 + 0.22 * np.tanh((np.abs(x) - 0.5) / 0.22)), x)
    n = int(0.008 * RATE)
    x[:n] *= np.linspace(0, 1, n)
    x[-n:] *= np.linspace(1, 0, n)
    return x.astype(np.float32)


def vorbis(x):
    """The samples' Vorbis packets: the headers, and the audio. Turned down where decoding overshoots."""
    cmd = f"ffmpeg -v error -f f32le -ar {RATE} -ac 1 -i - -map_metadata -1 -fflags +bitexact -flags:a +bitexact -c:a libvorbis -q:a {QUALITY} -f ogg -"
    ogg = subprocess.run(cmd.split(), input=x.astype("<f4").tobytes(), capture_output=True, check=True).stdout
    back = subprocess.run("ffmpeg -v error -i - -f f32le -".split(), input=ogg, capture_output=True, check=True).stdout
    peak = np.abs(np.frombuffer(back, "<f4")).max()
    if peak > 0.95:
        return vorbis(x * 0.9 / peak)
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


def words(text):
    return re.sub(r"[^a-z ]", "", text.lower().replace("-", " ")).split()


def hear(chunk):
    """What a listener makes of some lines said one after another, a second apart."""
    global LISTENER
    if LISTENER is None:
        from faster_whisper import WhisperModel

        LISTENER = WhisperModel("small.en", device="cpu", compute_type="int8", cpu_threads=3)
    x = np.concatenate([np.pad(x, (0, RATE)) for _, _, x in chunk])
    x16 = np.interp(np.arange(0, len(x), RATE / 16000), np.arange(len(x)), x).astype(np.float32)
    heard = LISTENER.transcribe(x16, beam_size=2, language="en", temperature=0.0, condition_on_previous_text=False)[0]
    heard = words(" ".join(s.text for s in heard))
    said = [(i, w) for i, (_, text, _) in enumerate(chunk) for w in words(text)]
    wrong = []
    right = [0] * len(chunk)
    near = [[] for _ in chunk]
    for op, a, b, c, d in difflib.SequenceMatcher(None, [w for _, w in said], heard, autojunk=False).get_opcodes():
        for k in range(a, b):
            i, w = said[k]
            other = "".join(heard[c:d]) if op != "equal" else w
            near[i] += heard[c:d] if op != "equal" else [w]
            right[i] += len(w) * (difflib.SequenceMatcher(None, w, other).ratio() if other else 0)
    for i, (key, text, _) in enumerate(chunk):
        share = right[i] / max(1, len("".join(words(text))))
        if share < 0.75:
            wrong.append(f"{share:.2f} {key}: {text!r} heard as {' '.join(near[i])!r}")
    return wrong


def check(spoken):
    chunks = [spoken[i : i + 12] for i in range(0, len(spoken), 12)]
    with ProcessPoolExecutor(4) as pool:
        wrong = []
        for some in pool.map(hear, chunks):
            wrong += some
            print("\n".join(some), end="\n" if some else ".", flush=True)
    print(f"\n{len(wrong)} of {len(spoken)} misheard")


def main():
    args = sys.argv[1:]
    only = args.pop(args.index("--only") + 1) if "--only" in args else None
    model, work = (Path(a) for a in [a for a in args if not a.startswith("--")])
    work.mkdir(parents=True, exist_ok=True)
    todo = [t for t in speakers() if only is None or only.lower() in t[0].lower()]
    # Many small shares: the model gains little from more than two threads.
    shares = [(model, work, todo[i::48]) for i in range(48)]
    with ProcessPoolExecutor(6) as pool:
        list(pool.map(speak_share, shares))
    raws = [np.load(raw_file(work, text, who)) for _, text, who in todo]
    spoken = [
        (key, text, dress(x, who["sound"], int(hashlib.sha256(f"{key}{text}".encode()).hexdigest()[:8], 16)))
        for (key, text, who), x in zip(todo, raws)
    ]
    if "--check" in args:
        check(spoken)
    if only is not None:
        import wave

        for i, (key, _, x) in enumerate(spoken):
            with wave.open(str(work / f"{key.replace('/', '-')}-{i}.wav"), "wb") as w:
                w.setnchannels(1), w.setsampwidth(2), w.setframerate(RATE)
                w.writeframes((x * 32767).astype("<i2").tobytes())
        return
    with ThreadPoolExecutor(8) as pool:
        coded = list(pool.map(lambda s: vorbis(s[2]), spoken))
    heads = coded[0][0]
    assert all(h == heads for h, _ in coded), "the lines don't share their headers"
    out = b"G2VOICE1" + struct.pack("<I", RATE)
    out += b"".join(struct.pack("<I", len(h)) + h for h in heads) + struct.pack("<I", len(spoken))
    for (key, _, x), (_, packets) in zip(spoken, coded):
        out += struct.pack("<B", len(key)) + key.encode() + struct.pack("<IH", len(x), len(packets))
        out += b"".join(struct.pack("<H", len(p)) for p in packets)
    out += b"".join(p for _, packets in coded for p in packets)
    (VOICE / "lines.pack").write_bytes(out)
    print(f"{len(spoken)} lines, {sum(len(x) for *_, x in spoken) / RATE:.0f} s, {len(out) / 1e6:.2f} MB")


main()
