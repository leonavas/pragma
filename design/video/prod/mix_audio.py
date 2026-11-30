"""Mixes narration (cut per prod/timeline.json), the Eleven Music epic track and SFX, then muxes with
the fframes render. SFX times come from film/src/timeline.rs.
Usage: mix_audio.py RENDER.mp4 OUT.mp4"""
import glob, json, re, subprocess, sys
from pathlib import Path

P = Path(__file__).resolve().parent
video, out = sys.argv[1], sys.argv[2]
tl = json.load(open(P / "timeline.json"))
DUR = tl["duration"]
RS = (P.parent / "film/src/timeline.rs").read_text()
T = {k: float(v) for k, v in re.findall(r"pub const (\w+): f32 = ([\d.]+);", RS)}
for i, v in enumerate(re.search(r"PARA: \[f32; \d+\] = \[(.*?)\]", RS).group(1).split(",")):
    T[f"PARA{i + 1}"] = float(v)
MUSIC = sorted(glob.glob(str(P.parent / "music/epic/eleven/*.mp3")))[0]
OFF = tl.get("music_offset", 0.0)
sfx = lambda n: sorted(glob.glob(str(P / f"sfx/{n}/*.mp3")))[-1]
# (effect, second, volume)
CUES = [
    # scene 1
    ("typing", T["ASK"] - 0.05, 0.30), ("pop", T["ASK"] + 1.55, 0.30), ("whoosh", T["REACT"] - 0.15, 0.28),
    ("whoosh", T["HTML"] - 0.15, 0.28), ("shimmer", T["FAST"], 0.30), ("pop", T["FAST"] + 0.1, 0.25),
    # scene 2
    ("swoosh", T["S2"] - 0.6, 0.22), ("swoosh", T["FRAMEWORK"] - 0.2, 0.30), ("thud", T["FRAMEWORK"] + 0.75, 0.38),
    ("ui", T["RUNTIME"], 0.28), ("ui", T["VDOM"], 0.28), ("ui", T["HYDRATION"], 0.28), ("low", T["TENS"] - 0.4, 0.30),
    ("pop", T["BUTTON"] + 0.05, 0.25), ("tick", T["PHONE"], 0.28),
    # scene 3
    ("swoosh", T["S3"] - 0.6, 0.22), ("pop", T["UNTIL"] + 0.25, 0.25), ("whoosh", T["ISLAND"], 0.28), ("thud", T["ISLAND"] + 0.85, 0.25),
    ("pop", T["SV_RT"], 0.22), ("pop", T["SV_RT"] + 0.25, 0.22), ("whoosh", T["PICK"] - 0.1, 0.22), ("shimmer", T["BOTH"] + 0.4, 0.28),
    # scene 4
    ("swoosh", T["S4"] - 0.6, 0.22), ("shimmer", T["FASTEST"] + 0.1, 0.22), ("whoosh", T["NOSCALE"], 0.28),
    ("ui", T["NOCOMP"] + 0.6, 0.22), ("ui", T["NOCOMP"] + 0.9, 0.22), ("glitch", T["DRIFT"], 0.25), ("ui", T["WIRE"] + 0.3, 0.2),
    ("thud", T["DRAGS"], 0.25), ("glitch", T["AGENT"] + 0.3, 0.28), ("glitch", T["DIFFERENT"], 0.30),
    # scene 5
    ("shimmer", T["HIT"] + 0.1, 0.30), ("typing", T["PRAGMA"] + 0.6, 0.22), ("pop", T["SCALES"], 0.22),
    ("typing", T["COMPONENT"] + 0.2, 0.22), ("pop", T["LET"] + 0.1, 0.25), ("pop", T["FUNC"] + 0.1, 0.25),
    ("ui", T["UPDATES"], 0.25), ("ui", T["UPDATES"] + 0.55, 0.25), ("ui", T["UPDATES"] + 1.1, 0.25),
    ("typing", T["SHIPS"], 0.20), ("shimmer", T["KB"] + 1.2, 0.30), ("whoosh", T["CONTENT"] - 0.2, 0.22), ("thud", T["ZERO"], 0.30), ("shimmer", T["ZERO"] + 0.3, 0.28), ("shimmer", T["PAINT"], 0.28),
    # scene 6
    ("swoosh", T["PARA6"] - 0.6, 0.22), ("whoosh", T["BINARY"] - 0.2, 0.32), ("shimmer", T["BINARY"] + 0.1, 0.30),
    ("pop", T["COMPILES"], 0.25), ("pop", T["CHECKS"], 0.25), ("pop", T["SERVES"], 0.25), ("pop", T["BUNDLES"], 0.25),
    ("glitch", T["NOVITE"] + 0.25, 0.22), ("glitch", T["NOESBUILD"] + 0.25, 0.22), ("glitch", T["NOCONFIG"] + 0.25, 0.22),
    ("typing", T["INSTALL"], 0.22), ("swoosh", T["LINTER"] - 0.4, 0.22), ("low", T["READS"], 0.22),
    ("ui", T["UNKNOWN"], 0.30), ("ui", T["UNCLOSED"], 0.30), ("ui", T["NOLABEL"], 0.30), ("thud", T["NOPE"], 0.40),
    # scene 7
    ("swoosh", T["PARA7"] - 0.6, 0.22), ("shimmer", T["AGENTS"], 0.28), ("whoosh", T["AGENTSMD"] - 0.3, 0.25),
    ("ui", T["DOCS"], 0.22), ("ui", T["DOCS"] + 0.36, 0.22), ("pop", T["ONEWAY"], 0.25), ("typing", T["SLIPS"], 0.22),
    ("ui", T["FILE"], 0.28), ("ui", T["LINE"], 0.28), ("ui", T["RULE"], 0.28), ("ui", T["FIX"], 0.28),
    ("typing", T["FIXES"] + 0.2, 0.22), ("shimmer", T["DONE"], 0.30), ("swoosh", T["INBIN"] - 0.3, 0.25), ("thud", T["INBIN"] + 0.1, 0.38),
    ("pop", T["ANY"], 0.22), ("pop", T["ANY"] + 0.18, 0.22), ("pop", T["ANY"] + 0.36, 0.22), ("shimmer", T["ACCESS"], 0.25),
    # scene 8
    ("shimmer", T["THATS"], 0.30), ("pop", T["SPEED"], 0.22), ("pop", T["EVERYTHING"], 0.22), ("whoosh", T["TRY"] - 0.2, 0.25),
    ("typing", T["ASKAGENT"] + 0.1, 0.25), ("pop", T["ASKAGENT"] + 1.4, 0.28), ("whoosh", T["DEPLOY"], 0.25),
    ("shimmer", T["FEEL"], 0.30), ("pop", T["FIRSTLOAD"], 0.25), ("shimmer", T["FINAL"] + 0.05, 0.32),
]
CUES = [c for c in CUES if c[1] < DUR - 0.3]

