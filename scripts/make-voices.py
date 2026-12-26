#!/usr/bin/env python3
"""Speaks crates/g2-client/voice/lines.toml with two open text-to-speech models and packs the
lines into crates/g2-client/voice/lines.pack, which the game plays (voice.rs).

The game doesn't need this: it is run when a line changes, and the pack is kept in the
repository. The models are not. Each speaker has a clip of its voice in voice/refs/, made by
VoxCPM2 from a description in words, never from a real person; `by` in lines.toml says how a
line is made from it:

  directed   VoxCPM2 speaks in the clip's voice, told how (`how`). For native speakers.
  continued  VoxCPM2 carries on where the clip (whose words are `said`) ends. The clip is in the
             speaker's own language, or in English with the accent, and the accent stays.
  tagged     Chatterbox reads the English as if it were the language `tag`, in the clip's voice.
             The strongest accents.

(Only asking for an accent in words does next to nothing with either model.)

VoxCPM2 is Apache-2.0, Chatterbox MIT; Chatterbox puts an inaudible watermark in its speech.
Both want a GPU with some 10 GB, and an environment of their own:

  uv venv vox  && uv pip install -p vox  voxcpm soundfile scipy
  uv venv chat && uv pip install -p chat chatterbox-tts soundfile scipy "setuptools<80"
  uv venv ears && uv pip install -p ears faster-whisper soundfile scipy    # and resemblyzer

Usage, only for lines the pack doesn't have yet (`--again NAME`: and all of a speaker's):
  vox/bin/python  make-voices.py speak WORK --with voxcpm2     [--again NAME] [--takes 2]
  chat/bin/python make-voices.py speak WORK --with chatterbox  [--again NAME] [--takes 2]
  ears/bin/python make-voices.py pick WORK [--again NAME]   # a recogniser picks the clearest takes
  python make-voices.py pack WORK [--again NAME]            # numpy, scipy, soundfile, ffmpeg
WORK keeps the takes, as WAVs, and the choice, picks.json, to listen to and change by hand: for
each line's mark the take, and the second at which it is cut off.
Speaking again with more --takes adds to those there are.

The pack: "G2VOICE1"; u32 rate; the three Vorbis headers, the same for all lines (u32 size,
bytes); u32 count; per line: u8 length and bytes of its key ("EU Fighter/move"), u32 frames,
u16 packets, a u16 size for each; then every line's packets, in the same order. All little-endian.
voice/spoken.json has a mark for each line of the pack in turn, by which unchanged ones are kept.
"""
import argparse, difflib, hashlib, json, re, struct, subprocess, tomllib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
import soundfile
from scipy.signal import butter, resample_poly, sosfilt, sosfiltfilt

ROOT = Path(__file__).resolve().parent.parent
VOICE = ROOT / "crates/g2-client/voice"
RATE = 24000
ROLES = ["create", "select", "move", "attack"]
ABOUT = ("voice", "by", "tag", "how", "said", "sound")
QUALITY = "1"


def speakers():
    """Every line in the pack's order: its key, its words, its speaker, the speaker's name."""
    lines = tomllib.loads((VOICE / "lines.toml").read_text())
    for side, a in lines["announcer"].items():
        for kind, text in a.items():
            if kind not in ABOUT:
                yield f"{side}/{kind}", text, a, side
    for unit, u in lines["unit"].items():
        for role in ROLES:
            for text in u[role]:
                yield f"{unit}/{role}", text, u, unit


def mark(key, text, who):
    return hashlib.sha256(f"{key}|{text}|{who['sound']}".encode()).hexdigest()[:16]


def missing(again):
    """The lines the pack lacks, by their marks."""
    have = set(json.loads((VOICE / "spoken.json").read_text())) if (VOICE / "spoken.json").exists() else set()
    for key, text, who, name in speakers():
        m = mark(key, text, who)
        if m not in have or name == again:
            yield m, key, text, who, VOICE / "refs" / f"{name.replace(' ', '-')}.ogg"


def takes(work, m, key):
    return sorted(work.glob(f"{re.sub('[ /]', '-', key)}-{m}-*.wav"))


def voxcpm2():
    import torch, voxcpm.model.voxcpm2 as model
    from voxcpm import VoxCPM

    # Half precision gives noise on some cards.
    model.pick_runtime_dtype = lambda *_: "float32"
    v = VoxCPM.from_pretrained("openbmb/VoxCPM2", load_denoiser=False, optimize=False, device="cuda")

    def say(text, who, clip, seed):
        torch.manual_seed(seed)
        if who["by"] == "directed":
            how = {"text": f"({who['how']}){text}", "reference_wav_path": str(clip)}
        else:
            how = {"text": text, "prompt_wav_path": str(clip), "prompt_text": who["said"]}
        return v.generate(cfg_value=2.0, inference_timesteps=10, **how), v.tts_model.sample_rate

    return say


