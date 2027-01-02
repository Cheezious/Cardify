<p align="center"><img src="assets/icon/cardify-256.png" width="128" height="128" alt="Cardify icon: a glowing ring of sound bars around a white play button on a dark rounded square"></p>

<h1 align="center">Cardify</h1>

<p align="center">
  <b>A music player for a memory card full of songs.</b><br>
  Plays the card or any folder, keeps your playlists on the card itself,<br>
  plays music videos and 31 visualizers, and lets you add your own. No account, no upload, no library to import.</p>

<p align="center">
  <img alt="version 0.2.0" src="https://img.shields.io/badge/version-0.2.0-eef0f4?style=flat-square">
  <img alt="Rust and egui" src="https://img.shields.io/badge/Rust-egui-b7410e?style=flat-square&logo=rust&logoColor=white">
  <img alt="macOS, Windows, Linux, Android" src="https://img.shields.io/badge/macOS%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20Android-native-2f7bf5?style=flat-square">
  <img alt="FFmpeg: LGPL-2.1-or-later" src="https://img.shields.io/badge/FFmpeg-LGPL--2.1--or--later-3a3a3a?style=flat-square">
  <img alt="Status: 0.2.1" src="https://img.shields.io/badge/status-0.2.0-2ea043?style=flat-square">
</p>

<p align="center">
  <a href="../../releases/latest"><b>Download Cardify</b></a> · <a href="#run-it-from-source">Run it from source</a>
</p>

<br>

<p align="center">
  <img src="docs/images/cardify-home.jpg" alt="Cardify in its default Studio look: a violet and green glass window with the sidebar, a Road Trip Card hero with Play all and Shuffle, recently played albums and the song list, and the player bar at the foot" width="100%">
  <br><sub>A card called Road Trip Card in the default Studio look, a song playing.</sub>
</p>

<p align="center">
  <a href="#features">Features</a> · <a href="#everything-in-the-box">In the box</a> · <a href="#music-videos-and-ffmpeg">Music videos</a> · <a href="#menus-and-the-title-bar">Menus</a> · <a href="#download">Download</a> · <a href="#run-it-from-source">Run from source</a>
</p>

<br>

<table>
  <tr>
    <td width="25%" valign="top"><h3>The card is the library</h3>Open a card or a folder, or drop songs onto the window, and play. Playlists, likes and play counts are kept in one <code>cardify.txt</code> on the card, so they travel with it.</td>
    <td width="25%" valign="top"><h3>Music videos</h3>Videos play right in the app, in their own window, as picture in picture or full screen, at their own size and frame rate, or as sound only, through Cardify's own LGPL FFmpeg.</td>
    <td width="25%" valign="top"><h3>31 visualizers</h3>Driven by a live spectrum of the song: bass, mids, treble and every kick. Make your own from a logo and a picture, or add a shader.</td>
    <td width="25%" valign="top"><h3>Your look</h3>Five glass themes (Mono is black and white) and seven classic ones, any accent colour, and a background of your own pictures, one colour or the album art, in colour or black and white.</td>
  </tr>
</table>

<br>

