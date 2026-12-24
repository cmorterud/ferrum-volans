#!/usr/bin/env bash
# Not to be merged: what the first flight to a place waits for.
set -uo pipefail
program="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
mkdir -p "$2"
cd "$2"
cache=$(getconf DARWIN_USER_CACHE_DIR)
sysctl -n hw.ncpu hw.memsize
fly() { # what it is called, whether it starts with nothing cached, whether to look into it, the way
  [ "$2" = cold ] && find "$cache" -maxdepth 2 -name 'com.apple.metal*' -exec rm -rf {} + 2> /dev/null
  "$program" --flight "$4" --tour shots > log.txt 2>&1 &
  game=$!
  for _ in $(seq 1 400); do
    sleep 0.25
    kill -0 $game 2> /dev/null || break
    if [ "$3" = look ] && grep -q 'tour: to the' log.txt; then
      sample $game 14 4 -mayDie -file sample.txt > /dev/null 2>&1
      break
    fi
    grep -q 'a flight of' log.txt && break
  done
  for _ in $(seq 1 240); do
    grep -q 'a flight of' log.txt && break
    kill -0 $game 2> /dev/null || break
    sleep 0.5
  done
  kill $game 2> /dev/null; wait $game 2> /dev/null
  echo "##### $1 $4 ($2): $(grep -o 'a flight of.*' log.txt)"
  grep -o 'TEMP.*' log.txt | head -40
}
look() {
  echo "===== where the threads were"
  # Each thread's tree, without what little time was spent on.
  awk '/^Call graph/ {on=1} /^Total number/ {on=0} on' sample.txt \
    | awk '{ line=$0; gsub(/^[ +!:|]*/, "", line); n=line+0; if (line ~ /Thread_/) print substr($0,1,170); else if (n >= 90) print substr($0,1,210) }' \
    | sed -e 's/  (in [^)]*)//' -e 's/ \[0x.*//' | head -1500
}
fly usual cold look glacier; look
fly usual cold no glacier
fly usual warm no glacier
FV_SELDOM=1 fly seldom cold no glacier
FV_THREADS=1 fly one-thread cold no glacier
FV_SELDOM=1 FV_THREADS=1 fly both cold no glacier
fly usual cold no frozen-sea
fly usual warm no frozen-sea
FV_SELDOM=1 fly seldom cold no frozen-sea
FV_THREADS=1 fly one-thread cold no frozen-sea
fly usual cold no landfall
fly usual warm no landfall
exit 0