def chatterbox():
    import torch
    from chatterbox.mtl_tts import ChatterboxMultilingualTTS

    v = ChatterboxMultilingualTTS.from_pretrained("cuda")

    def say(text, who, clip, seed):
        v.prepare_conditionals(str(clip), exaggeration=0.5)
        torch.manual_seed(seed)
        return v.generate(text, language_id=who["tag"], cfg_weight=0.5).numpy(), v.sr

    return say


def speak(args):
    todo = [t for t in missing(args.again) if (t[3]["by"] == "tagged") == (args.model == "chatterbox")]
    if not todo:
        return print("nothing to say")
    say = {"voxcpm2": voxcpm2, "chatterbox": chatterbox}[args.model]()
    for m, key, text, who, clip in todo:
        n = len(takes(args.work, m, key))
        for k in range(n + 1, n + args.takes + 1):
            x, rate = say(text, who, clip, 700 + k)
            x = np.asarray(x, np.float32).squeeze()
            assert np.isfinite(x).all() and np.abs(x).max() > 0, f"{key}: no sound"
            soundfile.write(args.work / f"{re.sub('[ /]', '-', key)}-{m}-{k}.wav", x / np.abs(x).max() * 0.8, rate)
            print(f"{key} {k}: {len(x) / rate:.1f} s", flush=True)