## Features

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/cardify-viz.jpg" alt="The Visualizer page showing Particle sphere: a sphere of blue dots folding over itself like silk, reacting to the song in the player bar" width="100%">
      <br><sub>Particle sphere, one of the 31, reacting to the song.</sub>
      <h3>Visualizers</h3>Particle sphere, Pulse ring, Liquid chrome, Neon tunnel, Fluid smoke, Lava lamp and 25 more. Pick one from the list or step through with the arrows; Cardify remembers it. Play it full screen, in its own window, or as picture in picture on top of everything else.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/cardify-aurora.jpg" alt="Cardify in the Aurora theme: purple and pink glass panels, a hero card and recently played albums in a carousel with arrows and dots" width="100%">
      <br><sub>The Aurora theme with the albums in a carousel.</sub>
      <h3>Liquid glass</h3>Panels are glass over a blurred background: the theme's gradient, the playing song's cover, one colour from a swatch, or pictures you upload, which Cardify keeps in a gallery of its own. A switch shows any of them in black and white. Glass, blur and dim each have a slider.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/cardify-ember.jpg" alt="Cardify in the Ember theme: warm red and coral glass, an album page with a large cover, Play and Shuffle, and its two songs" width="100%">
      <br><sub>An album in the Ember theme.</sub>
      <h3>Albums and playlists</h3>Large headers with Play and Shuffle; drag songs and playlists into the order you want, and give a playlist its own picture.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/cardify-own-viz.jpg" alt="Making a visualizer: a ring of green and white spectrum bars around the album art over a dark blue picture, with a panel of styles, pictures, colours and sliders beside it" width="100%">
      <br><sub>Making a visualizer, with the song playing in it.</sub>
      <h3>Your own visualizers</h3>Pick one of eight styles, put your logo or the album art in the middle and your picture behind it, choose the colours, and set how it moves. Or add a shader: a <code>.frag</code> or <code>.glsl</code> file, or code pasted from Shadertoy.
    </td>
  </tr>
  <tr>
    <td colspan="2" valign="top">
      <h3>Made For You and Wrapped</h3>Suggestions from what you play, and a yearly Wrapped of your favourite artists, albums and songs, kept on the card.
      <h3>Mini player</h3>One button, or Cmd or Ctrl+Shift+M, shrinks Cardify to just the player bar, kept on top of your other windows.
      <h3>Spotify links</h3>Settings > Spotify signs in and links a playlist to its Spotify page, to match it against the songs on your card and bring its cover in.
      <h3>Tags to check</h3>Songs whose files don't name their title, artist or album still play by their file name; Cardify lists them and lets you write the tags in.
      <h3>Every script</h3>Korean, Japanese, Chinese and other scripts show in their own letters, using the fonts your computer already has.
    </td>
  </tr>
</table>

## Everything in the box

<table>
  <tr>
    <td width="33%" valign="top"><h4>Library</h4>Home · Made For You · Liked songs · Recently played · Recent albums · Most played · Albums · Artists · Music videos · folders on the card · Wrapped by year · playlists with pictures · ratings (Explicit, Mild, Clean, Instrumental) and genres · search</td>
    <td width="33%" valign="top"><h4>Playback</h4>Shuffle · repeat · 0.25x to 5x speed · 5 second skips, held to scan · number keys jump through the song · picks up the last song where you left it · DJ mode with timestamps and repeating parts · media keys on macOS, Windows and Linux · music videos in the app, in a window, picture in picture, full screen or sound only · the visualizers, likewise · the mini player</td>
    <td width="33%" valign="top"><h4>Look</h4>Studio (default), Liquid Glass (Apple's own glass on macOS 26 and later), Aurora, Ember, Mono, Spotify, Dark, Light, Midnight, Forest, Rose and Custom · nine accent swatches or any colour · glass, blur and dim in every theme · Carousel or Row on Home · your own play and pause icons · zoom with Cmd or Ctrl and plus or minus</td>
  </tr>
</table>

Formats: MP3, M4A (AAC), WAV, FLAC and Ogg songs; MP4, MOV, M4V, MKV, WebM, AVI and MPG videos.

## Your own visualizers

On the Visualizer page, press **+**:

- **Make your own** opens a panel beside the running visualizer. Styles: Particle sphere, Spectrum ring, Liquid ring, Dot bloom, Wings, Skyline, Waveform and Hex tunnel. The middle can be the album art, nothing or your picture; the background can be dark, the album art or your picture. Dropping a picture onto the window works too: a logo with a clear background goes in the middle, any other picture goes behind.
- **Add a shader file** takes `.frag`, `.glsl` and `.fs` files; dropping one on the window does the same.
- **Paste or write a shader** opens an editor that runs the code as you type and shows what is wrong with it. Shadertoy code works as pasted: `iChannel0` is the song, laid out as Shadertoy lays out sound, and `iTime`, `iResolution`, `iTimeDelta` and `iFrame` are set. A shader made of several Shadertoy buffers, or one that needs its textures, does not. Cardify's own inputs are listed in [`assets/visualizers/README.md`](assets/visualizers/README.md).

They are kept in `.cardify-visualizers` in your home folder, one file each, and pictures you add are copied into it. To share a shader, or a look that uses no pictures, send its file. Someone else's shader is a program for the graphics card: it cannot read your files, but a badly written one can make the picture stutter or freeze.

## Several cards

Any number of memory cards and music folders can be kept in the list under **Cards** at the top of the sidebar: the open one is marked, a click opens another, right-click a row to open it or take it off the list (its files stay where they are), and **Add a card or folder...** picks another. The list is kept in `.card-player-card` in your home folder, one path per line, the open card first; a file with a single path, as older versions wrote it, loads as a list of one.

## Where you left off

Cardify remembers the last song you played, where it was and the speed it was playing at when you closed the app. The next time the card opens, that song is back in the player bar at the same place and speed, paused: press Play and it carries on from there. The song, the place and the speed are kept on the card, in `last.txt` inside `cardify.txt`, so each card remembers its own and they travel with it. Pausing saves the place too, and a song that had already finished starts over.

## Saving a cover

On an album page press **Save cover...**, or open a song's `•••` > **Cover** and choose **Save this cover as a picture...**. Cardify writes the picture it shows (its own, one picked from another song, or an image in the song's folder) to a file you pick, keeping the picture's own format and naming it after the album or song.

