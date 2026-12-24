#!/usr/bin/env bash
# Not to be merged: hangs the graphics chip on purpose, and says whether the game quits by itself.
set -uo pipefail
program="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
mkdir -p "$2"
cd "$2"
export RUST_BACKTRACE=1
case $3 in loose*) export FV_LOOSE=1 FV_LATE=1 ;; esac
cache=$(getconf DARWIN_USER_CACHE_DIR)
quit=0 fine=0 stuck=0
for start in $(seq 1 16); do
  find "$cache" -maxdepth 2 -name 'com.apple.metal*' -exec rm -rf {} + 2> /dev/null
  "$program" --mission perigee > log.txt 2>&1 &
  game=$!
  began=$SECONDS
  how="still running after 100 s"
  while [ $((SECONDS - began)) -lt 100 ]; do
    sleep 0.5
    kill -0 $game 2> /dev/null || { wait $game; how="quit by itself with $? after $((SECONDS - began)) s"; break; }
    grep -q 'ready to draw' log.txt && { sleep 8; kill -0 $game 2> /dev/null && how="drew"; break; }
  done
  kill $game 2> /dev/null; wait $game 2> /dev/null
  echo "=== $3 start $start: $how"
  sed 's/\x1b\[[0-9;]*m//g' log.txt | grep -E 'hung|ready to|panick|ERROR|too long' | tail -5
done
exit 0
