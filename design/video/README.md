# video

Explainer video for pragma, direction D "The Founder's Pitch". Decisions: `index.html`. Where we stopped and what is open: `STATUS.md`.

## Files

- `roteiro.md`, `options.md`, `options-2.md`: script and the explored directions.
- `prod/narration.txt`: narration. Paragraphs 3 and 5 were re-recorded alone in `prod/voice-p3/` and `prod/voice-p5/`; `timeline.py` puts them in place of the full take and matches their gain. Voice: ElevenLabs `pragma founder` (`IW7e8k2nNbazFK3S37xC`), `eleven_v4`, stability 0.3.
- `music/epic/`: Eleven Music track (`plan.json`) used in the video.
- `film/`: fframes project (`pragma-explainer`). Binary in `/home/leonavas/.cache/cargo-target/fframes/release/pragma-explainer`.
- `out/pragma-explainer-draft.mp4`: current draft.

## Build

```sh
python3 prod/timeline.py                    # film/src/timeline.rs + prod/timeline.json from the narration timestamps
cd film && cargo build --release && /home/leonavas/.cache/cargo-target/fframes/release/pragma-explainer render
cd .. && python3 prod/mix_audio.py film/out.mp4 out/pragma-explainer-draft.mp4
```

## Web files (landing)

`out/web/`: `pragma-explainer.webm` (AV1 + Opus, `-c:v libsvtav1 -preset 4 -crf 40 -g 240 -svtav1-params tune=0 -c:a libopus -b:a 128k`), `pragma-explainer.mp4` (H.264 + AAC, `-preset slow -crf 26 -b:a 128k -movflags +faststart`), the silent preview loop `pragma-explainer-preview.webm|mp4` (81 s to 107 s, `-an`, crf 44 / 29) and the poster (frame at 81 s) at 640, 960, 1280 and 1920 px in `site/public/explainer/pragma-explainer-<w>.jpg`. Upload the four videos to R2 `pragma-media` under `explainer/`; bump `?v=` in `site/routes/_components/explainer/explainer.html` when they change.

## Rules

- The logo is always the real `design/logo/pipe.svg` (bar + chevron above its middle). Never an AI-drawn mark.
- No guessed numbers on screen. Only measured ones: 5.0 kB (counter page) and 0 B (static page), `pragma build --explain` on 0.4.1, 2026-11-30.
- Temporary HTML pages made to review options are deleted after they are used. Only `index.html` stays.