## Editing details

Any song's `•••` menu has **Edit details...**: title, artist, album and a cover picture. **Save** writes them into the song's own file on the card, so Cardify and every other player show the same; an empty box removes that tag. On an album page, `•••` > **Edit album...** changes the album's name and cover in every song of that album and leaves each song's title and artist alone. A locked or read-only card is reported and nothing is changed.

## DJ mode

The DJ mode page, in the sidebar under Discover (or View > DJ Mode, Cmd or Ctrl+Shift+D), is a timeline of the song that is playing:

- **Timestamps.** Type a time like `1:24.5` and press Add, or press Now to take where the song is, then Add. Each timestamp can be clicked to jump there, and the times are drawn on the timeline. They are saved with the song on the card, so they are there next time.
- **Repeating parts.** Play to the place a part starts and press Mark A here, then press Mark B here where it ends. Repeat plays A to B again and again until it is turned off or you jump somewhere outside the part. Parts are saved per song; click one in the list to play it on repeat. A and B can also be typed into their boxes.

Click the timeline to jump. Space still plays and pauses, the arrow keys skip, and the speed slider in the player bar works with all of it.

## Music videos and FFmpeg

Drag a video onto Cardify, or press Add a music video on the Music videos page, and pick the song it belongs to; or use a song's ••• menu. Either way it is copied into the card's `videos` folder. Videos already in a Videos or Music Videos folder show up by themselves, matched to a song named like the file. A video plays inside the app like the visualizer, and its bar pops it out into its own window, picture in picture, full screen (double-click works too, Esc leaves), or sound only. They play through FFmpeg, run as a separate program.

Cardify builds its own FFmpeg from the official source: [`ffmpeg/`](ffmpeg) pins the version and its SHA-256, and `build.sh` configures it LGPL only with just what a music video needs. Every package carries it with its licence, and every release attaches the exact source it was built from. An FFmpeg you installed yourself still works, and runs first if you set `CARDIFY_FFMPEG_DIR`. Details in [`ffmpeg/README.md`](ffmpeg/README.md) and [`NOTICE.md`](NOTICE.md).

## Menus and the title bar

On Windows and Linux Cardify draws its own title bar: File, Playback, View, Window and Help, the search, minimise, maximise and close, with the window dragged from empty title bar space, maximised with a double-click and resized from any edge. On a narrow window the menus fold into one Menu button. On Linux, Settings > Appearance > Window switches to the desktop's own title bar. On macOS the menus are in the system menu bar at the top of the screen, with Cmd shortcuts; Cardify > Settings (Cmd+,) opens Settings.

Settings has four tabs: Appearance (theme, accent, background, glass), Spotify, Music videos and Tags.

## Under the hood

