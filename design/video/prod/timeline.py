"""Builds film/src/timeline.rs and prod/timeline.json from the full narration timestamps.
A paragraph re-recorded on its own (prod/voice-p<N>/, made with --previous-text/--next-text) replaces
that paragraph of the full take; its gain is matched to the paragraph it replaces.
Paragraphs are cut at the pauses between them and placed with breaths (GAPS). The music is shifted
so its big hit (MUSIC_HIT, after the silence in the Eleven track) lands just after paragraph 4.
Usage: timeline.py [SCENES]   (number of paragraphs in this draft, default 8)"""
import glob, json, sys
from pathlib import Path

P = Path(__file__).resolve().parent
SCENES = int(sys.argv[1]) if len(sys.argv) > 1 else 8
def load(pat):
    f = sorted(glob.glob(str(P / pat)))[-1]
    a = json.load(open(f))["alignment"]
    return f, "".join(a["characters"]), a["character_start_times_seconds"], a["character_end_times_seconds"]


f, txt, st, en = load("voice-full/*.timestamps.json")
fc, txt_c, st_c, en_c = load("voice-close/*.timestamps.json")

LEAD = 1.0
GAPS = [0.8, 0.7, 0.7, 1.9, 0.9, 0.9, 2.01]  # after paragraph 1..7 (the 4th holds the music hit)
TAIL = 2.0
MUSIC_HIT = 82.8      # seconds in the Eleven track where the reveal hit starts
HIT_AFTER_P4 = 0.5    # the hit lands this long after paragraph 4 ends

paras, pos = [], 0
ALL = txt.split("\n\n")
OLD8 = txt.index(ALL[7].strip()[:20])  # start of the old closing paragraph in the full take (not used)
for p in ALL[:7]:
    p = p.strip()
    s = txt.index(p, pos); e = s + len(p) - 1; pos = e + 1
    paras.append((s, e))

# The ElevenLabs timestamps can be off by a few hundred ms at paragraph ends, so every cut goes in
# the real silence of the audio: the quietest run of 10 ms frames near the pause between paragraphs.
import array, re, subprocess
SR = 16000
FR = SR // 100


def frames(mp3):
    pcm = array.array("h", subprocess.run(["ffmpeg", "-v", "error", "-i", mp3, "-ac", "1", "-ar", str(SR), "-f", "s16le", "-"],
                                          capture_output=True, check=True).stdout)
    return [(sum(x * x for x in pcm[k:k + FR]) / FR) ** 0.5 for k in range(0, len(pcm) - FR, FR)]


def lufs(mp3, a, b):
    r = subprocess.run(["ffmpeg", "-v", "info", "-ss", str(a), "-to", str(b), "-i", mp3, "-af", "ebur128=framelog=quiet", "-f", "null", "-"],
                       capture_output=True, text=True).stderr
    return float(re.findall(r"I:\s+(-?[\d.]+) LUFS", r)[-1])


rms = frames(f.replace(".timestamps.json", ".mp3"))


def silence_cut(lo, hi, rms=rms):
    """Middle of the longest quiet run (frames < 1% of full scale) in [lo, hi] seconds."""
    a, b = max(0, int(lo * 100)), min(len(rms), int(hi * 100))
    best, run, start = (0, (lo + hi) / 2), 0, a
    for k in range(a, b):
        if rms[k] < 330:
            if run == 0:
                start = k
            run += 1
            if run > best[0]:
                best = (run, (start + k + 1) / 2 / 100)
        else:
            run = 0
    return best[1]


cuts = []
for i, (s, e) in enumerate(paras):
    nxt = st[paras[i + 1][0]] if i + 1 < len(paras) else st[OLD8]
    cuts.append(silence_cut(en[e] - 0.6, nxt + 0.1))

segs, t = [], LEAD
for i, (s, e) in enumerate(paras):
    a0 = max(0.0, st[s] - 0.06) if i == 0 else cuts[i - 1]
    a1 = cuts[i]
    sg = {"voice": f.replace(".timestamps.json", ".mp3"), "src_start": round(a0, 3), "src_end": round(a1, 3), "at": round(t, 3),
          "end_voice": en[e], "txt": (txt, st, s, e)}
    if glob.glob(str(P / f"voice-p{i + 1}/*.timestamps.json")):
        fo, txt_o, st_o, en_o = load(f"voice-p{i + 1}/*.timestamps.json")
        mo = fo.replace(".timestamps.json", ".mp3")
        so, eo = 0, len(txt_o.rstrip()) - 1
        b0 = max(0.0, st_o[so] - 0.12)
        b1 = silence_cut(en_o[eo] - 0.6, en_o[eo] + 0.8, frames(mo))
        gain = round(lufs(sg["voice"], a0, a1) - lufs(mo, b0, b1), 2)
        sg = {"voice": mo, "src_start": round(b0, 3), "src_end": round(b1, 3), "at": round(t, 3), "end_voice": en_o[eo],
              "gain_db": gain, "txt": (txt_o, st_o, so, eo)}
    segs.append(sg)
    t += (sg["src_end"] - sg["src_start"]) + GAPS[i]
segs.append({"voice": fc.replace(".timestamps.json", ".mp3"), "src_start": 0.0, "src_end": round(en_c[-1] + 0.3, 3), "at": round(t, 3),
             "end_voice": en_c[-1], "close": True, "txt": (txt_c, st_c, 0, len(txt_c) - 1)})


