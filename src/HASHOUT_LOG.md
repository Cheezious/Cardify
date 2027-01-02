# HASHOUT_LOG · Cardify

The map of Cardify's code, and the place for what would otherwise be comments: why a thing is built the way it is, and code or comments that were taken out. Read this before opening a file. Code written from 0.2.0 keeps comments to near zero and records its reasons here; the comments the original author wrote in `main.rs` stay where they are.

## Map

```
Cardify/
  Cargo.toml            the crate, its dependencies, and cargo-packager's settings for the installers
  build.rs              the Windows .exe icon and file details (winresource, Windows hosts only)
  cardify(.bat)         run from the checkout, build, ffmpeg, app, doctor, clean
  cardify_oc_install(.bat)  Rust, system packages, crates, cargo-packager, the LGPL ffmpeg
  build_app(.bat)       the installers and portable builds for this system, into dist/packages
  make-app.sh           runs build_app (kept for anyone used to it)
  src/
    main.rs             App: the card, songs, playlists, pages, panels, playback; the update loop
    ui.rs               themes, palettes, glass panels, backgrounds, fonts, every icon, shared widgets
    chrome.rs           menus (macOS system menu, drawn menus elsewhere), title bar, window buttons, resize edges, About
    video.rs            the music video window: finding ffmpeg, probing, decoding, timing
    visualizer.rs       the 26 visualizers: the sound tap, the FFT and bands, the OpenGL drawing
    spotify.rs          Spotify playlist pages, sign-in and matching (the original author's)
  assets/
    icon/               cardify.png (1024), cardify-256.png (window), cardify.ico, Cardify.icns, light tile, the mark
    fonts/              Inter Regular and SemiBold, OFL.txt
    visualizers/        01 to 26 .frag, README.md
  ffmpeg/               source.env (version, URL, SHA-256), build.sh (LGPL-only build), README.md, LGPL-2.1.txt
  macos/                Info.plist merged into the app, README-MAC.txt for the disk image
  linux/                cardify.desktop, install.sh, README-LINUX.txt for the portable archive
  .github/workflows/release.yml   ffmpeg per system, every package, the FFmpeg source on the release
```

## Contents

