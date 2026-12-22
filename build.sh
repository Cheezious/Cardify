#!/bin/bash
# Installs what is missing, builds Cardify and opens it (macOS)
cd "$(dirname "$0")" || exit 1

if ! xcode-select -p >/dev/null 2>&1; then
  xcode-select --install
  echo "Click Install in the window that opened. When it finishes, run this again."
  exit 0
fi

[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
if ! command -v cargo >/dev/null 2>&1; then
  echo "Installing Rust..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y || exit 1
  . "$HOME/.cargo/env"
fi

if bash make-app.sh 2>&1 | tee build-log.txt && [ "${PIPESTATUS[0]}" -eq 0 ]; then
  open dist/packages/Cardify.app
else
  echo
  echo "It didn't build. Send the file build-log.txt (in this folder) to Claude."
fi
