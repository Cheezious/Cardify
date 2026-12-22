# ffmpeg for Cardify

Cardify plays music videos by running `ffmpeg` and `ffprobe` as separate programs. It never links against them. This folder is how Cardify gets its own copy of both, built from FFmpeg's official source and licensed **LGPL-2.1-or-later**.

| File | What it is |
| --- | --- |
| `source.env` | The FFmpeg version, its download address on ffmpeg.org and the SHA-256 the download must match |
| `build.sh` | Downloads and checks that source, configures it LGPL-only (no `--enable-gpl`, no `--enable-nonfree`, no `--enable-version3`), builds static `ffmpeg` and `ffprobe` with only what a music video needs, and stages them with this README, `LGPL-2.1.txt` and `BUILD.txt` |
| `LGPL-2.1.txt` | The licence of the programs it builds |

## Build it

```bash
bash ffmpeg/build.sh            # for this computer, into dist/ffmpeg
bash ffmpeg/build.sh windows-x64 dist/ffmpeg-windows   # from Linux, with mingw-w64 installed
```

It needs a C compiler, `make`, `nasm` and `curl`. The release workflow runs it for each system and puts the result in an `ffmpeg` folder beside the app.

## Where Cardify looks for ffmpeg

In this order, and the first one found is used:

1. the folder named by the `CARDIFY_FFMPEG_DIR` environment variable
2. the `ffmpeg` folder beside the app (where releases put it)
3. beside the app itself
4. `/opt/homebrew/bin`, `/usr/local/bin`, `/usr/bin`
5. anything on `PATH`

So an ffmpeg you installed yourself still works, and a release works with nothing installed.

## What the licence asks of a release

Each release that ships these programs also ships `LGPL-2.1.txt` and `BUILD.txt` beside them, and attaches the exact FFmpeg source tarball named in `source.env` to the release itself, so anyone who receives the programs can get the source they were built from. Cardify's own code meets ffmpeg only at a process boundary, so the LGPL does not reach Cardify's source.

## What it can play

H.264, HEVC, VP8, VP9, MPEG-4, MPEG-1/2, WMV, Theora and MJPEG video; AAC, MP3, Opus, Vorbis, FLAC, ALAC, AC-3 and PCM sound; in MP4, MOV, M4V, MKV, WebM, AVI, MPEG-TS, FLV and Ogg. AV1 is not in this build, because FFmpeg decodes it only through an external library or a hardware decoder; an AV1 video plays when an ffmpeg that has one is installed and found first.
