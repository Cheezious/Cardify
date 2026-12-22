#!/usr/bin/env bash
set -e
cd "$(dirname "$0")"
echo "make-app.sh now runs ./build_app, which makes dist/packages/Cardify.app and the .dmg."
exec ./build_app "$@"
