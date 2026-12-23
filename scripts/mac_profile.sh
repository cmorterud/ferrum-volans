#!/usr/bin/env bash
# TEMPORARY: starts the game many times, to find what now and then holds up the models.
set -uo pipefail
program="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
mkdir -p "$2"
cd "$2"
swapped() { vm_stat | awk '/Swapouts|Pageouts|Decompressions/ { gsub(/\./, ""); printf "%s ", $NF }'; }
start() { # <name> <option>...
  local log="$1.txt" before
  shift
  before=$(swapped)
  RUST_LOG=info,bevy_shader=debug "$program" --no-window 1920x1200 --no-vsync --autotest 1 "$@" > "$log" 2>&1 &
  local pid=$! waited=0
  while kill -0 $pid 2> /dev/null; do
    sleep 1
    waited=$((waited + 1))
    if { [ $waited = 14 ] || [ $waited = 17 ] || [ $waited = 24 ] || [ $waited = 40 ]; } && ! grep -q 'ready to draw' "$log"; then
      { vm_stat; ps aux | sort -rnk 3 | head -12 | cut -c1-160; } > "stuck-$waited-$log"
      sample $pid 1 -file "stack-$waited-$log" > /dev/null 2>&1
    fi
  done
  echo "$log: $(grep -o 'ready to draw after.*' "$log") | $before-> $(swapped)"
}
for round in $(seq 1 55); do
  start "side-by-side-$round" --battle
  ONE_BY_ONE=1 start "one-by-one-$round" --battle
done
