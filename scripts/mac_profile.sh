#!/usr/bin/env bash
# Not to be merged: starts fights many times with nothing prepared, from a command and from the menu, and says how
# often the graphics chip hangs and how smooth the flight there is.
set -uo pipefail
program="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
mkdir -p "$2"
cd "$2"
export RUST_BACKTRACE=1
cache=$(getconf DARWIN_USER_CACHE_DIR)
starts=0 hung=0 odd=0
end=$((SECONDS + 40 * 60))
case $3 in
  one) ways=("--mission perigee" "--flight glacier" "--mission flashover" "--flight colony-battle") ;;
  two) ways=("--mission flashover" "--flight landfall" "--mission perigee" "--flight frozen-sea") ;;
  three) ways=("--mission perigee" "--flight forge" "--mission flashover" "--flight perigee") ;;
  *) ways=("--mission flashover" "--flight liftoff" "--mission perigee" "--flight shipfall") ;;
esac
while [ $SECONDS -lt $end ]; do
  for way in "${ways[@]}"; do
    find "$cache" -maxdepth 2 -name 'com.apple.metal*' -exec rm -rf {} + 2> /dev/null
    more=""; [[ $way == --flight* ]] && more="--tour shots"
    # shellcheck disable=SC2086
    "$program" $way $more > log.txt 2>&1 &
    game=$!
    for _ in $(seq 1 240); do
      sleep 0.5
      kill -0 $game 2> /dev/null || break
      # Once it is there, the fight goes on for a little.
      grep -q 'a flight of' log.txt && { sleep 3; break; }
    done
    kill $game 2> /dev/null; wait $game 2> /dev/null
    starts=$((starts + 1))
    if grep -q 'graphics chip hung' log.txt; then
      hung=$((hung + 1)); echo "##### HUNG: $way, start $starts"
    elif ! grep -q 'a flight of' log.txt; then
      odd=$((odd + 1)); echo "##### NO FLIGHT: $way, start $starts"
      [ $odd -le 2 ] && sed 's/\x1b\[[0-9;]*m//g' log.txt | cut -c1-300 | tail -15
    else
      echo "fine: $way: $(grep -o 'ready to draw after.*s,' log.txt | tail -1) $(grep -o 'a flight of.*' log.txt)"
      grep -o 'prepared in the middle of a game.*' log.txt | cut -c1-200 | head -5
    fi
  done
done
echo "=== $3: $hung of $starts hung, $odd without a flight"
exit 0
