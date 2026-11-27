# Framecut

Framecut is a Linux-first desktop video editor scaffold built with Tauri 2, React, TypeScript, and FFmpeg. The initial workflow supports importing local videos, previewing them, arranging and splitting clip segments, setting trim in/out points, applying preview-only looks and title text, and exporting a selected trimmed segment to MP4.

> This is an early scaffold, not CapCut feature parity. Multi-track compositing, transitions, rendered text/effects, audio mixing, undo/redo, and export progress are follow-up work. Preview title and looks are not baked into export yet.

## Requirements (Ubuntu/Debian)

```bash
sudo apt update
sudo apt install -y build-essential curl wget file libssl-dev libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev patchelf ffmpeg
```

Install Node.js LTS, then run:

```bash
npm install
npm run tauri dev
```

Verify `ffmpeg` and `ffprobe` are on `PATH`. Build Linux packages with `npm run tauri build`; outputs are under `src-tauri/target/release/bundle/`.

## Current workflow

1. Import local video files. Imported clips are placed on the timeline.
2. Preview and select clips; edit trim in/out values in Properties.
3. Split at the playhead, add preview-only title text or select a preview look.
4. Export the selected segment to MP4 with FFmpeg (H.264/AAC).

FFmpeg is invoked using argument-safe process APIs, not shell interpolation. The export currently handles one selected source segment at a time.