- [src/main.rs](#srcmainrs)
- [src/ui.rs](#srcuirs)
- [src/chrome.rs](#srcchromers)
- [src/video.rs](#srcvideors)
- [src/visualizer.rs](#srcvisualizerrs)
- [ffmpeg/build.sh](#ffmpegbuildsh)
- [build_app](#build_app)
- [make-app.sh](#make-appsh)
- [.github/workflows/release.yml](#githubworkflowsreleaseyml)

## src/main.rs

### src/main.rs · load_theme
- refers-to: src/main.rs :: load_theme
- kind: removed-code
- logged: v0.2.0 · 21 December 2026

The comment above it, `// a new install gets Spotify's look; once you pick a theme of your own it is left alone`, went when the default became Studio. The second half still holds: a saved `.card-player-theme` is read as it is.

### src/main.rs · main · the window icon
- refers-to: src/main.rs :: main, app_icon
- kind: removed-code
- logged: v0.2.0 · 21 December 2026

```rust
// an empty icon stops eframe replacing the app's Dock icon with its own
viewport: egui::ViewportBuilder::default().with_icon(egui::IconData::default()),
```

The window now gets the real icon (assets/icon/cardify-256.png), so the Dock, the taskbar and the title bar show the same picture as the bundle; eframe's own icon never appears.

### src/main.rs · connect_media_keys
- refers-to: src/main.rs :: connect_media_keys
- kind: rationale
- logged: v0.2.0 · 21 December 2026

Removed: `// Windows needs a window handle for media keys, and crashes without one` with `if cfg!(windows) { return; }`. The handle now comes from the creation context (raw-window-handle, Win32 hwnd), so Windows gets media keys. On Linux souvlaki's MPRIS thread unwraps the session bus and, without one, every later metadata update panics on the main thread; so it is skipped when neither `DBUS_SESSION_BUS_ADDRESS` nor `$XDG_RUNTIME_DIR/bus` exists.

### src/main.rs · the sidebar
- refers-to: src/main.rs :: update, SidePanel "folders"
- kind: removed-code
- logged: v0.2.0 · 21 December 2026

The `selectable_value` rows and their comments (`// your picks, the one Spotify puts at the top of its sidebar`, `// a page you're on stays reachable, even once the last song is fixed`) became `ui::nav` rows in sections. Both behaviours stay: Made For You is under Discover, and the missing-tags page stays listed while you are on it (as "All songs tagged").

### src/main.rs · song_rows_inner
- refers-to: src/main.rs :: song_rows_inner
- kind: removed-code
- logged: v0.2.0 · 21 December 2026

```rust
// a song without its own genre takes the album's
let genre = ...;
if ui.selectable_label(self.now == Some(i), format!("{}\n{}{genre}{plays}", ...)).clicked() { clicked = Some(i); }
```

The title and the second line are drawn by `ui::song_title` right after the cover; the genre still falls back to the album's. `actions` is the width kept for the buttons on the right (330 when the rows can be reordered, 220 otherwise, 48 more for a rating badge) so the title takes the rest.

### src/main.rs · main_page
- refers-to: src/main.rs :: main_page
- kind: rationale
- logged: v0.2.0 · 21 December 2026

The body of the central panel moved unchanged into `main_page`, so the panel can be wrapped in a glass card without re-indenting 150 lines. Its `return`s return from the method exactly as they returned from the closure.

### src/main.rs · the player bar
- refers-to: src/main.rs :: update, TopBottomPanel "player"
- kind: rationale
- logged: v0.2.0 · 21 December 2026

Every column puts its controls on one 56 px row (the left one from 1 px, the middle and right ones from 7 px with 44 px rows), so the cover, the title, the like button, the transport, the volume and the speed share one centre line. When the window is wide enough, both sides take the same width, so the transport and the progress bar are centred on the window, not between unequal columns. The time labels are 44 px each so the bar sits centred between them. The progress bar takes the accent colour while the bar colour is the default; a colour picked in Appearance wins. The left column is centred on the bar's height, not started from a fixed offset, so the brand mark with "Nothing playing" and a cover with its song sit on the same line. The progress slider stays enabled with nothing playing and ignores changes then, because egui's disabled fade made the rail vanish in light themes.

### src/main.rs · card_read, card_write, card_migrate
- refers-to: src/main.rs :: STORE, store_sections, store_save, card_read, card_text, card_has, card_write, card_migrate
- kind: rationale
- logged: v0.2.0 · 21 December 2026

Everything Cardify keeps on a card is one `cardify.txt`, each old file a section under a `## cardify: <name>` line, so the call sites kept their file names as section names and their line formats unchanged. Writes go to `cardify.tmp` and are renamed over, so pulling the card mid-write leaves the previous file. A card from 0.1.0 is folded in once when it opens: every known file and every `wrapped-<year>.txt` becomes a section, and the old files are deleted only after the new one is written. Reads fall back to an old file that is still there, so a card that could not be written keeps working.

### src/main.rs · spare_store
- refers-to: src/main.rs :: spare_store, store_sections, store_save
- kind: rationale
- logged: v0.2.0 · 21 December 2026

When `cardify.txt` cannot be written on the card (a locked card, a full one, or an Android music folder, which apps may read but not write), the whole file goes to `~/.cardify-cards/<the card's path>/cardify.txt` instead, and reads prefer that copy while it exists. The next successful write to the card removes it, so the card becomes the record again as soon as it can be.

### src/android.rs and android/Cargo.toml
- refers-to: src/android.rs :: rfd, souvlaki, folder_window, ask_for_music, android_main; android/Cargo.toml
- kind: rationale
- logged: v0.2.0 · 21 December 2026

The Android app compiles the same `src/main.rs` as a `cdylib` from its own package in `android/`, so the desktop `Cargo.toml` and its dependencies are untouched. rfd has no Android backend and souvlaki would pick its D-Bus backend on Android, so `src/android.rs` provides modules of the same names that `main.rs` uses on Android only: the file dialogs return nothing, except a folder pick, which opens an in-app list of `/storage` (the phone and its memory cards) and their folders; media controls report that there are none. `android_main` points `HOME` at the app's internal storage, so every settings file and the spare card store land there, asks for the media read permissions through JNI (READ_MEDIA_AUDIO, VIDEO and IMAGES from Android 13, READ_EXTERNAL_STORAGE before), and starts eframe with the Android app passed to winit's event loop. The window frame and resize edges are off on Android; fonts fall back to the system's Noto Sans CJK. The APK holds arm64 for phones and x86_64 so the CI emulator can run it.

### .github/workflows/build.yml, ci.yml, release.yml
- refers-to: .github/workflows/build.yml :: jobs; ci.yml; release.yml
- kind: rationale
- logged: v0.2.0 · 21 December 2026

One reusable workflow builds every package, so a push and a tag build the same way. `macos-latest` replaced `macos-14` after GitHub retired that machine. The Android job signs with a key from the repository secrets `ANDROID_KEYSTORE_B64` and `ANDROID_KEYSTORE_PASSWORD` when they exist, so builds install over each other; without them each run makes its own key. `android-launch` boots an API 34 x86_64 emulator with KVM, installs and opens the APK, saves a screenshot and the log, and fails when Cardify's process is gone after 30 seconds. `build_app` puts AppRun, linuxdeploy and its AppImage plugin into cargo-packager's cache with mode 755 before packaging, because appimagetool now refuses an AppRun other users cannot execute and cargo-packager downloads it with mode 764.

### src/main.rs · nfc
- refers-to: src/main.rs :: nfc, tags, open, save_tags
- kind: rationale
- logged: v0.2.0 · 21 December 2026

macOS writes file names in decomposed Unicode, so a Korean folder name reaches Cardify as separate jamo that no font draws as syllables, while tags are usually composed. Titles, artists, albums, file stems, folder names and the card's name are composed with NFC when read. They are only shown or compared, never used as paths; a drop into a folder copies into that folder's real path, taken from one of its songs.

### src/main.rs · video_ask, video_windows, start_video
- refers-to: src/main.rs :: View::Watch, video_place, video_full, start_video, video_ask, video_windows
- kind: rationale
- logged: v0.2.0 · 21 December 2026

A video lives in one of three places: the Watch page in the main window, its own window, or picture in picture (a small window kept on top); full screen is a flag on whichever holds it. The windows are egui immediate viewports drawn with the same `Player::view`, so the texture is shared and the frames are decoded once. Leaving the Watch page while a video plays moves it to picture in picture rather than playing sound with no picture anywhere. Closing a video window brings the video back into the main window; the close button on the bar stops it.

### src/main.rs · vis_ask, vis_windows
- refers-to: src/main.rs :: vis_place, vis_full, vis_ask, vis_overlay, vis_windows
- kind: rationale
- logged: v0.2.0 · 21 December 2026

The visualizer follows the video's model with the same places. Its paint callback runs in any viewport because eframe's glow backend shares one GL context between windows. Full screen in the main window draws only the visualizer and returns before the other panels.

### src/main.rs · take_drops, drop_window
- refers-to: src/main.rs :: take_drops, drop_window, dropped, drop_pending
- kind: rationale
- logged: v0.2.0 · 21 December 2026

A dropped folder opens as the card. Dropped songs with no card open open their folder; with a card open they ask: copy into the card or one of its folders, or open their folder instead. Copies run on a thread and report back through `dropped`, which refreshes the card. A dropped video goes to the same song picker as Add a music video, with the song guessed from the file name ("Artist - Song (Official Video)").

### src/main.rs · set_mini
- refers-to: src/main.rs :: mini, set_mini
- kind: rationale
- logged: v0.2.0 · 21 December 2026

The mini player hides the top bar, the sidebar and the page, keeps the player panel, shrinks the window to 1000 by 124 with a 640 by 124 minimum and keeps it on top. Leaving it restores 1280 by 820 and the 980 by 640 minimum.

### src/main.rs · the Settings window
- refers-to: src/main.rs :: settings_tab, update "Settings"
- kind: rationale
- logged: v0.2.0 · 21 December 2026

Appearance became the first of four tabs so Spotify, music videos and tags each have a findable home; the top bar's link icon opens the Spotify tab. The Theme menu left the top bar for the Appearance tab, which gave the search room. Blur is enabled only for a picture or the album art, the two backgrounds it changes.

## src/ui.rs

### src/ui.rs · panel and glass
- refers-to: src/ui.rs :: panel, glass_panel, set_glass, paint_backdrop
- kind: rationale
- logged: v0.2.0 · 21 December 2026

egui cannot blur what is behind a panel, so the background is blurred once, when it is chosen (a 120 px copy through a Gaussian blur, stretched by the GPU), and the panels are translucent over it. The texture is cached in egui's memory under the key of its source and blur, so it is made once per picture. Glass is on only when a background is shown; the panels' own frames are transparent then. `sheen` is a 1 px highlight along a panel's top edge.

### src/ui.rs · the glass rim, fonts and dialogs
- refers-to: src/ui.rs :: panel, sheen, visuals_backdrop, world_fonts, install_fonts, dialog, brand_mark_for
- kind: rationale
- logged: v0.2.0 · 21 December 2026

The first glass was a dark panel at 55 percent over a dark gradient, which looked opaque, and its highlight was a band that read as a slab. Now the fill is the panel colour lightly frosted at up to 92 percent of the Glass slider, the backdrops are brighter, and the highlight is only the rim: the panel's rounded outline drawn in fourteen clipped bands that fade from bright at the top to nothing about 84 px down. Classic themes get a backdrop painted from their own panel, accent and link colours, so glass works in every theme. A light theme gets a white veil instead of black dimming, a dark rim and the light brand mark; the hero card always uses the dark mark and white text, since its gradient is always vivid. Inter has no Hangul, Kana or Han, so `world_fonts` appends the system's own fallback font for each script, one file on macOS (Arial Unicode covers all three). Every pop-up goes through `dialog`: no egui title bar (whose title used the 24 px heading font), a 16 px title, a close button, Esc, centred near the top.

### src/ui.rs · backgrounds, Mono and light accents
- refers-to: src/ui.rs :: Backdrop::Colour, solid, greyed, thumbnail, ink_on; src/main.rs :: backgrounds, upload_backgrounds
- kind: rationale
- logged: v0.2.0 · 21 December 2026

Uploaded pictures are copied into `~/.cardify-backgrounds`, so a picture still shows after the original is moved, and the gallery is that folder's PNG and JPEG files. Remove deletes only Cardify's copy; a picture chosen before uploads existed (a path elsewhere) is listed first and is never deleted. Thumbnails are loaded once per path and kept in `App::thumbs`. `greyed` is applied after the blur and is part of the cache key, so switching black and white makes one new texture. A solid colour is drawn as the colour with a faint lift in one corner, so the glass sheen still reads over it. A white accent would put white text on white chips, so `ink_on` picks dark text for any accent brighter than 170 luma, in the glass themes and when an accent is chosen over a classic theme.

### src/ui.rs · icons
- refers-to: src/ui.rs :: paint
- kind: rationale
- logged: v0.2.0 · 21 December 2026

Every icon is drawn with egui shapes on a 24 unit grid, stroke 1.7 units, so it takes the text colour of its place and scales with zoom. The first heart outline was a parametric curve that folded into a spike at the dip; it is now two arcs and two lines. The reload icon is an arc from 20 to 300 degrees with a filled arrowhead along the tangent at its end.

## src/chrome.rs

### src/chrome.rs · the title bar
- refers-to: src/chrome.rs :: uses_own_frame, drag_bar, caption_buttons, resize_edges
- kind: rationale
- logged: v0.2.0 · 21 December 2026

Modelled on the form apps' title bar: macOS keeps its frame and puts the menus in the system menu bar; Windows and Linux open without the system frame and Cardify draws the menus and the window buttons, unless Linux's "Use the desktop's title bar" is on (read before the window is built, and switched live with ViewportCommand::Decorations). The menus are a plain row of menu buttons: `egui::menu::bar` stretches to the full width of its row and pushed the search and the window buttons off the window.

### src/chrome.rs · native
- refers-to: src/chrome.rs :: native::install, native::take
- kind: rationale
- logged: v0.2.0 · 21 December 2026

muda's event handler runs outside egui, so it pushes the item id into a static list and asks egui to repaint; `take` turns ids into Actions on the next frame. The menu objects are leaked on purpose: they must live as long as the app.

## src/video.rs

### src/video.rs · finding ffmpeg
- refers-to: src/video.rs :: places, program, command
- kind: removed-code
- logged: v0.2.0 · 21 December 2026

```rust
fn ffmpeg() -> PathBuf {
    // beside the app first, then where Homebrew puts it (apps opened from Finder can't see that)
    let name = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    let beside = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join(name)));
    beside.into_iter()
        .chain(["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg"].map(PathBuf::from))
        .find(|p| p.is_file())
        .unwrap_or_else(|| name.into())
}
```

Replaced by `places`: CARDIFY_FFMPEG_DIR, the ffmpeg folder beside the app (Windows and portable builds), Resources/ffmpeg (macOS bundle), lib/cardify/ffmpeg (the .deb, where cargo-packager puts resources), beside the app, Homebrew, /usr/bin, then PATH. The `// no black console window` note on CREATE_NO_WINDOW (0x0800_0000) still holds for every command.

### src/video.rs · probe
- refers-to: src/video.rs :: probe, probe_ffprobe, probe_ffmpeg
- kind: removed-code
- logged: v0.2.0 · 21 December 2026

The old `length` read only the duration from ffmpeg's report (`// ffmpeg prints "Duration: 00:03:25.40" when asked about a file`). ffprobe's flat output now gives the first video stream's size, pixel aspect, rotation (side data, or the old rotate tag), frame rate, the duration and whether any sound stream exists; when ffprobe is missing, the same comes from ffmpeg's report. ffmpeg turns rotated video upright by itself, so a sideways rotation swaps the width and height.

### src/video.rs · Player
- refers-to: src/video.rs :: Player::open, Player::tick, Player::view, Player::sound_only
- kind: rationale
- logged: v0.2.0 · 21 December 2026

Removed comments: `// the picture and the sound are both sped up or slowed down by ffmpeg, so the voice keeps its pitch` (still true: setpts and atempo) and `// pictures follow the sound; a video without sound uses the screen's clock`. Now: frames come out at the video's own rate up to 60 and up to 1280 px on the long side, RGB. The clock is the sound's position while the sound plays, then the screen's clock from there, so the last frames play after the sound ends; a video with no sound starts no sound process at all. Frames that are late are read and dropped, never shown late. A seek or speed change reopens the processes with the first probe. `show`, which drew its own floating egui window, was split: `tick` advances the clock and the texture once a frame, and `view` draws the picture and its bar into whatever area it is given, so the same player shows in the page, a window, picture in picture or full screen. Sound only reopens at the same spot without the picture process.

## src/visualizer.rs

### src/visualizer.rs · the sound tap
- refers-to: src/visualizer.rs :: Tapped, Ring
- kind: rationale
- logged: v0.2.0 · 21 December 2026

Each source Cardify plays is wrapped in `Tapped`, which mixes its channels to mono and copies them into a 4096 sample ring, 512 at a time so the audio thread takes the lock rarely. Seeking is passed through. When the ring has not moved since the last frame (paused, stopped), the analysis is fed silence so the visualizer settles.

### src/visualizer.rs · listen
- refers-to: src/visualizer.rs :: Visualizer::listen
- kind: rationale
- logged: v0.2.0 · 21 December 2026

Following the visualizers' README: a Hann window, a 2048-point FFT, 128 log-spaced bands from 30 Hz to 16 kHz taking each band's loudest bin, mapped from -62 dB to 0 dB, raised to 1.6 and scaled by 1.25, rising by 0.7 a frame and falling by dt times 9. Bass is bands 0 to 31, mids 32 to 87, treble the rest. A kick is bass above 1.3 times its running average plus 0.06, decaying by exp(-dt * 5). Energy time grows by dt * (0.5 + L * 1.6 + K * 0.6).

### src/visualizer.rs · Gpu
- refers-to: src/visualizer.rs :: Gpu::draw
- kind: rationale
- logged: v0.2.0 · 21 December 2026

The shaders are GLSL ES 3.0; their first line is replaced by the version egui's own shaders use on this machine (`#version 140` on desktop GL, `300 es` on GLES), which keeps the same syntax. Every visualizer draws into one of two framebuffers at most 1280 px wide and the result is copied into the page, so the three trails shaders read the previous frame as `P` and the others simply ignore it. Both buffers are cleared when the visualizer changes. egui's state is restored after: the default framebuffer (`intermediate_fbo`), its viewport, texture units 0 and 1, no program, no vertex array; egui sets blending and scissor again itself.

## ffmpeg/build.sh

### ffmpeg/build.sh · configure
- refers-to: ffmpeg/build.sh :: ./configure
- kind: rationale
- logged: v0.2.0 · 21 December 2026

`--disable-everything` and an explicit list keep the programs about 12 MB and free of external libraries, so nothing beyond FFmpeg's own LGPL code is compiled in. The raw sound muxer is named `pcm_s16le` in configure, though `-f s16le` selects it on the command line. `--prefix` is left out so no build path ends up in BUILD.txt. AV1 is not decoded: FFmpeg's own AV1 decoder needs a hardware decoder and dav1d would be the first external library.

## build_app

### build_app · macOS
- refers-to: build_app :: Darwin
- kind: rationale
- logged: v0.2.0 · 21 December 2026

cargo-packager's dmg step rebuilds the .app, which would drop an ad hoc signature, so build_app makes the .app with cargo-packager, signs the ffmpeg programs and then the app ad hoc (`codesign --sign -`; Apple silicon will not run unsigned code), and makes the .dmg itself with hdiutil, with an Applications link and the note on opening an unsigned app.

## make-app.sh

### make-app.sh · body
- refers-to: make-app.sh
- kind: removed-code
- logged: v0.2.0 · 21 December 2026

The script built Cardify.app by hand: `cargo build --release`, an Info.plist written inline (CFBundleIdentifier local.cardify, NSRemovableVolumesUsageDescription "Cardify reads the music on your card."), an optional icon.png turned into icon.icns with sips, and `codesign --force --sign -`. All of it now happens in build_app with cargo-packager; the bundle id is kept, the plist keys are in macos/Info.plist, and the icon is assets/icon/Cardify.icns.

## .github/workflows/release.yml

### release.yml · jobs
- refers-to: .github/workflows/release.yml :: jobs
- kind: removed-code
- logged: v0.2.0 · 21 December 2026

The macOS job ran `bash make-app.sh` (`# make-app.sh builds Cardify.app with the release binary, an Info.plist and an ad-hoc signature`) and zipped the app; the Windows job zipped cardify.exe with README-WINDOWS.txt. Both are replaced by build_app runs, a Linux job, the ffmpeg jobs and the FFmpeg source on the release. The ffmpeg for Linux is built on Ubuntu 22.04 so it runs on glibc 2.35 and later.

## src/main.rs · sound output

### App · _stream, handle
- refers-to: src/main.rs :: App::new, App::play_index, App::start_video, App::reopen_sound
- kind: rationale
- logged: v0.2.0 · 21 December 2026

`OutputStream::try_default().expect("No audio output device found")` closed Cardify before its window appeared on any machine without a sound device (an emulator, a desktop with the output unplugged). The stream and handle are now optional; playing a song or a video tries to open the output again, and when there is still none the player bar says so.

## src/android.rs

### android_main · logcat, clear_java_error
- refers-to: src/android.rs :: android_main, logcat, clear_java_error, ask_for_music, sdk_version
- kind: rationale
- logged: v0.2.0 · 21 December 2026

Rust prints a panic to stderr, which Android discards, and `eframe::run_native`'s error was dropped, so a stop left no trace. A panic hook and the start error go to logcat through liblog's `__android_log_write`, tag Cardify. A Java exception from `requestPermissions` or the SDK_INT lookup was left pending; with CheckJNI on (debuggable builds and emulator images) the next JNI call aborts the process, so both are now described and cleared.

## .github/workflows/build.yml · android-launch

### android-launch · script
- refers-to: .github/workflows/build.yml :: android-launch
- kind: rationale
- logged: v0.2.0 · 21 December 2026

All three media permissions are granted before launch so no permission dialog covers the app, the log is cleared first so the saved logcat holds only this launch, and the lines naming Cardify, AndroidRuntime, FATAL, JNI DETECTED, libc and DEBUG are printed into the job log so a failed launch shows its reason without downloading the artifact.

## android/Cargo.toml · cpal

### dependencies · cpal oboe-shared-stdcxx
- refers-to: android/Cargo.toml :: [dependencies] cpal
- kind: rationale
- logged: v0.2.0 · 21 December 2026

On the emulator Android refused to load libcardify.so: `dlopen failed: cannot locate symbol "__cxa_pure_virtual"`. Oboe is C++ and oboe-sys by default leaves its 17 C++ runtime symbols for the app to supply; the library named no C++ runtime, so nothing supplied them, on arm64 and x86_64 alike. Turning on cpal's `oboe-shared-stdcxx` (which turns on oboe's `shared-stdcxx`) makes the library need libc++_shared.so, and cargo-apk copies that file from the NDK into the APK. Checked against the NDK's API 26 system libraries plus the bundled libc++_shared.so: every symbol resolves except `copy_file_range` and `getrandom`, which Rust's std references weakly and falls back from when absent. The earlier check only listed NEEDED libraries, which is why this was missed.

## .github/workflows/release.yml · reuse

### passed, build, publish
- refers-to: .github/workflows/release.yml :: jobs
- kind: rationale
- logged: v0.2.0 · 21 December 2026

A tag ran the whole build a second time, FFmpeg and the emulator included, although CI had just built and tested the same commit. The `passed` job now asks for the newest successful ci.yml run on the tag's commit; when there is one, `build` is skipped and `publish` downloads that run's macos, linux, windows and android artifacts with `run-id` (needs `actions: read`). Only a commit with no passed CI run is built here. Before publishing, each of .dmg, .deb, .AppImage, .tar.gz, .exe, .msi, -portable.zip and .apk must be present.

## src/glass.rs · merged from the owner's 0.1.1

### font, install, visuals, accent
- refers-to: src/glass.rs, src/main.rs :: App::update, App::plain_theme, App::clear_color, ui.rs :: font_definitions
- kind: rationale
- logged: v0.2.0 · 21 December 2026

The owner's Liquid Glass theme puts an NSGlassEffectView behind a see-through window. In 0.2.0 it is one of the themes: when the real glass is installed Cardify skips its own backdrop and only draws its panels; anywhere else the theme uses the painted backdrop. `font` rebuilt the font list from egui's defaults, which would have dropped the Korean, Japanese and Chinese fallbacks, so it now puts San Francisco in front of `ui::font_definitions()` and takes it out again when another theme is chosen. `sheet` and `open` went: `ui::glass_panel` draws the panels. The theme's pink is set as the selection colour in `plain_theme`, which every pill and slider reads.

## src/visualizer.rs · dots, stage and people's shaders

### draw_dots, particles.vert, 28 to 30
- refers-to: src/visualizer.rs :: Gpu::draw_dots, Gpu::draw, scene; assets/visualizers/particles.vert
- kind: rationale
- logged: v0.2.0 · 21 December 2026

The owner asked for the NCS particle sphere. A fragment shader cannot do it: the look is a sheet of dots pushed onto a sphere, bright where it folds over itself, so the dots are points placed in a vertex shader from `gl_VertexID` with no buffers, added together into the texture the next pass reads as `P`. Colour comes from how many overlap and the glow from that texture's mipmaps, which costs one `glGenerateMipmap` instead of a blur chain. Desktop OpenGL needs PROGRAM_POINT_SIZE, and compatibility contexts also POINT_SPRITE for `gl_PointCoord`; core contexts refuse the second, so the error is read and dropped. The dot size follows the drawing size and below one pixel its brightness drops instead, so a small window looks like a large one. `swell` is the bass on a damped spring in four sub-steps, stable at the 0.1 second cap on `dt`.

### worked, editing
- refers-to: src/visualizer.rs :: Gpu::draw
- kind: rationale
- logged: v0.2.0 · 21 December 2026

While a shader is being typed most of its states do not compile. The last one that did keeps drawing, so the preview never goes black between keystrokes. Outside the editor a broken shader shows its message on black. Only one of people's compiled programs is kept at a time.

### toy
- refers-to: src/visualizer.rs :: Visualizer::listen; src/own.rs :: shader
- kind: rationale
- logged: v0.2.0 · 21 December 2026

Shadertoy's sound texture is 512 by 2 with linear frequency and decibels from -100 to -30, and its shaders read it with `texelFetch`, so Cardify's 128 log bands would be wrong for them. Pasted code that has `mainImage` gets its own texture and real `i...` uniforms, not macros over R, T and the rest, because Shadertoy code often defines those names itself. `#line` keeps the compiler's line numbers equal to the pasted ones; its meaning is off by one between GLSL ES 3.0 and GLSL 1.40, so `adapt` rewrites it on desktop.

## src/own.rs, src/own_ui.rs

### files
- refers-to: src/own.rs :: load, write, add_picture, free
- kind: rationale
- logged: v0.2.0 · 21 December 2026

Each visualizer is one file in `~/.cardify-visualizers`: a `.visual` of `key=value` lines, or the shader itself. Pictures are named, not given as paths, so the folder can be moved, and a name with a slash, backslash or colon is refused so a shared file cannot point elsewhere. Values are clamped on load. Pictures are shrunk to 1920 pixels when added, so choosing one never stalls a frame later. Files over 512 KB are not read. Saving waits until the pointer is up and typing has stopped, and also happens on leaving the page and on exit.

### pulse ring's radius, own_design's radius
- refers-to: src/visualizer.rs :: Visualizer::show, round_cover
- kind: constraint
- logged: v0.2.0 · 21 December 2026

The picture in the middle is painted by egui over the shader, so its radius repeats the shader's own formula (27, 31 and own-design.frag). Change one and the other must change with it.

## src/main.rs, podcast label

### toggle_podcast, badge, the song row's menu
- refers-to: src/main.rs :: toggle_podcast, badge
- kind: rationale
- logged: v0.2.1 · 21 December 2026

Podcast is the letter P added to a song's label instead of a label of its own, so a card keeps `labels.txt` as it was and a song can be both, EP for an explicit episode. `toggle_podcast` takes the P out and puts it back without touching the rating letters, and the menu entry sits under the video items because that is where an episode is set apart from a song. The tile takes its colour from `selection.bg_fill`, so a podcast badge follows the theme like the rest of the interface, and its letter is black or white by how light that colour is.

## src/main.rs, the podcasts page

### View::Podcasts, is_podcast, podcasts_header, the sidebar row
- refers-to: src/main.rs :: View::Podcasts, is_podcast, podcasts_header; src/ui.rs :: podcast_logo, nav_logo, PODCAST; src/chrome.rs :: Page::Podcasts
- kind: rationale
- logged: v0.2.1 · 22 December 2026

The P in a label was the only way to reach an episode: nothing listed them, so a card with a podcast on it looked like a card with a stray song. The page is a `View` like the others rather than a filter over Home, so the episodes have a place of their own and Cmd or Ctrl+9 and View > Podcasts reach it, the way every other page is reached. `is_podcast` reads `labels.txt` with the P, and `visible` asks it for this page only, so no other page pays for the lookups.

Its row in the sidebar carries a logo, not a line icon: `ui::paint` draws every icon in the text colour of its place, which would make a podcast mark the same grey as Albums, and the feature is one people recognise by its mark. `podcast_logo` draws the tile in `PODCAST` and its mark in white on the same 24 unit idea as the icons but with fixed colours, so it is drawn by `ui.rs` like the rest and by no icon crate. `nav_row` is the old `nav` body with the drawing handed in, so the logo row and the icon rows cannot drift apart.

## src/main.rs and src/ui.rs, the arrows in a song's menu

### fold_row, fold_body, genre_body, move_body, cover_body, ui::menu_row
- refers-to: src/main.rs :: fold_row, fold_body, genre_body, move_body, cover_body; src/ui.rs :: menu_row
- kind: removed-code
- logged: v0.2.1 · 22 December 2026

```rust
ui.menu_button("Genre", |ui| { ... });
ui.menu_button("Move to another album", |ui| { ... });
ui.menu_button("Cover", |ui| { ... });
```

egui 0.27 opens a submenu the moment the pointer is over its row (`MenuState::submenu_button_interaction`, `!open && button.hovered()`), with no setting to ask for a click instead. In the ••• menu that made the rows below unreachable: on the way down to the video items and Podcast, the pointer crossed Cover, whose submenu is up to eight rows of album art, and it opened over the rest of the menu. Moving the pointer away closed it again, so the only way past was a wide detour.

So the three are no longer submenus. `ui::menu_row` draws the row the menu items are drawn beside, with the label and an arrow from `ui::paint`, and `fold_row` gives it the `CollapsingState` egui already keeps in memory for a collapsing section: the part opens under the row when the row is clicked, in the same menu, and closes when it is clicked again. Nothing opens on hover, so the pointer can travel the whole menu. `fold_body` indents that part by 12, where egui's own 20 left the list too narrow for the album names, and the arrow turns from `ChevronRight` to `ChevronDown`.

The three lists keep what they had: the album field, the album names and the pictures are the same code, moved from a submenu closure into a body. The click that picks one still closes the whole menu, so the choice lands as it did before, and the test `an_arrow_opens_on_a_click_and_never_on_the_pointer_passing_over_it` holds the hover rule in place headlessly, with egui's own context and no window.

## src/main.rs, DJ mode

### View::Dj, dj_page, dj_lane, dj_loop, jump_to, cues.txt and loops.txt
- refers-to: src/main.rs :: View::Dj, dj_page, dj_lane, dj_loop, dj_marked, dj_part, dj_song, dj_spot, dj_bind, dj_set_a, dj_set_b, dj_play, dj_jump, dj_add, dj_remove_cue, dj_play_part, dj_remove_part, dj_repaint, jump_to, clock, stamp, repeat_span, cues_from, cues_text, loops_from, loops_text; src/ui.rs :: Icon::Dj; src/chrome.rs :: Page::Dj
- kind: rationale
- logged: v0.2.5 · 25 December 2026

DJ mode is a page, not a window, because its marks belong to one song and are saved with it: `cues.txt` ("key<tab>seconds") and `loops.txt` ("key<tab>from<tab>to") are new sections of `cardify.txt`, so a card from any version still opens, and an older Cardify keeps unknown sections as it writes.

The timeline is painted by hand (`dj_lane`) rather than being an egui Slider: it carries the timestamps as marks with their times, the A to B part as a band behind them, and ten, thirty or sixty second ticks, and is still one click sense for jumping. A repeating part is not a second decoder: `dj_loop` runs at the top of `update`, and once `heard()` reaches B the same sink is asked to seek to A, the way the progress bar asks it to seek. `dj_repaint` asks for a frame every 25 ms while a part repeats, so the jump lands within a few hundredths of a second, and every 100 ms on the page so the playhead moves. A seek from the buttons, the keys or the progress bar goes through `jump_to`, which turns the repeat off if the landing place is outside A to B, so a repeat never pulls a listener back from somewhere they meant to be; the timeline and the timestamps go through `dj_jump`, which does the same. Pausing, the lookup bar's thumb hold (`scrub`) and an empty sink all hold the repeat, so the loop only ever moves a song that is actually playing.

A and B belong to one song: `dj_bind` drops them when another song starts (in `play`, and at the top of `dj_page`), so marks never leak onto the next track, but they survive a pause, a Stop and a Play of the same song, which is what a DJ does. The text boxes for A and B are `dj_a_text` and `dj_b_text` rather than fields that redraw from the numbers every frame: typing "1:23" one key at a time must not be rewritten into "0:01.0" after the first key. Marking A where the playhead is fills the box with the clock text; typing into the box sets the mark as soon as the text means a time. `dj_spot` is the playhead while a sink exists and the song's start when it does not, so the buttons do something sensible on the page when nothing plays.

`repeat_span` is the one place that says a part exists: both ends, a difference of more than a tenth of a second, and in order either way round, so the checks in `dj_set_b`, `dj_part`, `dj_marked`, the page and the tests read the same rule. `dj_len` remembers the length read from a file that is not playing, so the page asks lofty once per song instead of every frame. The tests `a_time_is_read_back_the_way_it_was_written`, `a_repeating_part_is_the_same_part_from_either_end`, `timestamps_and_parts_come_back_from_the_card_in_order`, `the_dj_lane_draws_a_song_with_timestamps_and_a_part` and `the_dj_page_draws_without_a_song_playing` hold the reading, the writing and the drawing down without a window. The last one installs `ui::font_definitions()` first, because `ui::strong` asks for the semibold family `main()` binds.

## src/main.rs, several cards and the media keys

### card_list, cards.txt (.card-player-card), cards_from, cards_text, load_cards, save_cards, add_card, forget_card
- refers-to: src/main.rs :: card_list, card_file, cards_from, cards_text, load_cards, save_cards, load_card_file, App::cards, App::set_cards, App::add_card, App::forget_card; sidebar section "Cards"
- kind: rationale
- logged: v0.2.6 · 26 December 2026

`.card-player-card` holds one path per line now: the card open now first, then every other card or
folder you added, so the sidebar's Cards list shows them all and a click opens one. The file is in
the same place with the same name and a single old one-line file loads as a list of one, so nothing
has to be migrated. `cards_from` drops blank lines and duplicates and trims spaces, and the file is
written without a trailing newline, which `load_card_file` (the fallback for an old file with a
blank first line) and `load_cards` both read.

`open` moves the card to the front of the list and saves, so the open one stays on top between
runs; clicking another row in the sidebar opens it through the same `open`, so that row moves to
the top too. Right-clicking a row opens a small menu (Open, Remove from the list); `forget_card`
takes it off the list and, if it was the open one, opens the next, or when the list is empty clears
the library, the cards' own maps and the player and says "No cards listed", so the next launch
starts empty and offers Add a card. Removing a card never touches its files.

`songs.clear()` on a pulled-out card left `liked`, `stats`, `labels`, `genres`, `moves`,
`art_picks`, `videos`, `positions`, `recent`, `cues`, `loops`, `playlist_icons`,
`spotify_links`, `icons` and the DJ marks behind; `check_card` now clears all of those too,
because a card that is gone has no likes or counts to keep showing, and when another card mounts
afterwards its data overwrites instead of mixing with the old one. That was a bug before this
change: pulling a card and plugging in a different one showed the previous card's likes and
counts against the new card's songs until each key was overwritten.

### handle_media_keys, MediaPosition
- refers-to: src/main.rs :: handle_media_keys, media_seek, MediaPosition
- kind: rationale
- logged: v0.2.6 · 26 December 2026

The previous and next headset buttons (macOS MPRemoteCommandCenter previousTrack/nextTrack, the
Windows Previous/Next media buttons, MPRIS Previous/Next) are track buttons everywhere, but
Cardify sent both to `media_seek`, a 5 second skip, so a headset's next button skipped 5 seconds
instead of playing the next song. They now call `step(false)` and `step(true)`, and
`MediaControlEvent::SetPosition` (MPRIS SetPosition, Windows PlaybackPositionChangeRequested) now
jumps to the given position through `jump_to` (which turns a DJ repeat off if the landing place is
outside A to B). The rewind and fast-forward buttons still go to `media_seek`, which is where the 5
second skip belongs. This is the reason the tests did not catch it: the media key handlers are not
unit tested, and the behaviour looked deliberate because the comments around `media_seek` describe
the tap-and-hold skipping.

### the cards file test
- refers-to: src/main.rs :: a_card_list_keeps_every_card_once_and_its_open_one_first
- kind: rationale
- logged: v0.2.6 · 26 December 2026

The new test holds the list format: order kept, blank lines (including the trailing one a hand
edit leaves) and duplicates dropped, spaces trimmed, an old single-path file yielding one card.
`cards_text` writes no trailing newline so a file that went through it and back is unchanged.

## src/android.rs · MediaPosition and SetPosition

### souvlaki stand-in
- refers-to: src/android.rs :: souvlaki::MediaPosition, souvlaki::MediaControlEvent::SetPosition
- kind: rationale
- logged: v0.2.6 · 26 December 2026

`handle_media_keys` now matches `MediaControlEvent::SetPosition(MediaPosition(pos))`. Android does not build real souvlaki; `src/android.rs` provides a stand-in module of the same shape, so it gained `MediaPosition(pub Duration)` and the `SetPosition` variant. The 0.2.6 release run failed at the Android package build (`unresolved import souvlaki::MediaPosition`) until the stand-in had them.

## .github/workflows/build.yml · the Android signing key

### the signing key step and android/cardify-release.keystore
- refers-to: .github/workflows/build.yml :: The signing key; android/cardify-release.keystore; .gitignore
- kind: rationale
- logged: v0.2.7 · 27 December 2026

Android refused to install Cardify 0.2.6 over 0.2.5. The cause was the key, not the version:
without the repository secrets `ANDROID_KEYSTORE_B64` and `ANDROID_KEYSTORE_PASSWORD` the
workflow made a fresh keystore with `keytool -genkeypair` on every run, so each release APK was
signed by a different certificate (0.2.5 had SHA-256 57:9D:E8:09:..., 0.2.6 had CA:6A:65:45:...),
while the manifest's versionCode rose as it should (16777733 to 16777734). Android's package
installer only accepts an update signed by the same key, so it failed with
INSTALL_FAILED_UPDATE_INCOMPATIBLE.

One release key now lives at `android/cardify-release.keystore` (alias `cardify`, password in the
workflow step, certificate SHA-256 2E:4B:81:57:CC:50:66:7B:77:1B:2F:FD:58:D3:A6:BA:BF:3F:BE:F6:59:3C:81:BA:44:A5:4E:95:04:86:A2:FF,
valid to 2054), made with `openssl req -x509` and `openssl pkcs12 -export` because this Mac has no
Java runtime. `.gitignore` keeps ignoring `*.keystore` and `*.jks` but lets that one file in. The
workflow still prefers the repository secrets when they are set; otherwise it signs with the
saved key, so every build after this one installs over the last. The 0.2.6 and earlier APKs were
signed with keys that were thrown away, so one uninstall is needed to get onto 0.2.7.

## src/main.rs, the bugs found for 0.2.8

### forget_card, open, refresh, check_card, dj_clear
- refers-to: src/main.rs :: forget_card, open, refresh, check_card, dj_clear, save_tags
- kind: rationale
- logged: v0.2.8 · 27 December 2026

Removing the open card from the list (right-click, Remove from the list) with another card left
opened the next card but kept the removed one in the list: `forget_card` called `open(next)` before
writing the shorter list, and `open` saves `self.card_list`, which still held the removed path.
`set_cards(&cards)` now runs first. Taking the last card off the list, opening another card and
losing the card (`check_card`) also reset the player's numbers: `length`, `seek_len`, `heard`,
`counted`, `last_pos` and `reported`. Before, the progress bar showed the last song's total time
with nothing playing, and the first song of the next card at the same index did not send its title
to the media keys because `reported` still matched `(index, playing)`. `save_tags` clears `reported`
for the same reason: a retagged song kept its old title on the headset and in MPRIS.

`open` now calls `dj_clear` too, which drops A, B, the repeat flag, their typed boxes and the
cached length of a song that is not playing. Before, the DJ marks stayed behind when the card
changed, so a song on the next card with the same file key (for example "01 Intro.mp3") inherited
A and B, and with Repeat on it looped at the old card's seconds. `refresh` goes through `open` while
the same song keeps playing, so it saves those numbers and the marks before and puts them back after
when the song is still on the card; `check_card` clears the same fields through `dj_clear`.

### track_listening before the fullscreen returns
- refers-to: src/main.rs :: update, track_listening
- kind: rationale
- logged: v0.2.8 · 27 December 2026

`track_listening` sat after `if self.vis_windows(ctx) { return; }` and the inline fullscreen video
block, so while the visualizer or a video was fullscreen the listening time and the play count were
never added, and the Wrapped numbers came out short. It now runs right after `handle_media_keys`,
before those two returns.

### typing(), video_find, settings_spotify_client, own_name, own_code
- refers-to: src/main.rs :: typing, update; src/own_ui.rs :: own_panel
- kind: rationale
- logged: v0.2.8 · 27 December 2026

The guard that keeps Space, the digits and the arrows from reaching the player while a text box has
focus was an inline list of ids and three boxes were missing: the video picker's song search
(`video_find`), the Settings Spotify client ID (`settings_spotify_client`), and the visualizer
editor's name and code boxes, which had auto-generated ids. Typing a space in the song search
paused the song, typing a digit jumped to that tenth, and in the visualizer editor the arrow keys
were taken by the player before the page drew, so the cursor could not be moved at all. The two
editor boxes now have ids (`own_name`, `own_code`), the list moved into `typing(ctx, fixes)`, and
the test `a_text_box_in_a_dialog_or_the_editor_counts_as_typing` holds every id in it.

### chrome::shortcuts(ctx, typing)
- refers-to: src/chrome.rs :: shortcuts; src/main.rs :: update
- kind: rationale
- logged: v0.2.8 · 27 December 2026

Cmd or Ctrl with Left, Right, Up and Down are Next, Previous, Volume Up and Volume Down, but they
are also the cursor and word keys inside a text box on macOS, Windows and Linux, so pressing them
while typing in the search box changed the song. `shortcuts` now takes `typing` and leaves those
four alone when a box has focus. The test `the_track_keys_leave_the_arrows_alone_while_typing`
checks that the arrow event is still there for the box to use.

### link_spotify, SpotifyDone::Linked
- refers-to: src/main.rs :: link_spotify, spotify_done, SpotifyDone
- kind: rationale
- logged: v0.2.8 · 27 December 2026

Spotify can hand back a new refresh token with a refresh. `link_spotify` discarded it
(`if let Ok((fresh, _)) = spotify::refresh(...)`) and `SpotifyDone::Linked` only carried the access
token back, so a rotated refresh token was lost and the saved sign-in could stop working later.
The message now carries `(access, refresh)` and `spotify_done` saves the new refresh token when one
came back.

### the_dj_marks_belong_to_one_song_and_leave_with_the_card
- refers-to: src/main.rs :: a_text_box_in_a_dialog_or_the_editor_counts_as_typing, the_track_keys_leave_the_arrows_alone_while_typing, the_dj_marks_belong_to_one_song_and_leave_with_the_card
- kind: rationale
- logged: v0.2.8 · 27 December 2026

Three tests for the fixes above: the typing guard for the boxes that were missed, the arrow
shortcuts left alone while typing, and `dj_bind` / `dj_clear` dropping the marks when the song or
the card changes.

## src/main.rs, the last song and where it was left

### last.txt, last_from, last_text, resume_at, resume, save_last
- refers-to: src/main.rs :: last_from, last_text, resume_at, App::resume, App::save_last, open, refresh, play, play_pause, progress, on_exit, check_card, forget_card
- kind: rationale
- logged: v0.2.9 · 27 December 2026

Reopening Cardify left the player bar at "Nothing playing" even though the card remembered what
had been played (`recent.txt`), because the song in the bar and its place were only in memory.
`last.txt` is a new section of `cardify.txt` ("song<tab>seconds") holding the last song played and
where it was; `open` reads it and puts that song back in the bar paused at that place, and the
first Play carries on from there. It is a section of its own, so a card from any version still
opens and an older Cardify keeps the section as it writes, and it lives on the card, so each card
remembers its own last song and it travels with the card.

`save_last` writes it when a song starts (`play`), when playback is paused (`play_pause`) and on
exit (`on_exit`), and writes 0 for a song whose sink is gone or empty (stopped, or ended), so a
finished song starts over rather than resuming at its last second. `resume` holds the saved place
while the bar shows the restored song with no sink, which is what `progress` draws the playhead
from; `play_pause` takes it before `play` and seeks the new sink there, and `play` clears it, so
every other way of starting a song (a row click, Play all, the DJ page, the end of a song) starts
at the top. `resume_at` refuses a place in the first second or in the last two, so a song that was
practically over starts again instead of ending the moment it is played. `refresh` goes through
`open`, so it keeps the restored song's length and place when nothing was playing and clears
`resume` when a sink survived or the song is gone; `check_card` and `forget_card` clear it with the
rest of the player's state. The restored song also gets the queue of the page the card opens on
(all songs when that page doesn't list it), so Next and Previous work before the first Play and the
song after it follows on when it ends, the way it does after a click on a row; `refresh` keeps that
queue when nothing was playing. The test `the_last_song_and_its_place_come_back_from_the_card` holds
the file format and the rule for a place worth resuming at.

## src/main.rs · the visualizer picker's left button

### visualizer_name, visualizer_page
- refers-to: src/main.rs :: visualizer_name, visualizer_page, the_visualizer_picker_names_the_one_it_wraps_to
- kind: rationale
- logged: v0.2.9 · 27 December 2026

Clicking Previous on the Visualizer page crashed Cardify whenever there was a visualizer of your
own in the list. The picker's selected text was worked out from `own_at` (still None on the frame
of the click) and indexed `visualizer::NAMES[chosen]`, while the left button had already wrapped
`chosen` from the first built-in (0) to the last own one (31 and up, past the 31 built-ins). Next
from the last built-in (30) hit the same line. The label now comes from `visualizer_name`, which
names a built-in for an index under `NAMES.len()` and looks anything else up in `owns`, falling
back to "Your visualizer" for an index past the list; `now` also ignores an `own_at` with no
visualizer behind it. The test `the_visualizer_picker_names_the_one_it_wraps_to` covers the wrap.

## src/main.rs, the speed and editing the details

### last.txt with the speed, save_last
- refers-to: src/main.rs :: last_from, last_text, save_last, open; speed ComboBox
- kind: rationale
- logged: v0.2.10 · 28 December 2026

`last.txt` gained a third column, the playback speed: "song<tab>seconds<tab>speed". A two-column
file from 0.2.9 reads as 1x and a speed outside 0.25 to 5 is clamped to that range, so old cards
still open. `open` puts the speed back into the player along with the song and its place, and the
speed box in the player bar calls `save_last` when a speed is picked, so the speed comes back on
the next launch and when the card is opened again. `save_last` writes a line with an empty song
key when nothing is in the bar, so a speed picked before any song is kept too, and it returns
early when no card is open, because with an empty root `card_write` would have written
`cardify.txt` into the working directory. When the sink is gone but a place is remembered
(`resume`), it writes that place instead of 0: picking a speed on the restored song before pressing
Play no longer loses where it was.

### Edit details and Edit album: Edit, edit_song, edit_album, apply_edit, edit_window, write_tags
- refers-to: src/main.rs :: Edit, App::edit, edit_song, edit_album, apply_edit, edit_window, write_tags, save_tags; song ••• menu; album ••• menu; typing
- kind: rationale
- logged: v0.2.10 · 28 December 2026

Before, the only way to write a title, artist or album into a song's file was the Tags to check
page, which lists only songs missing a tag, and the only cover that went into a file was the one
from the Cover fold. Every song's ••• menu now has **Edit details...**, a window with Title, Artist
and Album boxes and **Choose a picture...** for the cover; **Save** writes them into the song's own
file on the card with lofty (`write_tags`), and the picture with `write_art`, the same calls the
other two places already used, so the change is in the file itself and not only in Cardify. An
empty box removes that tag, as on the Tags to check page. On an album page, ••• > **Edit album...**
opens the same window with only Album and Cover, and applies them to every song of that album;
`write_tags` takes each tag as an `Option` so the album edit leaves every song's own title and
artist tag alone (writing the file-stem fallback of an untagged song as its title would have been
a change the user never asked for). The songs an edit is for are kept by their key, not by their
index, so a card that changed while the window was open cannot write to another song, and an edit
whose songs are all gone says so. After saving, the album's songs are re-read through `tags`, a
hand move to another album is dropped from `albums.txt`, the artist list is split again, the cover
cache is cleared, the media title is re-sent (`reported`), a chosen cover drops the song's
`covers.txt` pick so it is not overridden on the next load, the video clips are matched again (they
use song names) and an album page you are on follows the album to its new name. `open` and
`check_card` close the window. The three boxes are in `typing`, so Space, digits and the arrow
shortcuts stay in the box while it is focused. `the_edit_details_window_draws_for_a_song_and_for_an_album`
draws the window for a song and for an album without a screen.

## .github/workflows/ci.yml and release.yml · waiting for CI instead of building twice

### passed, ci.yml branches
- refers-to: .github/workflows/ci.yml :: on.push.branches; .github/workflows/release.yml :: jobs.passed
- kind: rationale
- logged: v0.2.10 · 28 December 2026

Pushing `main` and then `release` (the way every release was made) started three builds of the
same commit: the CI run on `main`, a second CI run on `release`, and release.yml's own `build`,
because `passed` looked only for a CI run that had already succeeded and the CI run had only just
started. Three macOS jobs queued at once on GitHub's crowded macOS runners; the queue gives up
after 15 minutes ("The job was not acquired by Runner of type hosted even after multiple
attempts"), the macOS job was cancelled, `build` failed, and `publish` was skipped. That happened
on 0.2.9 and again on 0.2.10, and each time the release had to be rerun by hand.

ci.yml now leaves the `release` branch alone (`branches: ["**", "!release"]`), so a release push
starts no second CI run, and `passed` waits for the CI run of the commit to finish: it polls
`gh run list --commit` every 20 seconds while the run is queued or in progress, uses it when it
completes with success, and falls back to building here when there is no run after three minutes,
when the run failed, or when it hasn't finished in 45 minutes. The release push therefore waits
for the run the push to main started and publishes its packages, and each package is built once.

## src/main.rs and src/ui.rs · saving a cover as a picture

### cover_file, save_cover, Icon::Save; the album page button and the Cover fold
- refers-to: src/main.rs :: cover_file, save_cover, cover_body, main_page (View::Album); src/ui.rs :: Icon::Save; src/android.rs :: rfd::FileDialog::set_file_name, save_file
- kind: rationale
- logged: v0.2.11 · 28 December 2026

The cover the app shows for a song or an album could be changed but not kept: there was no way to
write it out as a picture. The album page now has a Save cover... pill beside Play and Shuffle, and
a song's ••• > Cover fold has Save this cover as a picture..., both calling `save_cover`. It takes
the picture the song shows, `cover_bytes` of a song with that art (so a cover picked from another
song, or an image in the folder, saves as the app shows it), and writes those bytes unchanged to a
file the user picks with the desktop save dialog. `cover_file` makes the suggested name from the
album or song name with the characters a file name can't hold turned into spaces, and the
extension from the bytes themselves (`image::guess_format`), with jpg for anything it doesn't name,
so a png is saved as .png and not as a .jpg that isn't one; the dialog's filter is that format
too. When the bytes are missing (no cover) the status line says so. The icon is `Icon::Save`, an
arrow down into a tray, drawn in `ui::paint` like the rest. The Android rfd stand-in gained
`set_file_name` and `save_file` (which returns None), so the same code compiles there.
`a_cover_is_saved_under_its_own_name_and_format` holds the naming and the extension rule.

## src/main.rs · Enter in the new playlist box, spare store while the card is out, a deleted playlist's icon

### the new playlist box, store_save, save_last, delete_playlist
- refers-to: src/main.rs :: update (sidebar "New playlist"), store_save, save_last, delete_playlist, enter_in_the_new_playlist_box_counts_before_the_box_is_drawn, a_card_that_is_not_there_is_not_saved_as_a_spare
- kind: rationale
- logged: v0.2.11 · 28 December 2026

Three bugs found reading the 0.2.10 code. In the sidebar's New playlist box, Enter was checked
after the box had been drawn, but a single-line TextEdit drops its focus on Enter while it draws
itself (`surrender_focus`), so `has_focus` was already false and the key was never seen: typing a
name and pressing Enter did nothing. The check now runs before the box is drawn; the test
`enter_in_the_new_playlist_box_counts_before_the_box_is_drawn` fails on the old order and also
checks that the box really does lose focus.

`store_save` fell back to the spare store whenever the card write failed. When the card was out,
`save_last` (the pause on the way out, or the exit itself) wrote `last.txt` alone into the spare
store, and the next launch, with the card back, preferred that spare over the card's `cardify.txt`
because it existed: every playlist, like, label and play count on the card was replaced by the
one last song. `store_save` now returns an error when the card's folder isn't there instead of
writing a spare, and `save_last` does nothing while the card is missing; the spare remains only
for a card that is there but locked or read-only. `a_card_that_is_not_there_is_not_saved_as_a_spare`
writes to a folder that doesn't exist and checks no spare appears.

`delete_playlist` removed the playlist's icon from its map but left the copied picture in the
card's "playlist covers" folder; it now goes through `drop_icon_file`, as replacing an icon does,
and clears `link_for` and `rename_for` when they still named it, so the Spotify window doesn't
stay open on a playlist that is gone.

## .github/workflows/retry.yml · a job cancelled while queued

### retry
- refers-to: .github/workflows/retry.yml
- kind: rationale
- logged: v0.2.11 · 29 December 2026

GitHub gives a job 15 minutes to be picked up by a runner and then cancels it with "The job was
not acquired by Runner of type hosted even after multiple attempts". When the macOS arm64 queue is
long, the macOS job is the one this happens to: CI on `7911e46` failed that way on 29 December
(the only job cancelled, with no steps run, while the others passed in under five minutes), and
it had happened to the release build of 0.2.9 and 0.2.10 and was the reason each release had to be
rerun by hand. The code was fine every time.

`retry.yml` listens for a CI run that completed as a failure or cancelled and reads its jobs. When
the only thing wrong is a job that was cancelled before starting (no steps), on a push, it starts
the failed jobs of that run again with `gh run rerun --failed`, at most twice (the run's attempt
number is under 3). A real failure leaves the run alone, so a broken push is not rerun. The one
place a job is cancelled without a failure is a superseded run from `concurrency`; that only
happens on a newer push, whose own run the retry would be for, so no guard is needed for it here.

## src/main.rs · the speed slider

### speed_text, the player bar's right side
- refers-to: src/main.rs :: speed_text, update (player bar, speed slider); the_speed_is_written_as_short_as_it_reads
- kind: rationale
- logged: v0.2.12 · 29 December 2026

The speed was a ComboBox of ten fixed values. It is now a slider like the volume's beside it, from
0.25x to 5x in steps of 0.05, so any speed in that range can be picked by dragging, and the number
to its right (`speed_text`: "1x", "1.25x", "0.8x", trailing zeros trimmed, at most two decimals)
shows what it is set to. The slider's `changed` sets the sink's speed on every frame of a drag, and
`save_last` runs when the drag ends (or on a click, which is not a drag), so the `last.txt` write
happens once per gesture rather than on every frame, while the chosen speed is still saved the
moment it is picked.

## src/ui.rs and src/main.rs · the volume is remembered

### Prefs::volume
- refers-to: src/ui.rs :: Prefs::from_text, Prefs::to_text; src/main.rs :: App::new (volume), player bar volume, App::act volume; the_volume_is_kept_in_the_settings_file
- kind: rationale
- logged: v0.2.12 · 29 December 2026

The volume always started at 80 on every launch: it was only in memory. It is now a `volume` key in
`.card-player-style` (the existing `.card-player-*` settings file, gaining one key; an old file
without it reads 0.8), written when a volume change is let go (a click or the end of a drag) and on
the Volume Up / Volume Down menu items, so the slider is not rewriting the file on every frame of a
drag. `App::new` starts from the saved volume.

## src/main.rs · finer speed steps

### speed_text, last_text, the speed slider's step
- refers-to: src/main.rs :: speed_text, last_text, update (speed slider); the_speed_is_written_as_short_as_it_reads
- kind: rationale
- logged: v0.2.13 · 29 December 2026

The speed slider's step went from 0.05 to 0.025, so speeds like 1.025x, 1.05x and 1.075x can be
picked. `speed_text` now formats to three decimals before trimming the trailing zeros ("1.025x",
"1.05x", "2x"), and `last_text` writes the speed with three decimals so a 1.075 survives the card
round trip; a two-decimal `last.txt` from 0.2.12 still reads the same. The label beside the slider
is a little wider (52) to hold "1.025x".

## src/main.rs · a picked cover reads the file that has it

### art_song, pick_end, apply_art_picks, texture, save_cover, cover_body, set_art_file, apply_edit
- refers-to: src/main.rs :: art_song, pick_end, apply_art_picks, texture, save_cover, cover_body, set_art_file, apply_edit; a_picked_cover_comes_from_the_file_that_has_it
- kind: rationale
- logged: v0.2.13 · 29 December 2026

A song that shows another song's cover (`covers.txt`, `art_picks`) keeps that song's art number in
`songs[i].art`, and the texture cache and `save_cover` found the picture by `songs.iter().find(|s|
s.art == art)` and read `cover_bytes` of the first song with that number. That was the picking
song itself whenever it came before the song it borrowed from in file order, so after a restart
(the cache is empty and `apply_art_picks` has just copied the number over) the song showed its own
cover, and Save cover saved its own cover, not the borrowed one. `art_song` now prefers a song
that carries the picture itself (one not in `art_picks`) and falls back to any song with that
number when the pick is stale. `apply_art_picks` also followed only one hop, so a pick pointing at
a song that itself borrowed its cover took whichever of the two came first in the list; `pick_end`
follows the chain to the file that has the picture, stopping on a missing song or a circle and
leaving the song its own cover. `cover_body` now records the carrier song as the source rather
than possibly the song itself, and `set_art_file` and `apply_edit`, which change a file's own
cover, re-apply the picks so songs borrowing it show the new picture. The test
`a_picked_cover_comes_from_the_file_that_has_it` holds the chain, the missing source and the circle.

## src/main.rs · the status a card opens with and the one a drop leaves

### open, take_drops
- refers-to: src/main.rs :: open (last.txt restore), take_drops
- kind: rationale
- logged: v0.2.13 · 29 December 2026

`open` set the status to the restored song's name and then unconditionally overwrote it with "N
songs found", so the name was dead code and the player bar showed "N songs found" beside a
remembered song. The count is now set before the restore, so a remembered song keeps its name and
a card with nothing remembered still says how many songs were found. `take_drops` set the drop's
"Added N songs to the card" (or "Added N of M songs. Is the card full or locked?") and then called
`refresh`, whose "Refreshed: ..." replaced it; the status is now set after the refresh.

## src/main.rs, src/spotify.rs · answers and copies that arrive after the card changed

### SpotifyDone, spotify_done, link_spotify, finish_videos, copy_video, video_ask, update, open, suggestions_page, playlist_page, spotify::wait_for_code
- refers-to: src/main.rs :: SpotifyDone, spotify_done, link_spotify, copy_video, finish_videos, video_ask, update (full-screen video), open, suggestions_page, playlist_page (Remove icon); src/spotify.rs :: wait_for_code; an_answer_for_another_card_is_not_written_to_this_one
- kind: rationale
- logged: v0.2.13 · 29 December 2026

The Spotify request and the video copy run on their own threads, and their answers were applied to
whatever card was open when they arrived. Linking a playlist and opening another card before
Spotify answered wrote a playlist named after the old card's playlist into the new card, with its
matched songs, a downloaded cover in the new card's "playlist covers" and a link in
playlist-icons.txt; a big video still copying when another card was opened put its entry into the
new card's videos.txt. `SpotifyDone::Linked` and the video channel now carry the card's path and
`spotify_done` and `finish_videos` drop an answer for a card that is not open any more. A Spotify
answer also checks that the playlist still exists, so a playlist deleted (or renamed) while Spotify
was being asked is not brought back or filled with tracks. The rotated refresh token was only kept
when the playlist request succeeded, so a failed request after a rotation could lose the sign-in;
the token is now saved before the result is looked at.

Closing a full-screen music video left `video_full` set and never sent Fullscreen(false), so the
window stayed full screen with no video, and the next video opened as if it were full screen.
`video_ask(Close)` now leaves full screen, and `update` does the same when the video went away
while full screen for any other reason (the card removed, another song played). `open` clears the
video when the card being opened is not the one it is playing from, so switching cards stops a
video from the old card while a refresh (same card) leaves it playing.

Three smaller ones. "Add all to playlist" on the Made For You page added the songs to the map
without `save_playlists`, so they were lost unless something else saved playlists later. "Remove
icon" on a playlist removed the map entry but left the copied picture in the card's "playlist
covers" folder; it now goes through `drop_icon_file` as deleting a playlist does. `wait_for_code`
blocked on `accept` forever, so closing the browser tab without signing in left `login_open` true
and the Sign in button disabled for the rest of the session; it now polls with a five minute
deadline and sets a read timeout on the browser's connection, and a timeout comes back as an
error that clears `login_open`.

## src/main.rs · the speed popup is back beside the slider

### the player bar's speed ComboBox
- refers-to: src/main.rs :: update (player bar, speed); speed_text
- kind: rationale
- logged: v0.2.14 · 1 January 2027

The 0.2.12 slider replaced the fixed-speed popup. It is back beside the slider: the ComboBox that
shows the speed now sits where the plain label was, shows `speed_text(self.speed)`, and lists
every speed the slider can set, 0.25x to 5x in 0.025 steps, generated on the same grid as the
slider's `step_by(0.025)` (relative to the range start in f64, then cast to f32) so a value picked
on the slider is the one the list marks as selected. Clicking a row sets the sink's speed and
saves `last.txt`. With 191 rows the popup is tall (height 320) and scrollable; on the first frame
it opens, the row nearest the current speed calls `scroll_to_me`, its response kept in egui's
temp memory as the popup's open state from the previous frame, so the list starts at the speed
you are on instead of at 0.25x and the user's own scrolling is not overridden afterwards.

## src/main.rs · visualizer full screen in its own window, the last card's video, the year turning over

### vis_ask, forget_card, track_listening
- refers-to: src/main.rs :: vis_ask (Ask::Full arm), vis_windows, forget_card (no cards left), track_listening (year rollover)
- kind: rationale
- logged: v0.2.14 · 1 January 2027

`vis_ask(Ask::Full)` only sent `ViewportCommand::Fullscreen` on the main context when the visualizer
was inline; with it in its own window or picture in picture, the Full screen button on the
Visualizer page flipped `vis_full` and nothing else, so the button showed "Shrink" over a window
that was not full screen and the next click did nothing. It now sends the command to the
`cardify_visualizer` viewport id for that place (`send_viewport_cmd_to`), which the window picks
up on its next frame; the window's own Full and Escape still go through the viewport closure as
before. `forget_card` clearing everything for the last card left `self.video` playing; it now
clears it, and the full-screen branch in `update` leaves full screen as it already does when a
video disappears. In `track_listening`, when the clock passes into a new year the finished year's
plays are added to `past_plays` before `stats` is reloaded, so `plays` keeps the history until the
next launch (and `past_years` is not given the same year twice).

## src/main.rs · the bar's total, and suggestions worked out only when shown

### progress, skip, dj_page, suggestions_page, update
- refers-to: src/main.rs :: progress, skip, dj_page (total), suggestions_page, refresh_suggestions, update
- kind: rationale
- logged: v0.2.14 · 1 January 2027

`play` works out `seek_len` as the shorter of the tag's length and the decoder's (some MP3s
disagree), and `seek_to` uses it so a jump never lands past the real end. The progress bar, the
5-second skip and the DJ timeline still used `length`, so dragging to the last part of such a file
(or holding Forward near the end) asked for a place past the real end, the song ended on the spot
and the next one started. All three now use `seek_len` when it is known, as `seek_to` does, and
the bar and the DJ page show that total too. `refresh_suggestions` ran from `update` every frame
and rebuilt the suggestions whenever the recent list or the play total changed, which is at the
start of nearly every song, though they are only drawn on the Made For You page; `suggest` walks
every song against the recent list and every genre and label, on a big card a pause at each track
change. It now runs at the top of `suggestions_page`, and the Shuffle button still calls it on the
click.

## web/ · Cardify in the browser for iPhone and iPad

### index.html, style.css, app.js, tags.js, card.js, sw.js, manifest.webmanifest; .github/workflows/web.yml, release.yml (Pack the web version)
- refers-to: web/ :: TAGS.read, CardStore, importPicked, startTrack, saveLast, exportCard, openSpeedSheet; .github/workflows/web.yml
- kind: rationale
- logged: v0.2.15 · 1 January 2027

The desktop app is Rust with egui and talks to the card through std::fs, rodio's audio device, rfd
dialogs, threads and the FFmpeg program; none of those are in a phone browser, so the web version
is a small player of its own in `web/` (plain HTML, CSS and JavaScript, no build step and no
dependencies) rather than a wasm build of `src/`. It does the same job as the Sappharad web port
of Sonic 3 A.I.R.: the page is opened in Safari, added to the Home Screen as a standalone app,
and on the first run the user picks their own data, which is copied into the app's storage on the
device so it is only picked once. That is `Open card folder...` (`input webkitdirectory`, whose
files carry `webkitRelativePath`, so the key is the card-relative path Cardify uses) or `Open
music files...` (multiple files, keys by file name; names are matched to the keys the card's
cardify.txt knows when that is unambiguous). Hidden `._` files are skipped as on the desktop, and
`cover.jpg`/`folder.jpg`/`front.*` beside songs become their cover. Songs and covers live in
IndexedDB (a song is a File/Blob; covers are stored once per content hash, or per folder), and
the card's `cardify.txt` text and the player's settings in localStorage. `card.js` reads and
writes the same sections as the desktop store (`liked.txt`, `playlists.txt`,
`playlist-order.txt`, `recent.txt`, `last.txt`, the same line formats and header), keeps every
section it does not use byte for byte, and `Save cardify.txt` hands the rebuilt file out through
the share sheet or a download, so it can go back onto the card. `tags.js` reads ID3v2/ID3v1, MP4
(`moov/udta/meta/ilst`), FLAC blocks and Ogg Vorbis/Opus comments from the slices of the file the
browser can read, including the cover; nothing is decoded until the song plays.

Playback is one `<audio>` element with an object URL per song: its `currentTime` is the song's
own seconds at any `playbackRate`, so no speed conversion is needed, and the speed (0.25x to 5x
in 0.025 steps, the slider and the full popup list of the desktop app) is `playbackRate`; iPhone
Safari may cap it. The queue is the visible list, shuffle and repeat follow the desktop (repeat
repeats the one song; a one-song queue repeats by itself), the last song and place are saved on
pause, on `pagehide` and on hiding, and restored into the player bar for the first Play. The
Media Session API gives the lock screen and headphones the title, cover and controls. The volume
slider is hidden on iOS, where the page cannot set the media volume. `sw.js` caches the shell so
the home screen app opens without the network; the `?v=` query on the scripts and stylesheet is
the cache-buster for each release. `web.yml` uploads `web/` to GitHub Pages on a push to
`release` (Pages must be set to GitHub Actions; it was enabled once for this repository), and
`release.yml` also zips the folder into `dist/Cardify-web-<version>.zip` for the release.

## web/ · the web version on Android phones too

### manifest.webmanifest, app.js (beforeinstallprompt, openDataSheet), index.html, sw.js; icon-192.png, icon-512.png
- refers-to: web/ :: manifest.webmanifest icons, beforeinstallprompt, openDataSheet, sw.js SHELL; web/icon-192.png, web/icon-512.png
- kind: rationale
- logged: v0.2.16 · 2 January 2027

The web version was written for Safari on iPhone and iPad, and Chrome on Android installs the same
page: the manifest now has `id`, and icons at 192, 256 and 512 pixels (scaled from
assets/icon/cardify.png with sips, which is what the Android install prompt asks for; before it
had only 256, so Chrome would not offer to install it). Chrome fires `beforeinstallprompt` when
the page can be installed; app.js keeps that event and the gear menu shows **Install Cardify on
this device**, which calls `prompt()`. Where that event has not fired (iOS Safari, a desktop
browser, or Chrome before it has decided), the gear menu and the welcome box say how to add the
page on each phone: Chrome's menu has Add to home screen or Install app, Safari's Share menu has
Add to Home Screen. On Android Chrome the volume slider shows (it is only hidden on iOS, where the
page cannot set the media volume), and the audio, picking and `cardify.txt` code runs as it is,
since it uses no Safari-only API. The native Android APK is still the full player; the web
version is the same page for phones without it. `icon-192.png` and `icon-512.png` are in the
service worker's shell list so the home screen icon is there offline.

## src/main.rs · the card is read off the window's thread (macOS "not responding")

### open, load_card, CardData, finish_load, apply_card, watch_card, Probe, check_card; refresh and Restore; wrapped; link_spotify, SpotifyDone::Linked; main_page
- refers-to: src/main.rs :: load_card, CardData, Probe, Restore, finish_load, apply_card, watch_card, check_card, refresh, open, wrapped, link_spotify, spotify_done
- kind: rationale
- logged: v0.2.17 · 2 January 2027

macOS reported Cardify as "Not responding" with the spinning wait cursor. Nothing was looping
forever: the window's own thread was doing filesystem work on the card. Opening a card walked
every file, read every song's tags and hashed every cover there, and once open, `check_card` ran
`fs::read_dir` on the card on every frame, the sidebar asked whether each listed card was
connected on every frame, and the watcher's own check was started from that thread. The Wrapped
page, which is the page January opens on, read `wrapped-<year>.txt` off the card on every frame.
A slow, sleeping or half-mounted card stalls those calls for seconds, and macOS calls an app that
stops answering events for long "Not responding".

Everything that touches the card now happens on threads of its own. `watch_card`'s thread probes
the open card, the card's signature for new or removed songs, and every listed card's
connectivity, and sends a `Probe` back; `check_card` and the sidebar read what the last probe
saw instead of asking the disk. `open` only clears the app and starts `load_card` on a thread,
which reads the whole card into a `CardData` (the code that used to live in `open`, `load_moves`,
`load_art_picks`, `load_spotify` and `card_has`), and `finish_load` puts it in at the top of
`update`. `apply_card` is the old tail of `open`. While a card is read the page shows a spinner
and "Reading"; the card's lists are cleared at the start of `open`, so a key pressed in that
moment cannot act on the previous card's songs with the new card's root.

`refresh` used to read the card again keeping the sink playing; now it takes the sink out, packs
into a `Restore` everything the window wants back (the playing song, the queue, the heard
seconds, the DJ marks and the page), and reopens the same card; `apply_card` puts those back by
song key, so a reload looks like the old synchronous one. `open` bumps a load generation, and a
result whose generation is not current is dropped, as with the probe generation before it, so a
slow load finishing after another card was opened cannot overwrite it. `/Volumes` cards that
reappear as "NAME 1" are still looked for, now in the probe thread.

The past years' Wrapped stats are read once into `CardData::wrapped` and kept in `App::wrapped`
(a HashMap by year); `track_listening` moves the finished year's stats in when the year turns.

The Spotify cover used to be downloaded in `spotify_done` with `save_icon`, on the window's
thread. The thread that fetches the playlist now downloads the cover too, onto the card it was
asked for, and sends the file name as a fifth field of `SpotifyDone::Linked`. `spotify_done`
deletes it when that card is no longer open or the playlist is gone, leaves a picture the user
picked alone, deletes a Spotify cover from an earlier link under another name, and clears the
`icons` cache entry so the new bytes are decoded.

`A::Refresh`, Cmd+R and the Card changed button call `refresh`, which does nothing while a load
is already running; `take_drops` remembers its message in `pending_status` so "Refreshed: ..."
cannot replace it.

## src/main.rs · the speed popup deadlocked the first frame

### the bottom bar's speed ComboBox: popup_open read before data_mut
- refers-to: src/main.rs :: App::update, speed popup
- kind: rationale
- logged: v0.2.18 · 2 January 2027

Cardify 0.2.14 to 0.2.17 never showed its window on macOS (or anywhere): macOS reported it as
"not responding" as soon as it was opened. A sample of the stuck process showed the main thread
inside the player bar's speed popup, waiting on egui's context lock from `Context::write`. egui
keeps its whole state in one parking_lot `RwLock`, and `ctx.data_mut` takes it exclusively for
the length of its closure. The line that remembered whether the popup was open did
`ui.ctx().data_mut(|d| d.insert_temp(speed_popup, ui.memory(|m| m.is_popup_open(speed_popup))))`:
the argument `ui.memory(...)` is evaluated inside the closure, so the same thread asked for a
read lock while holding the write lock, which parking_lot's `RwLock` does not allow. The popup
state is now read into `popup_open` before `data_mut` is called. The rule for the rest of the
code: inside a `data_mut`, `memory_mut`, `fonts` or `input` closure, do not call back into the
context; work the value out first.

The first frame is drawn while the window is still hidden (eframe shows it only after
`post_rendering`), so a hang on the first frame looks like an app that never opens rather than
one that freezes after showing. 0.2.17 moved the card reading off the window's thread, which is
kept, but the deadlock was what made the app say "not responding".

## src/main.rs · the speed popup kept scrolling back to the selected speed

### the player bar's speed ComboBox: `shown` remembered instead of egui's popup state
- refers-to: src/main.rs :: App::update (player bar, speed)
- kind: rationale
- logged: v0.2.19 · 2 January 2027

The 0.2.14 speed popup asked egui whether its popup was open, with the id
`ui.make_persistent_id("speed").with("popup")`, to tell the first frame it was open from the
frames after, and on that first frame scrolled the row of the current speed into view. That id
was never the popup's: `ComboBox::from_id_source("speed")` turns the source into `Id::new("speed")`
before calling `make_persistent_id`, and hashing an `Id` is not hashing the string it was made
from, so the two ids differ. `is_popup_open` was false on every frame, the first-frame flag was
true on every frame, and the list snapped back to the selected speed whenever it was scrolled,
which is what was reported. Now the popup closure itself says whether the list was drawn this
frame (`shown`), stored under the same temp key, so the scroll to the current speed happens only
on the first frame the popup is open and stops as soon as it is closed; the egui popup id is not
depended on at all.
