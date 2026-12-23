#!/usr/bin/env bash
# TEMPORARY: starts the game many times, to find what made one start take two minutes.
set -uo pipefail
program="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
mkdir -p "$2"
cd "$2"
start() { # <name> <option>...
  local log="$1.txt"
  shift
  RUST_LOG=info,bevy_shader=debug "$program" --no-window 1920x1200 --no-vsync --autotest 1 "$@" > "$log" 2>&1 &
  local pid=$! waited=0
  while kill -0 $pid 2> /dev/null; do
    sleep 1
    waited=$((waited + 1))
    if [ $waited = 60 ] || [ $waited = 90 ]; then
      sample $pid 2 -file "stuck-$log-$waited" > /dev/null 2>&1
      echo "STUCK after $waited s"; vm_stat | head -12; ps aux | sort -rnk 3 | head -8 | cut -c1-150
      sed -n '1,400p' "stuck-$log-$waited" | cut -c1-190
    fi
  done
  echo "$log: $(grep -o 'ready to draw after.*' "$log")"
}
forget() { # What macOS keeps of shaders, as after an update of the game.
  local kept
  kept=$(getconf DARWIN_USER_CACHE_DIR)
  find "$kept" -maxdepth 2 \( -name 'com.apple.metal*' -o -name '*mech-app*' \) -print -exec rm -rf {} + 2> /dev/null | head -5
}
for round in $(seq 1 16); do
  forget
  start "first-side-by-side-$round"
  forget
  ONE_BY_ONE=1 start "first-one-by-one-$round"
  for again in a b c; do start "side-by-side-$round$again" --battle; done
done
