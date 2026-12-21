#!/usr/bin/env bash
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
. "$here/source.env"

target="${1:-host}"
out="${2:-$here/../dist/ffmpeg}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
work="${CARDIFY_FFMPEG_WORK:-$here/../target/ffmpeg-build}"
jobs="$(getconf _NPROCESSORS_ONLN 2>/dev/null || sysctl -n hw.ncpu 2>/dev/null || echo 2)"

case "$target" in
  host|macos-arm64|macos-x64|linux-x64|linux-arm64) cross=() ; exe="" ;;
  windows-x64) cross=(--enable-cross-compile --target-os=mingw32 --arch=x86_64 --cross-prefix=x86_64-w64-mingw32- --extra-ldexeflags=-static) ; exe=".exe" ;;
  *) echo "usage: ffmpeg/build.sh [host|macos-arm64|macos-x64|linux-x64|linux-arm64|windows-x64] [out-dir]" >&2; exit 2 ;;
esac
case "$target" in
  macos-arm64) cross=(--arch=arm64 --extra-cflags="-arch arm64 -mmacosx-version-min=11.0" --extra-ldflags="-arch arm64 -mmacosx-version-min=11.0") ;;
  macos-x64) cross=(--enable-cross-compile --arch=x86_64 --extra-cflags="-arch x86_64 -mmacosx-version-min=11.0" --extra-ldflags="-arch x86_64 -mmacosx-version-min=11.0") ;;
esac

sha() { if command -v sha256sum >/dev/null; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi; }

mkdir -p "$work"
tarball="$work/ffmpeg-$FFMPEG_VERSION.tar.xz"
[ -f "$tarball" ] || curl -fsSL --retry 3 -o "$tarball" "$FFMPEG_URL"
[ "$(sha "$tarball")" = "$FFMPEG_SHA256" ] || { echo "STOP: $tarball does not match FFMPEG_SHA256 in ffmpeg/source.env" >&2; rm -f "$tarball"; exit 1; }

src="$work/$target/ffmpeg-$FFMPEG_VERSION"
rm -rf "${work:?}/${target:?}"
mkdir -p "$work/$target"
tar -xJf "$tarball" -C "$work/$target"
cd "$src"

demuxers=mov,matroska,avi,mpegts,mpegps,flv,ogg,asf,mp3,aac,wav,flac,m4v,h264,hevc,ivf
decoders=h264,hevc,vp8,vp9,mpeg4,mpeg1video,mpeg2video,msmpeg4v1,msmpeg4v2,msmpeg4v3,h263,mjpeg,png,theora,vc1,wmv1,wmv2,wmv3,flv,aac,aac_latm,mp1,mp2,mp3,mp3float,opus,vorbis,flac,alac,ac3,eac3,wmav1,wmav2,pcm_s16le,pcm_s16be,pcm_s24le,pcm_s32le,pcm_f32le,pcm_u8,pcm_alaw,pcm_mulaw,adpcm_ms
parsers=h264,hevc,vp8,vp9,mpeg4video,mpegvideo,h263,mjpeg,vc1,aac,aac_latm,mpegaudio,opus,vorbis,flac,ac3
filters=buffer,buffersink,abuffer,abuffersink,format,aformat,null,anull,scale,fps,setpts,setsar,atempo,aresample,transpose,hflip,vflip,rotate,trim,atrim,pad,crop

./configure \
  --disable-gpl --disable-nonfree --disable-version3 \
  --enable-static --disable-shared --pkg-config-flags=--static \
  --disable-autodetect --disable-network --disable-doc --disable-debug --disable-everything \
  --enable-ffmpeg --enable-ffprobe --disable-ffplay \
  --enable-avcodec --enable-avformat --enable-avfilter --enable-swscale --enable-swresample \
  --enable-protocol=file,pipe \
  --enable-demuxer="$demuxers" --enable-decoder="$decoders" --enable-parser="$parsers" --enable-filter="$filters" \
  --enable-encoder=rawvideo,pcm_s16le --enable-muxer=rawvideo,pcm_s16le,null \
  --enable-bsf=h264_mp4toannexb,hevc_mp4toannexb,vp9_superframe_split \
  ${cross[@]+"${cross[@]}"}

make -j"$jobs"
grep -q '^#define CONFIG_GPL 0' config.h || { echo "STOP: this build would be GPL" >&2; exit 1; }
grep -q '^#define CONFIG_NONFREE 0' config.h || { echo "STOP: this build would be nonfree" >&2; exit 1; }

rm -rf "$out"
mkdir -p "$out"
cp "ffmpeg$exe" "ffprobe$exe" "$out/"
cp COPYING.LGPLv2.1 "$out/LGPL-2.1.txt"
cp "$here/README.md" "$out/README.md"
{
  echo "FFmpeg $FFMPEG_VERSION, built by Cardify's ffmpeg/build.sh for $target"
  echo "Source: $FFMPEG_URL"
  echo "SHA-256: $FFMPEG_SHA256"
  echo "License: LGPL-2.1-or-later (CONFIG_GPL 0, CONFIG_NONFREE 0)"
  echo
  echo "configure $(grep -m1 '^#define FFMPEG_CONFIGURATION' config.h | cut -d'"' -f2)"
} > "$out/BUILD.txt"
echo "ffmpeg $FFMPEG_VERSION for $target is in $out"
