#!/usr/bin/env bash
# Opens two copies of the game that fight each other on this computer: one for you, and one that a bot flies.
#
#     scripts/online_duel.sh [milliseconds there and back [up to so many more [how many of 100 get lost]]]
#
# See docs/online.md.
set -euo pipefail
cd "$(dirname "$0")/.."
for number in "$@"; do
  if [[ ! "$number" =~ ^[0-9]+$ ]]; then
    sed -n '2,6s/^# \{0,1\}//p' "$0" >&2
    exit 2
  fi
done

cargo build --release -p mech-app
program="${CARGO_TARGET_DIR:-target}/release/mech-app"

# It costs the graphics card as little as it can, as both run on the same one.
"$program" --join 127.0.0.1 --flown --name Bot --graphics low --window 640x400 \
  --lag "${1:-0}" --jitter "${2:-0}" --loss "${3:-0}" &
trap 'kill %1 2> /dev/null || true' EXIT
"$program" --host --window 1280x800
