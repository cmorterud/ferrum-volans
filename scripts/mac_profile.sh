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
      sudo sample $game 14 4 -mayDie -file sample.txt 2>&1 | tail -3
      break
    fi
    grep -q 'a flight of' log.txt && break
  done
  for _ in $(seq 1 240); do
    grep -q 'a flight of' log.txt && break
    kill -0 $game 2> /dev/null || break
    sleep 0.5
  done
  ps -o rss=,vsz= -p $game; swap
  kill $game 2> /dev/null; wait $game 2> /dev/null
  echo "##### $1 $4 ($2): $(grep -o 'a flight of.*' log.txt)"
  grep -o 'TEMP.*' log.txt | head -40
}
look() {
  echo "===== where the threads were"
  ls -l sample.txt; sysctl vm.swapusage
  sudo cat sample.txt | awk '/^Call graph/ {on=1} /^Total number/ {on=0} on' > graph.txt
  wc -l graph.txt; head -5 graph.txt | cut -c1-200
  awk '{ line=$0; gsub(/^[ +!:|]*/, "", line); n=line+0; if (line ~ /Thread_/) { print substr($0,1,170) } else if (n >= 40) print substr($0,1,260) }' graph.txt \
    | sed -E -e 's/  \(in [^)]*\)//' -e 's/ \[0x.*//' -e 's/<[^ ]*bevy_ecs[^ ]*/<ecs>/g' | head -1800
}
swap() { sysctl vm.swapusage; vm_stat | grep -E 'free|compressor|Swap|Pageouts' | tr '\n' ' '; echo; }
swap
fly usual cold look frozen-sea; look; swap
fly usual cold no frozen-sea; swap
fly usual cold look glacier; look; swap
fly usual cold no glacier; swap
exit 0
