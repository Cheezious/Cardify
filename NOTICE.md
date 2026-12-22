# Notices

Cardify's own source code is under the licence in [`LICENSE`](LICENSE), as its copyright holder sets it. Cardify is built from, and ships, work by others under their own licences. This file names each part, its licence and what that licence asks of anyone who passes Cardify on.

## Shipped beside the app

### FFmpeg · LGPL-2.1-or-later

The `ffmpeg` and `ffprobe` programs in Cardify's packages (the `ffmpeg` folder beside the app, or `Cardify.app/Contents/Resources/ffmpeg` on macOS) are FFmpeg, built by [`ffmpeg/build.sh`](ffmpeg/build.sh) from the official source tarball named, with its SHA-256, in [`ffmpeg/source.env`](ffmpeg/source.env).

- Licence: GNU Lesser General Public License, version 2.1 or later. The full text is [`ffmpeg/LGPL-2.1.txt`](ffmpeg/LGPL-2.1.txt), and a copy ships in the same folder as the programs.
- Built LGPL only: configured without `--enable-gpl`, `--enable-nonfree` or `--enable-version3`; the build stops if FFmpeg's own `config.h` says otherwise. The exact configure line ships as `BUILD.txt` beside the programs.
- No external libraries are compiled in; every codec used is FFmpeg's own.
- Cardify runs FFmpeg as a separate program and never links it, so the LGPL does not extend to Cardify's own code.
- Source: each release that ships these programs attaches the exact FFmpeg source tarball they were built from, as FFmpeg's licence and its legal checklist ask. It is also at <https://ffmpeg.org/releases/>.
- FFmpeg is a trademark of Fabrice Bellard, originator of the FFmpeg project.

### Inter · SIL Open Font License 1.1

The interface typeface in [`assets/fonts`](assets/fonts) is Inter, Copyright (c) 2016 The Inter Project Authors (<https://github.com/rsms/inter>). Licence: SIL Open Font License 1.1, text in [`assets/fonts/OFL.txt`](assets/fonts/OFL.txt). The fonts are embedded unmodified.

### The computer's own fonts

For Korean, Japanese, Chinese and other scripts that Inter does not cover, Cardify reads a font that is already installed on the computer (Arial Unicode or Apple SD Gothic Neo on macOS; Malgun Gothic, Yu Gothic, Microsoft YaHei, Segoe UI Symbol or Arial on Windows; Noto Sans CJK, Droid Sans Fallback, WenQuanYi, Noto Sans or DejaVu Sans on Linux) while it runs. No such font is copied into or shipped with Cardify.

## Built into the app

Cardify is compiled from Rust crates whose authors license them permissively. The full list, with each crate's version and declared licence, is [`THIRD-PARTY-CRATES.md`](THIRD-PARTY-CRATES.md). In summary:

| Licence | Examples | What it asks |
| --- | --- | --- |
| MIT, Apache-2.0 (most offer both) | eframe and egui, rodio, cpal, winit, glow, image, lofty, ureq, rustls, chrono, muda | keep the copyright and licence notices |
| MPL-2.0 | symphonia and its codec crates (MP3, AAC, MP4 decoding) | the MPL-covered files stay available in source form; Cardify uses them unmodified from crates.io |
| BSD-2-Clause, BSD-3-Clause, ISC, Zlib, BSL-1.0, 0BSD | tiny-skia, ogg, subtle, ring, libloading, slotmap, clipboard-win | keep the copyright and licence notices |
| Unicode-3.0 | the ICU data crates, unicode-normalization's tables | keep the Unicode licence notice |
| CC0-1.0, Unlicense | hexf-parse, walkdir, memchr | nothing |
| OFL-1.1, UFL-1.0, MIT | epaint's bundled fallback fonts (Ubuntu Light, Noto Emoji, emoji-icon-font, Hack) | keep the font licences |

No crate in Cardify's build is under the GPL or the AGPL.

### On Android

The Android app is the same program compiled for Android from [`android/Cargo.toml`](android/Cargo.toml), with the same licences. Its sound goes through Google's Oboe library (Apache-2.0, <https://github.com/google/oboe>), compiled into the app by the `oboe-sys` crate. Oboe is C++, so the APK also carries `libc++_shared.so`, the C++ standard library from the Android NDK (LLVM libc++, Apache-2.0 WITH LLVM-exception, <https://libcxx.llvm.org>), unmodified. The Android build carries no FFmpeg, so music videos do not play there.

## Cardify's own artwork and shaders

- The app icon and mark in [`assets/icon`](assets/icon) were made for Cardify and are covered by Cardify's own licence.
- The 31 visualizers in [`assets/visualizers`](assets/visualizers) were written for Cardify, not copied from Shadertoy or any other library (see their [`README.md`](assets/visualizers/README.md)), and are covered by Cardify's own licence. Three of them follow the MIT projects listed below. Particle sphere was made from scratch after the look of <https://github.com/Roonil/NCS_Spectrum_GLava>, which has no licence; none of its code was read or used.
- The vector icons in the interface are drawn in code in [`src/ui.rs`](src/ui.rs); no icon library or icon font is used.

### Visualizers that follow MIT projects

| Visualizer | Follows | Copyright |
| --- | --- | --- |
| Flow sphere (and the bass spring all the spheres share) | NCS4JS, <https://github.com/androidprod/NCS4JS> | Copyright (c) 2026 ドロイドプロット |
| Neon sphere | GLSLAudioVisualizer, <https://github.com/ZiZIGY/GLSLAudioVisualizer> | Copyright (c) 2026 Alexander |
| Spectrum trails | yue, <https://github.com/SnowballSH/yue> | Copyright 2026 Yinuo Huang |

Their code was not copied file for file; their methods and settings were adapted to Cardify's shaders. Each is under the MIT licence:

> Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

## Trademarks

Spotify is a trademark of Spotify AB; Cardify reads public playlist pages and the Spotify Web API when you link a playlist, and is not affiliated with or endorsed by Spotify. macOS is a trademark of Apple Inc.; Windows is a trademark of Microsoft Corporation; Linux is a trademark of Linus Torvalds.
