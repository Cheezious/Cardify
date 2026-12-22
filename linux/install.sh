#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

dest="${XDG_DATA_HOME:-$HOME/.local/share}/cardify"
bin="$HOME/.local/bin"
apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
icons="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/256x256/apps"

if [ "${1:-}" = "--remove" ]; then
  rm -rf "$dest" "$bin/cardify" "$apps/cardify.desktop" "$icons/cardify.png"
  echo "Cardify is removed. Your playlists stay on your card."
  exit 0
fi

mkdir -p "$dest" "$bin" "$apps" "$icons"
cp cardify "$dest/cardify"
[ -d ffmpeg ] && rm -rf "$dest/ffmpeg" && cp -R ffmpeg "$dest/ffmpeg"
ln -sf "$dest/cardify" "$bin/cardify"
cp cardify.png "$icons/cardify.png"
sed "s|^Exec=.*|Exec=$dest/cardify|" cardify.desktop > "$apps/cardify.desktop"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$apps" >/dev/null 2>&1 || true
echo "Cardify is installed for you: it is in your applications menu, and 'cardify' runs it from a terminal."
echo "To remove it: ./install.sh --remove"
