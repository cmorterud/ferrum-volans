#!/usr/bin/env bash
# Not to be merged: starts missions many times with nothing prepared, and says how often the graphics chip hangs.
set -uo pipefail
program="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
mkdir -p "$2"
cd "$2"
export RUST_BACKTRACE=1
minutes=35
case $3 in *late*) export FV_LATE=1; minutes=12 ;; esac
case $3 in loose*) export FV_LOOSE=1 ;; esac
cache=$(getconf DARWIN_USER_CACHE_DIR)
starts=0 hung=0
end=$((SECONDS + minutes * 60))
while [ $SECONDS -lt $end ]; do
  for mission in perigee flashover; do
    find "$cache" -maxdepth 2 -name 'com.apple.metal*' -exec rm -rf {} + 2> /dev/null
    "$program" --mission $mission > log.txt 2>&1 &
    game=$!
    for _ in $(seq 1 180); do
      sleep 0.5
      kill -0 $game 2> /dev/null || break
      grep -q 'ready to draw' log.txt && { sleep 2; break; }
    done
    kill $game 2> /dev/null; wait $game 2> /dev/null
    starts=$((starts + 1))
    if grep -q 'gave up' log.txt; then
      hung=$((hung + 1))
      echo "##### HUNG: $mission, start $starts"
      [ $hung -le 6 ] && grep -v 'un-applied' log.txt | sed 's/\x1b\[[0-9;]*m//g' | cut -c1-900 | grep -B45 -m1 'takes no more'
    else
      [ $starts -le 4 ] && { echo "fine: $mission"; ls -d "$cache"/*/com.apple.metal* 2> /dev/null | head -3; grep 'ready to' log.txt; grep -c NEW log.txt; }
    fi
  done
done
echo "=== $3: $hung of $starts hung"
exit 0