- **App:** one Rust program; the window is [egui](https://github.com/emilk/egui) through eframe on OpenGL, sound is rodio.
- **Visualizers:** GLSL fragment shaders in [`assets/visualizers`](assets/visualizers), drawn in an egui paint callback; the spectrum comes from a tap on the sound, an FFT and 128 log-spaced bands. The spheres draw up to 160,000 dots a frame on the graphics card. [`src/own.rs`](src/own.rs) keeps the ones people add.
- **Video:** [`src/video.rs`](src/video.rs) probes with ffprobe and decodes with ffmpeg; pictures follow the sound's clock.
- **Look:** [`src/ui.rs`](src/ui.rs) holds the themes, the glass and every icon, drawn in code.
- **Menus:** [`src/chrome.rs`](src/chrome.rs), with [muda](https://github.com/tauri-apps/muda) for the macOS menu bar.
- **Packages:** [cargo-packager](https://github.com/crabnebula-dev/cargo-packager) builds the .dmg, the NSIS and MSI installers, the .deb and the AppImage; [cargo-apk](https://github.com/rust-mobile/cargo-apk) builds the Android APK from [`android/`](android), which compiles the same `src/main.rs` with [`src/android.rs`](src/android.rs) for what only Android needs.
- **CI:** every push and pull request runs [`.github/workflows/ci.yml`](.github/workflows/ci.yml), which builds all four systems through [`build.yml`](.github/workflows/build.yml), then installs the APK in an Android emulator and fails if Cardify is not running half a minute later. Each run keeps its packages as downloads under Artifacts.

## Download

| Your computer | File | What it is |
| --- | --- | --- |
| Mac with Apple silicon (M1 or newer) | `Cardify-0.2.7-macos-arm64.dmg` | Disk image. Open it and drag Cardify to Applications. |
| Windows PC | `Cardify_0.2.7_x64-setup.exe` | Installer. The one most people on Windows want. |
| Windows PC | `Cardify_0.2.7_x64_en-US.msi` | The same app as an MSI, for installing on many PCs. |
| Windows PC | `Cardify-0.2.7-windows-x64-portable.zip` | Portable: unzip anywhere, even a USB stick, and run `cardify.exe`. Nothing is installed. |
| Linux PC (Debian, Ubuntu, Mint, Pop!_OS) | `cardify_0.2.7_amd64.deb` | Package. |
| Linux PC (most others) | `cardify_0.2.7_x86_64.AppImage` | One file: mark it executable and open it. |
| Linux PC | `Cardify-0.2.7-linux-x64.tar.gz` | Portable: run `./cardify`, or `./install.sh` to add it to your menu. |
| Android phone or tablet (Android 8 or newer) | `Cardify-0.2.7-android.apk` | Open it on the phone to install it. |

All of them are on the [releases page](../../releases/latest), with the FFmpeg source and `SHA256SUMS.txt` beside them. Every CI run also keeps a fresh set under its Artifacts.

### The first time on Android

The APK is not from the Play Store, so Android asks you to allow installing from the app you opened it with (the browser or Files): allow it, then install. When Cardify asks for access to music and audio, allow it. **Open card** lists the phone's storage and any memory card; open the folder your music is in. On Android 0.2.7 plays songs, playlists, the visualizer and every theme; music videos, file pickers for pictures and media keys are desktop only for now, and playlists and likes are kept on the phone when the card cannot be written to. If Cardify 0.2.6 or earlier is installed, uninstall it once before installing 0.2.7; after that, new versions install over the old one.

### The first time on a Mac

Cardify is not signed by Apple, so macOS may say it "can't be opened" or "is damaged". It is neither. After dragging it to Applications, paste this into Terminal once:

```sh
xattr -dr com.apple.quarantine /Applications/Cardify.app
```

Or right-click Cardify, choose **Open**, then **Open** again (on macOS 15 and later: System Settings > Privacy & Security > **Open Anyway**). The app is signed ad hoc, which Apple silicon needs to run it at all. When macOS asks whether Cardify may read files on a removable volume, click **Allow** so it can see your card.

### The first time on Windows

SmartScreen may say it protected your PC, because the installer is not signed: choose **More info**, then **Run anyway**.

## On iPhone, iPad and Android: the web version

Cardify also runs in the browser as a web app made for phones and tablets: open <https://cheezious.github.io/Cardify/>, add it to the home screen (on iPhone and iPad: Safari's Share menu, **Add to Home Screen**; on Android: Chrome's menu, **Add to home screen** or **Install app**), then open Cardify from the home screen. Tap **Open card folder...** (or **Open music files...**) and pick your card: its songs, covers and `cardify.txt` are copied into the app's own storage on the device, so they are picked once, like the data file in Sonic 3 A.I.R.'s web port. It plays songs, albums, playlists, likes and recently played, with search, shuffle, repeat and the speed slider and popup (0.25x to 5x), remembers the last song and where it was, and the gear's **Save cardify.txt** writes your likes and playlists back in the card's own file. Nothing is uploaded. Music videos, Spotify, the visualizers and DJ mode stay on the desktop and Android apps (the Android APK in the release is the full player; the web version is for phones without it).

The page is the `web/` folder (HTML, CSS and JavaScript, nothing to build), published by [`.github/workflows/web.yml`](.github/workflows/web.yml) on every push to `release`; the release also carries `Cardify-web-<version>.zip` to host it yourself.

## Run it from source

**Requires:** Rust (the scripts install it), a C compiler and `nasm` for FFmpeg; on Linux the ALSA, GTK 3 and xkbcommon development packages; on macOS the Xcode Command Line Tools.

```sh
git clone https://github.com/Cheezious/Music-Card-Player-Vibe-Coded-app.git
cd Music-Card-Player-Vibe-Coded-app
./cardify_oc_install      # Rust, system packages, crates, cargo-packager and the LGPL ffmpeg (--yes to skip the questions)
./cardify                 # open Cardify from this checkout
./build_app               # the installers for this system, in dist/packages
```

On Windows use `cardify_oc_install.bat`, `cardify.bat` and `build_app.bat`. `./cardify help` lists the rest: `build`, `ffmpeg`, `app`, `doctor` and `clean`. `make-app.sh` still works and runs `build_app`.

> [!IMPORTANT]
> **Status:** 0.2.0. Built and checked on Linux here; macOS, Windows and Android are built by CI on every push, and Android is opened in an emulator there. None of the three has yet been run by hand for this version.

To build the Android APK yourself: install the Android SDK and NDK, `rustup target add aarch64-linux-android x86_64-linux-android`, `cargo install cargo-apk`, then in `android/` run `cargo apk build --release` with `ANDROID_HOME`, `ANDROID_NDK_ROOT`, `CARGO_APK_RELEASE_KEYSTORE` and `CARGO_APK_RELEASE_KEYSTORE_PASSWORD` set.

## Repository

| Path | What it is |
|---|---|
| `src/` | The app: `main.rs` (library and pages), `ui.rs` (themes, glass, icons), `chrome.rs` (menus, title bar), `video.rs`, `visualizer.rs`, `own.rs` and `own_ui.rs` (people's own visualizers), `glass.rs` (macOS glass), `spotify.rs` |
| `assets/` | The icon, the Inter fonts and the 31 visualizers' shaders |
| `ffmpeg/` | The pinned FFmpeg source and the LGPL-only build |
| `macos/`, `linux/` | What the packages carry for each system |
| `android/` | The Android package: its manifest settings, launcher icons and lock file |
| `.github/workflows/build.yml` | Builds all four systems and opens the APK in an emulator |
| `.github/workflows/ci.yml` | Runs the build on every push and pull request |
| `.github/workflows/release.yml` | On a tag: publishes the packages from the CI run that passed for that commit, with the FFmpeg source beside them; builds them only if no CI run passed |
| `src/HASHOUT_LOG.md` | The map of the code, and why things are the way they are |

## Credits

Cardify is made by [@Cheezious](https://github.com/Cheezious), with contributions from others. Version 0.2.0's interface, video, visualizer and packaging work is by [@nodemode-ai](https://github.com/nodemode-ai). The visualizers were written for Cardify; three of them follow [NCS4JS](https://github.com/androidprod/NCS4JS), [GLSLAudioVisualizer](https://github.com/ZiZIGY/GLSLAudioVisualizer) and [yue](https://github.com/SnowballSH/yue), credited in [`NOTICE.md`](NOTICE.md), and Particle sphere was inspired by the look of [NCS_Spectrum_GLava](https://github.com/Roonil/NCS_Spectrum_GLava). The type is [Inter](https://rsms.me/inter/).

## License

Cardify's own code is under the licence its copyright holder sets in [`LICENSE`](LICENSE). FFmpeg is LGPL-2.1-or-later, Inter is OFL-1.1, and the Rust crates keep their own licences: see [`NOTICE.md`](NOTICE.md) and [`THIRD-PARTY-CRATES.md`](THIRD-PARTY-CRATES.md).

<sub>Spotify is a trademark of Spotify AB. FFmpeg is a trademark of Fabrice Bellard. Cardify is an independent project and is not affiliated with or endorsed by them.</sub>

<sub>Screenshot content: a sample card of generated tones and plain colour covers; the names are invented.</sub>
