#!/usr/bin/env bash
# Launches the app, asks the window system (not the app) whether its window is
# on screen, and saves a screenshot. Linux needs an X display and xdotool.
# Usage: check-window.sh <binary> <screenshot.png>
set -euo pipefail

binary=$1
screenshot=$2
here=$(cd "$(dirname "$0")" && pwd)

"$binary" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT

case "$(uname -s)" in
  Darwin)
    window=$(swift "$here/find-window.swift" "$pid") || window=
    ;;
  Linux)
    window=$(timeout 30 xdotool search --sync --onlyvisible --name '^File Manager$' | head -n1) || window=
    ;;
esac

if [ -z "$window" ]; then
  echo "error: no window appeared within 30s" >&2
  exit 1
fi
echo "window $window is on screen"

sleep 2 # let the first frame land, and catch a crash right after opening
kill -0 "$pid" || { echo "error: app exited after opening its window" >&2; exit 1; }

# Only the window check decides the result: macOS may deny screen recording.
case "$(uname -s)" in
  Darwin) screencapture -x -o -l "$window" "$screenshot" ;;
  Linux) import -window root "$screenshot" ;;
esac || echo "warning: could not take a screenshot" >&2