voices = sorted({sg["voice"] for sg in tl["segments"]})
inputs = ["-i", MUSIC, "-i", MUSIC]
for vf in voices:
    inputs += ["-i", vf]
f, vo = [], []
for i, s in enumerate(tl["segments"]):
    vi = 2 + voices.index(s["voice"])
    f.append(f"[{vi}:a]atrim={s['src_start']}:{s['src_end']},asetpts=PTS-STARTPTS,aresample=48000,aformat=channel_layouts=stereo,"
             f"afade=t=out:st={s['src_end'] - s['src_start'] - 0.05:.3f}:d=0.05,volume={s.get('gain_db', 0)}dB,adelay={int(s['at'] * 1000)}:all=1[v{i}]")
    vo.append(f"[v{i}]")
f.append(f"{''.join(vo)}amix=inputs={len(vo)}:normalize=0,apad=whole_dur={DUR},asplit=2[vo][sc]")
# music: the track shifted by OFF, faded out just before the final logo; then the track's last hit
# (MUSIC_END_HIT) placed on FINAL, with its piano tail to the end
FIN, END_HIT = tl["final"], tl["music_end_hit"]
A_END = FIN - 0.35
f.append(f"[0:a]aresample=48000,aformat=channel_layouts=stereo,atrim={OFF}:{OFF + A_END},asetpts=PTS-STARTPTS,"
         f"afade=t=in:d=1.0,afade=t=out:st={A_END - 1.3:.2f}:d=1.3,volume=0.55[ma]")
B_START = END_HIT - 0.4
f.append(f"[1:a]aresample=48000,aformat=channel_layouts=stereo,atrim={B_START}:{B_START + DUR - FIN + 0.4},asetpts=PTS-STARTPTS,"
         f"afade=t=out:st={DUR - FIN - 0.6:.2f}:d=1.0,adelay={int((FIN - 0.4) * 1000)}:all=1,volume=0.6[mb]")
f.append(f"[ma][mb]amix=inputs=2:normalize=0,apad=whole_dur={DUR},atrim=0:{DUR}[mus]")
f.append("[mus][sc]sidechaincompress=threshold=0.03:ratio=4:attack=25:release=500[duck]")
mix = "[vo][duck]"
base = 2 + len(voices)
for j, (name, at, vol) in enumerate(CUES):
    n = j + base
    inputs += ["-i", sfx(name)]
    fade = f",atrim=0:{T['S3'] - at:.2f},afade=t=out:st={T['S3'] - at - 1.0:.2f}:d=1.0" if name == "tick" else ""
    f.append(f"[{n}:a]aresample=48000,aformat=channel_layouts=stereo{fade},adelay={int(at * 1000)}:all=1,volume={vol}[s{n}]")
    mix += f"[s{n}]"
f.append(f"{mix}amix=inputs={len(CUES) + 2}:normalize=0,atrim=0:{DUR},loudnorm=I=-14:TP=-1.5:LRA=11,aresample=48000[out]")
wav = P / "mix.wav"
subprocess.run(["ffmpeg", "-v", "error", "-y", *inputs, "-filter_complex", ";".join(f), "-map", "[out]", "-c:a", "pcm_s16le", str(wav)], check=True)
subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", video, "-i", str(wav), "-map", "0:v", "-map", "1:a", "-c:v", "copy",
                "-c:a", "aac", "-b:a", "256k", "-shortest", "-movflags", "+faststart", out], check=True)
print("ok", out)
