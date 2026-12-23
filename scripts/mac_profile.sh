#!/usr/bin/env bash
# Not to be merged: starts missions on GitHub's Mac, in a window as a player does and without one, and keeps pictures.
set -uo pipefail
program="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
mkdir -p "$2"
cd "$2"
export RUST_LOG=info,wgpu=warn RUST_BACKTRACE=1
screencapture -x before.png || echo "no screen capture"
for mission in flashover perigee; do
  "$program" --mission "$mission" > "window-$mission.txt" 2>&1 &
  game=$!
  for shot in $(seq 1 16); do
    sleep 10
    screencapture -x "window-$mission-$shot.jpg" -t jpg || true
    kill -0 "$game" 2> /dev/null || { echo "$mission: gone after $shot"; break; }
  done
  kill "$game" 2> /dev/null; wait "$game"; echo "$mission in a window: exit $?"
  tail -40 "window-$mission.txt"
  mkdir -p "shots-$mission"
  "$program" --mission "$mission" --no-window 1600x900 --autotest 20 --every 120 --only-shots --shots "shots-$mission" > "plain-$mission.txt" 2>&1
  echo "$mission without one: exit $?"
  grep -v 'un-applied' "plain-$mission.txt" | tail -40
done
log show --last 25m --predicate 'process == "mech-app" OR eventMessage CONTAINS "GPU"' --style compact 2> /dev/null | grep -i "gpu\|metal\|command buffer" | tail -60 > system.txt || true
tail -40 system.txt
exit 0
