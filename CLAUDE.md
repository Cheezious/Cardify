# CLAUDE.md · Cardify

Cardify is one Rust program: an egui (eframe 0.27, OpenGL) music player for a memory card full of songs, with music videos through a bundled LGPL FFmpeg and 31 GLSL visualizers, plus the ones people add (`src/own.rs`, `src/own_ui.rs`).

Read first: `src/HASHOUT_LOG.md` (the code map and the reasons behind it), then the file you are changing. For anything broad, load the project skill `.claude/skills/cardify-dev`.

## Commands

```sh
./cardify_oc_install --yes   # Rust, system packages, crates, cargo-packager, the LGPL ffmpeg
./cardify                    # run from the checkout
cargo build --release        # must finish with no warnings
cargo test --release         # the original author's tests in src/main.rs
./build_app                  # installers for this system into dist/packages
bash ffmpeg/build.sh <target> dist/ffmpeg   # host, linux-x64, windows-x64, macos-arm64, macos-x64
(cd android && cargo apk build --release)   # needs ANDROID_HOME, ANDROID_NDK_ROOT, CARGO_APK_RELEASE_KEYSTORE(_PASSWORD)
```

Android compiles `src/main.rs` through `android/Cargo.toml`; anything desktop-only that `main.rs` calls needs a stand-in in `src/android.rs`. CI (`.github/workflows/ci.yml` calling `build.yml`) builds all four systems on every push.

## Rules

- Edit in place, one region at a time; no rewrites of working files, no scripted edits.
- The card's files (`order.txt`, `playlists.txt`, `videos.txt`, `liked.txt` and the rest) keep their format, so a card works with every version.
- Settings files in the home folder (`.card-player-*`) only ever gain keys; old files must still load.
- New code has near-zero comments; reasons go in `src/HASHOUT_LOG.md` in the same change.
- Every colour comes from the theme (`ui.visuals()`) or `src/ui.rs`; every icon is drawn by `ui::paint`; no icon fonts or icon crates.
- FFmpeg stays a separate program, LGPL only: never add `--enable-gpl`, `--enable-nonfree` or an external library to `ffmpeg/build.sh` without updating `NOTICE.md`.
- New dependencies: permissive licences only (MIT, Apache-2.0, BSD, ISC, Zlib, MPL-2.0 unmodified); regenerate `THIRD-PARTY-CRATES.md` when `Cargo.lock` changes.
- No emoji and no em dash in Markdown.
