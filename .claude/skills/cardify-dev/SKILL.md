---
name: cardify-dev
description: Build, fix and ship Cardify, the Rust and egui music player for memory cards in this repository. Use for any change to its interface, themes, liquid glass, icons, menus and title bar, music video playback, the visualizers, the bundled LGPL FFmpeg, the install and build scripts, the installers or the release workflow. Covers where each part lives, the rules that keep cards and settings compatible, and how to verify a change on Linux, Windows and macOS.
---

# cardify-dev

## Where things live

| Part | File | Read in HASHOUT_LOG |
| --- | --- | --- |
| Library, pages, panels, playback, the update loop | `src/main.rs` | src/main.rs |
| Themes, palettes, glass, backgrounds, fonts, icons, shared widgets | `src/ui.rs` | src/ui.rs |
| Menus, title bar, window buttons, resize edges, About | `src/chrome.rs` | src/chrome.rs |
| Music video window | `src/video.rs` | src/video.rs |
| Visualizers, sound tap, FFT | `src/visualizer.rs`, `assets/visualizers` | src/visualizer.rs |
| LGPL FFmpeg | `ffmpeg/source.env`, `ffmpeg/build.sh` | ffmpeg/build.sh |
| Installers | `build_app`, `build_app.bat`, `[package.metadata.packager]` in `Cargo.toml` | build_app |
| Release | `.github/workflows/release.yml`, `.github/RELEASE_NOTES.md` | release.yml |

## How to make a change

1. Read `src/HASHOUT_LOG.md` for the part, then the code region.
2. Edit the region in place. A new page is a `View` variant, a sidebar `ui::nav` row, a branch in `main_page` and, if it belongs in the menus, a `chrome::Page`.
3. A new setting goes in `ui::Prefs` with a default, a `from_text` line and a `to_text` line, so older `.card-player-style` files still load.
4. A new icon is a `ui::Icon` variant drawn in `ui::paint` on the 24 unit grid.
5. Log the reason in `src/HASHOUT_LOG.md`, and anything a person notices in `CHANGELOG.md`.

## How to check it

- `cargo build --release` with no warnings, and `cargo test --release`.
- `cargo build --release --target x86_64-pc-windows-gnu` (mingw-w64 installed) for Windows code.
- On Linux without a display: run under `Xvfb`, with a null ALSA device in `~/.asoundrc` (`pcm.!default { type null }`) and a sample card of tagged songs; screenshot each screen touched.
- Video changes: run the exact ffprobe and ffmpeg command lines from `src/video.rs` on a landscape, a rotated portrait, a 60 fps, a silent and an anamorphic clip, and check the frame count and sound length.
- Packaging: `./build_app --formats deb` on Linux, then `dpkg -c` shows `/usr/bin/cardify` and `/usr/lib/cardify/ffmpeg`.
- Say plainly what was not run (macOS and Windows themselves are built by the release workflow).

## What must not change

- The card's own files and their formats.
- FFmpeg built LGPL only and run as a separate program; its source attached to every release.
- The original author's comments and tests in `src/main.rs`.