def load(path, rate):
    x, have = soundfile.read(path, dtype="float32")
    g = np.gcd(have, rate)
    return resample_poly(x, rate // g, have // g).astype(np.float32)


def stretches(x, gap):
    """Where there is sound, in samples: pieces with at least `gap` seconds of quiet between them."""
    n = RATE // 50
    level = np.sqrt(np.mean(x[: len(x) // n * n].reshape(-1, n) ** 2, axis=1))
    loud = np.flatnonzero(level > 0.04 * level.max())
    pieces = np.split(loud, np.flatnonzero(np.diff(loud) > gap * 50) + 1)
    return [(int(p[0]) * n, int(p[-1] + 1) * n) for p in pieces]


def trim(x, longest=0.5):
    """The line without the silence round it, and no pause in it longer than `longest` seconds."""
    out, fade = [], RATE // 100
    pieces = stretches(x, longest)
    for i, (start, end) in enumerate(pieces):
        side = int(longest / 2 * RATE)
        start = max(0, start - (side if i else 480))
        part = x[start : end + (side if i + 1 < len(pieces) else 1200)].copy()
        if i:
            part[:fade] *= np.linspace(0, 1, fade)
        if i + 1 < len(pieces):
            part[-fade:] *= np.linspace(1, 0, fade)
        out.append(part)
    return np.concatenate(out)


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
    return re.sub(r"[^a-z ]", "", text.lower().replace("-", " ")).replace(" ", "")


def hear(listener, x):
    """What a recogniser makes of a line, and when each word ends."""
    parts = listener.transcribe(x, language="en", beam_size=2, temperature=0.0, word_timestamps=True)[0]
    return [(w.word, w.end) for p in parts for w in p.words]


def clear(text, heard):
    return difflib.SequenceMatcher(None, words(text), words(" ".join(w for w, _ in heard)), autojunk=False).ratio()


def ending(listener, path, text):
    """Where the line is over, in seconds: a model may go on with noises after a pause."""
    x = load(path, RATE)
    pieces = stretches(x, 0.24)
    if len(pieces) == 1:
        return len(x) / RATE
    heard = hear(listener, load(path, 16000))
    best = max(range(1, len(heard) + 1), key=lambda n: (round(clear(text, heard[:n]), 3), n), default=0)
    said = heard[best - 1][1] if best else 0
    keep = [e for i, (s, e) in enumerate(pieces) if i == 0 or s / RATE < said - 0.05]
    # Not if words get lost by it.
    for end in [e for _, e in pieces[:-1] if e >= keep[-1]]:
        cut = resample_poly(np.pad(x[: end + 1200], (0, 4800)), 2, 3).astype(np.float32)
        if clear(text, hear(listener, cut)) >= clear(text, heard) - 0.02:
            return (end + 1200) / RATE
    return len(x) / RATE


def pick(args):
    """For each line the take a recogniser understands best that sounds most like the speaker."""
    from faster_whisper import WhisperModel

    listener = WhisperModel("small", device="cpu", compute_type="int8", cpu_threads=4)
    try:
        from resemblyzer import VoiceEncoder, preprocess_wav

        encoder = VoiceEncoder("cpu", verbose=False)
        voice = lambda path: encoder.embed_utterance(preprocess_wav(path))
    except ImportError:
        voice = None
    file = args.work / "picks.json"
    picks = json.loads(file.read_text()) if file.exists() else {}
    for m, key, text, _, clip in missing(args.again):
        best = None
        for path in takes(args.work, m, key):
            heard = hear(listener, load(path, 16000))
            understood = clear(text, heard)
            like = float(voice(clip) @ voice(path)) if voice else 0
            end = ending(listener, path, text)
            # Much too long or short for its words: it stammers, or swallows some.
            pace = len(trim(load(path, RATE)[: int(end * RATE)])) / RATE / max(1, len(words(text)))
            odd = not 0.035 <= pace <= 0.2 + 0.8 / max(1, len(words(text)))
            score = 2 * min(understood, 0.95) + like - odd
            if best is None or score > best[0]:
                best = score, [path.name, round(end, 2)], understood, heard, odd
        if best is None:
            print(f"{key}: no take of {text!r}")
            continue
        picks[m] = best[1]
        if best[2] < 0.85 or best[4]:
            print(f"listen to {best[1][0]}: {text!r} heard as {''.join(w for w, _ in best[3])!r}", flush=True)
    file.write_text(json.dumps(picks, indent=0))


def packed():
    """The lines of the pack there is: its headers, and each line's length and packets by its mark."""
    if not (VOICE / "spoken.json").exists():
        return None, {}
    data, at = (VOICE / "lines.pack").read_bytes(), 12

    def take(form):
        nonlocal at
        v = struct.unpack_from("<" + form, data, at)
        at += struct.calcsize("<" + form)
        return v

    heads = []
    for _ in range(3):
        (n,) = take("I")
        heads += take(f"{n}s")
    lines = []
    for _ in range(take("I")[0]):
        (n,) = take("B")
        take(f"{n}s")
        frames, n = take("IH")
        lines.append((frames, take(f"{n}H")))
    marks = json.loads((VOICE / "spoken.json").read_text())
    assert len(marks) == len(lines), "spoken.json isn't this pack's"
    return heads, {m: (frames, [take(f"{n}s")[0] for n in sizes]) for m, (frames, sizes) in zip(marks, lines)}


def pack(args):
    heads, old = packed()
    file = args.work / "picks.json"
    picks = json.loads(file.read_text()) if file.exists() else {}

    def line(l):
        key, text, who, speaker = l
        m = mark(key, text, who)
        if m in old and speaker != args.again:
            return key, m, None, *old[m]
        assert m in picks, f"{key}: {text!r} has no take picked"
        name, end = picks[m]
        x = dress(load(args.work / name, RATE)[: int(end * RATE)], who["sound"], int(m[:8], 16))
        h, packets = vorbis(x)
        return key, m, h, len(x), packets

    with ThreadPoolExecutor(8) as pool:
        lines = list(pool.map(line, speakers()))
    new = [h for _, _, h, _, _ in lines if h]
    heads = heads or new[0]
    assert all(h == heads for h in new), "the lines don't share their headers"
    out = b"G2VOICE1" + struct.pack("<I", RATE)
    out += b"".join(struct.pack("<I", len(h)) + h for h in heads) + struct.pack("<I", len(lines))
    for key, _, _, frames, packets in lines:
        out += struct.pack("<B", len(key)) + key.encode() + struct.pack("<IH", frames, len(packets))
        out += b"".join(struct.pack("<H", len(p)) for p in packets)
    out += b"".join(p for *_, packets in lines for p in packets)
    (VOICE / "lines.pack").write_bytes(out)
    (VOICE / "spoken.json").write_text(json.dumps([l[1] for l in lines], indent=0) + "\n")
    secs = sum(l[3] for l in lines) / RATE
    print(f"{len(lines)} lines, {len(new)} of them new, {secs:.0f} s, {len(out) / 1e6:.2f} MB")


def main():
    a = argparse.ArgumentParser(description="Speaks and packs the game's lines.")
    a.add_argument("do", choices=["speak", "pick", "pack"])
    a.add_argument("work", type=Path)
    a.add_argument("--with", dest="model", choices=["voxcpm2", "chatterbox"], default="voxcpm2")
    a.add_argument("--again")
    a.add_argument("--takes", type=int, default=2)
    args = a.parse_args()
    args.work.mkdir(parents=True, exist_ok=True)
    {"speak": speak, "pick": pick, "pack": pack}[args.do](args)


main()