def at(k):
    """Video time of the first occurrence of k, in paragraph order."""
    for sg in segs:
        tx, ss, s, e = sg["txt"]
        i = tx.find(k, s, e + 1)
        if i >= 0:
            return round(sg["at"] + ss[i] - sg["src_start"], 2)
    raise KeyError(k)


MARKS = {
    # scene 1
    "OKAY": "Okay", "ASK": "Ask any AI", "REACT": "React", "HTML": "one big HTML", "FAST": "the fast one",
    # scene 2
    "S2": "I've built", "BUGS": "this one bugs", "SHIP": "We ship", "FRAMEWORK": "whole framework", "RUNTIME": "A runtime",
    "VDOM": "virtual DOM", "HYDRATION": "hydration", "TENS": "Tens of", "BUTTON": "for a button", "PHONE": "On a cheap",
    "WAITING": "Waiting",
    # scene 3
    "S3": "And look", "ASTRO": "Astro sends", "UNTIL": "until you need", "ISLAND": "React walks", "SVELTE": "SvelteKit",
    "SV_RT": "every page boots", "NOCLICK": "nothing to click", "PICK": "always picking", "LIGHT": "Light, or", "REACTIVE": "reactive.", "BOTH": "Why not both",
    # scene 4
    "S4": "Plain HTML, CSS", "FASTEST": "fastest thing", "NOSCALE": "doesn't scale", "NOCOMP": "No components",
    "DRIFT": "slowly drifts", "NOSTATE": "No state", "WIRE": "wire every", "NOBUILD": "No build", "DRAGS": "drags everything",
    "AGENT": "when an agent", "DIFFERENT": "little different",
    # scene 5
    "PRAGMA": "So I built pragma", "SCALES": "that scales", "COMPONENT": "A component is", "LET": "A let is",
    "FUNC": "a function is", "UPDATES": "updates itself", "SHIPS": "Every page ships", "STARTER": "A page with a counter",
    "KB": "About five", "CONTENT": "only shows content", "SERVER": "rendered on the server", "ZERO": "Zero.", "READY": "shows up ready", "PAINT": "very first paint",
    # scene 6
    "BINARY": "one binary", "RUST": "written in Rust", "COMPILES": "It compiles", "CHECKS": "checks, serves", "SERVES": "serves and",
    "BUNDLES": "and bundles", "NOVITE": "No Vite", "NOESBUILD": "No esbuild", "NOCONFIG": "No config", "INSTALL": "You install it",
    "LINTER": "linter built in", "READS": "reads your", "UNKNOWN": "Unknown class", "UNCLOSED": "Unclosed tag",
    "NOLABEL": "with no label", "NOPE": "Nope", "WONT": "won't build",
    # scene 7
    "PROUD": "proudest", "AGENTS": "made for agents", "AGENTSMD": "AGENTS.md", "DOCS": "full docs", "ONEWAY": "One clear way",
    "SLIPS": "agent slips", "FILE": "the file", "LINE": "the line", "RULE": "the rule", "FIX": "and the fix",
    "FIXES": "It fixes it", "AGAIN": "checks again", "DONE": "done.", "SUGGEST": "aren't a suggestion", "INBIN": "in the binary",
    "ANY": "any agent ships", "ACCESS": "fast and accessible",
    # scene 8
    "THATS": "That's pragma", "SPEED": "The speed of", "EVERYTHING": "everything you need", "TRY": "Give it a try",
    "ASKAGENT": "Ask your agent", "DEPLOY": "deploy it", "FEEL": "feel the difference", "FIRSTLOAD": "very first load",
}
p4_end = segs[3]["at"] + segs[3]["src_end"] - segs[3]["src_start"] - 0.25  # the real end of paragraph 4 (cut sits mid-silence)
hit = round(at("So I built pragma") - 1.45, 2)  # music opens ~1.5 s before "So I built pragma"
music_offset = round(MUSIC_HIT - hit, 3)
last = segs[SCENES - 1]
final = round(last["at"] + last["end_voice"] - last["src_start"] + 2.2, 2)   # the logo lands, with the music's last hit
MUSIC_END_HIT = 195.35
dur = round(final + 5.0, 2) if SCENES == 8 else round(last["at"] + last["end_voice"] - last["src_start"] + TAIL, 2)
para_v = [round(sg["at"], 2) for sg in segs]

rs = ["//! Generated by prod/timeline.py from the narration timestamps. Do not edit.",
      f"pub const DURATION: f32 = {dur};", f"pub const HIT: f32 = {hit};", f"pub const FINAL: f32 = {final};",
      f"pub const PARA: [f32; {len(para_v)}] = {para_v};".replace("'", "")]
rs += [f"pub const {k}: f32 = {at(v)};" for k, v in MARKS.items()]
(P.parent / "film/src/timeline.rs").write_text("\n".join(rs) + "\n")
segs = [s for s in segs[:SCENES]]
for s in segs:
    s.pop("end_voice"); s.pop("close", None); s.pop("txt")
json.dump({"duration": dur, "music_offset": music_offset, "final": final, "music_end_hit": MUSIC_END_HIT,
           "segments": segs}, open(P / "timeline.json", "w"), indent=1)
print("\n".join(rs[:4]), f"\nmusic_offset {music_offset}")
